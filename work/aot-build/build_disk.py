"""Build privately to a file-backed virtual SD; never transport ELF bytes over UART."""
from pathlib import Path
import gzip,hashlib,json,re,shutil,socket,stat,subprocess,threading,time,zipfile
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from prepare_sd_fixture import pinned_modules,MODULES
from elf_abi import inspect as inspect_elf
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash

MOUNT=r'''
for module in MODULE_LIST; do /load-module /modules/$module || { echo AOT_SD_MODULE_ERROR; poweroff -f; }; done
attempt=0
while [ ! -b /dev/sda1 ]; do
    attempt=$((attempt+1)); [ "$attempt" -lt 50 ] || { echo AOT_SD_DEVICE_MISSING; poweroff -f; }; sleep .1
done
mkdir -p /mnt/SDCARD
mount -t vfat -o nodev,nosuid,codepage=437,iocharset=utf8 /dev/sda1 /mnt/SDCARD || { echo AOT_SD_MOUNT_ERROR; poweroff -f; }
echo AOT_FILE_BACKED_OUTPUT_READY
'''.replace('MODULE_LIST',' '.join(MODULES))

BUILD=r'''#!/bin/sh
echo AOT_R2_BUILD_START
(
    while [ ! -e /output/build-ended ]; do
        awk '/^MemAvailable:/ { print "AOT_BUILD_MEM_AVAILABLE_KIB=" $2 }' /proc/meminfo
        sleep 30
    done
) &
observer=$!
/graal/bin/native-image -J-Xmx6144m -J-XX:ActiveProcessorCount=4 -Ob @/minecraft/native-image.args
code=$?
touch /output/build-ended
kill "$observer" 2>/dev/null || :
echo AOT_R2_BUILD_EXIT=$code
if [ "$code" != 0 ]; then exit "$code"; fi
cd /output || exit 73
set -- minecraft-native
for file in *.so; do [ ! -f "$file" ] || set -- "$@" "$file"; done
sha256sum "$@" > /mnt/SDCARD/aot.sha || exit 74
cat /mnt/SDCARD/aot.sha
/graal/bin/jar --create --file /mnt/SDCARD/aotbuild.zip --no-manifest "$@"
code=$?
echo AOT_BUNDLE_EXIT=$code
[ "$code" = 0 ] || exit "$code"
sha256sum /mnt/SDCARD/aotbuild.zip
sync
umount /mnt/SDCARD || exit 74
echo AOT_DISK_ARTIFACTS_WRITTEN
poweroff -f
'''


class FatReader:
    """Read FAT32 root files with 8.3 names. Never write or mount the disk on Windows."""
    def __init__(self,path):
        self.stream=Path(path).open('rb')
        mbr=self.read(0,512)
        if mbr[510:]!=b'\x55\xaa':raise ValueError('Missing MBR signature')
        self.partition=int.from_bytes(mbr[454:458],'little')*512
        boot=self.read(self.partition,512)
        self.sector=int.from_bytes(boot[11:13],'little');self.cluster=boot[13]*self.sector
        reserved=int.from_bytes(boot[14:16],'little');fats=boot[16]
        fatsize=int.from_bytes(boot[36:40],'little')
        self.root=int.from_bytes(boot[44:48],'little')
        self.fat=self.read(self.partition+reserved*self.sector,fatsize*self.sector)
        self.data=self.partition+(reserved+fats*fatsize)*self.sector
    def read(self,offset,size):
        self.stream.seek(offset);value=self.stream.read(size)
        if len(value)!=size:raise ValueError('Short disk read')
        return value
    def chain(self,cluster):
        seen=set()
        while 2<=cluster<0xffffff8:
            if cluster in seen or cluster*4+4>len(self.fat):raise ValueError('Invalid FAT chain')
            seen.add(cluster)
            yield self.read(self.data+(cluster-2)*self.cluster,self.cluster)
            cluster=int.from_bytes(self.fat[cluster*4:cluster*4+4],'little')&0xfffffff
        if cluster<0xffffff8:raise ValueError('Broken FAT chain')
    def root_file(self,name):
        short=(name.split('.')[0].upper().ljust(8)+name.split('.')[1].upper().ljust(3)).encode('ascii')
        for block in self.chain(self.root):
            for offset in range(0,len(block),32):
                entry=block[offset:offset+32]
                if entry[0]==0:raise FileNotFoundError(name)
                if entry[0]==0xe5 or entry[11]==0xf or entry[11]&0x18:continue
                if entry[:11]!=short:continue
                first=int.from_bytes(entry[26:28],'little')+(int.from_bytes(entry[20:22],'little')<<16)
                size=int.from_bytes(entry[28:32],'little')
                data=b''.join(self.chain(first))[:size]
                if len(data)!=size:raise ValueError('Short FAT file')
                return data
        raise FileNotFoundError(name)


def extract(disk,destination=None):
    reader=FatReader(disk)
    try:
        checks=reader.root_file('aot.sha').decode('ascii')
        archive=reader.root_file('aotbuild.zip')
    finally:reader.stream.close()
    destination=destination or HERE/'artifacts-r2';destination.mkdir(exist_ok=True)
    bundle=destination/'private-aot-build.zip';bundle.write_bytes(archive)
    expected={}
    for line in checks.splitlines():
        match=re.fullmatch(r'([0-9a-f]{64})  ([\w.-]+)',line)
        if not match:raise ValueError('Unexpected build checksum record')
        expected[match[2]]=match[1]
    if 'minecraft-native' not in expected:raise ValueError('Missing main executable hash')
    records=[]
    with zipfile.ZipFile(bundle) as z:
        if set(z.namelist())!=set(expected):raise ValueError('Bundle manifest mismatch')
        for name in z.namelist():
            if name!='minecraft-native' and not re.fullmatch(r'lib[\w-]+\.so',name):raise ValueError('Unexpected artifact name')
            data=z.read(name)
            if hashlib.sha256(data).hexdigest()!=expected[name]:raise ValueError('Artifact checksum mismatch')
            if data[:6]!=b'\x7fELF\x02\x01' or data[18:20]!=b'\xb7\x00':raise ValueError('Wrong ELF architecture')
            (destination/name).write_bytes(data)
            abi=inspect_elf(destination/name)
            if abi['max_glibc']>(2,33):raise ValueError('Stock glibc incompatibility: '+name)
            abi.pop('defined_versions')
            records.append({'name':name,'size':len(data),'sha256':expected[name],**abi})
    (destination/'manifest.json').write_text(json.dumps(records,indent=2))
    print('AOT_FILE_BACKED_ARTIFACTS_VERIFIED',len(records),flush=True)


def main():
    base=json.loads((HERE/'sd-fixture/manifest.json').read_text())
    source_disk=HERE/'sd-fixture'/base['disk']
    assert file_hash(source_disk)==base['sha256']
    disk=HERE/'sd-fixture/build-r2.raw'
    if disk.exists():raise SystemExit('Refusing to overwrite build-r2.raw')
    shutil.copyfile(source_disk,disk)
    provenance=json.loads((TOOLS/'provenance.json').read_text())
    assert file_hash(TOOLS/'graalvm-arm64.tar.gz')==provenance['graalvm']['sha256']
    assert file_hash(TOOLS/'zig-arm64.tar.xz')==provenance['zig']['shasum']
    assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
    init=INIT.replace('echo AOT_GUEST_START',MOUNT+'\necho AOT_GUEST_START')
    # Install only applets known to be used. --install is absent from the Stock BusyBox.
    init=init.replace('for applet in mkdir ', 'for applet in mkdir sha256sum sync umount mount ')
    init=init.replace('echo AOT_CONSOLE_READY','echo AOT_CONSOLE_READY')
    archive=HERE/'build-r2.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox');c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','etc','output','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('bin/aot-cc',FILE,COMPILER.encode());c.put('build-probes.sh',FILE,BUILD.encode())
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode());c.add('load-module',HERE/'load-module')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        print('R2_PACK_GRAAL',add_tar(c,TOOLS/'graalvm-arm64.tar.gz','graal',('man/','legal/')),flush=True)
        print('R2_PACK_ZIG',add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/')),flush=True)
        add_tar(c,TOOLS/'zlib.tar.gz','zlib')
        inputs=HERE/'minecraft-input-r2'
        for record in json.loads((inputs/'manifest.json').read_text()):
            assert file_hash(inputs/'jars'/record['name'])==record['sha256']
        for path in inputs.rglob('*'):
            if path.is_file():c.add('minecraft/'+path.relative_to(inputs).as_posix(),path)
        c.put('TRAILER!!!',0)
    with socket.socket() as listener:
        listener.bind(('127.0.0.1',0));port=listener.getsockname()[1]
    log=HERE/'build-r2.log';control=HERE/'control-r2.txt';control.write_text('')
    command=[str(QEMU),'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','12288','-smp','4',
        '-nodefaults','-display','none','-monitor','none','-qmp',f'tcp:127.0.0.1:{port},server=on,wait=off',
        '-serial','stdio','-nic','none','-no-reboot','-kernel',str(KERNEL),'-initrd',str(archive),
        '-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd',
        '-append','console=ttyAMA0 panic=1 rdinit=/init quiet']
    process=subprocess.Popen(command,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (HERE/'r2-guest.json').write_text(json.dumps({'pid':process.pid,'qmp_port':port,'disk':str(disk),'log':str(log)},indent=2))
    ready=threading.Event()
    def send_control():
        sent=0
        while process.poll() is None:
            text=control.read_text()
            if ready.is_set() and len(text)>sent:
                try:
                    for byte in text[sent:].encode():
                        process.stdin.write(bytes([byte]));process.stdin.flush();time.sleep(.025)
                except (BrokenPipeError,OSError):return
                sent=len(text)
            time.sleep(.5)
    threading.Thread(target=send_control,daemon=True).start()
    with log.open('wb',buffering=0) as output:
        for line in process.stdout:
            output.write(line)
            if b'AOT_CONSOLE_READY' in line:ready.set()
            if line.startswith((b'AOT_',b'Finished ',b'Error:')):print(line.decode(errors='replace').strip(),flush=True)
    code=process.wait();print('R2_GUEST_EXIT',code,flush=True)
    text=log.read_text(errors='replace')
    if code!=0 or 'AOT_DISK_ARTIFACTS_WRITTEN' not in text:raise RuntimeError('Build did not complete successfully')
    extract(disk)
    assert file_hash(source_disk)==base['sha256']


if __name__=='__main__':main()
