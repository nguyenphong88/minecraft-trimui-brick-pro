"""Test the virtual-SD artifact path with public probes, not a Minecraft client."""
import gzip,hashlib,json,shutil,stat,subprocess,zipfile
from build_disk import HERE,ROOT,REFERENCE,ANALYSIS,FatReader,extract
from prepare_sd_fixture import pinned_modules,MODULES
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash


def main():
    directory=HERE/'transport-fixture';directory.mkdir(exist_ok=True)
    manifest=json.loads((HERE/'sd-fixture/manifest.json').read_text())
    base=HERE/'sd-fixture'/manifest['disk'];assert file_hash(base)==manifest['sha256']
    disk=directory/'test.raw'
    if disk.exists():raise SystemExit('Refusing to overwrite test disk')
    shutil.copyfile(base,disk)
    # Game-like basename tests the protocol; the content is the hello probe.
    inputs={'minecraft-native':HERE/'artifacts/hello','libfixture.so':ROOT/'work/guard-r7/bin/libbrickGL.so'}
    checks=''.join(file_hash(path)+'  '+name+'\n' for name,path in inputs.items())
    bundle=directory/'aotbuild.zip'
    with zipfile.ZipFile(bundle,'w',compression=zipfile.ZIP_DEFLATED) as z:
        for name,path in inputs.items():z.write(path,name)
    expected=file_hash(bundle)
    init=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
for module in MODULES; do /load-module /modules/$module || { echo MODULE_ERROR; poweroff -f; }; done
attempt=0
while [ ! -b /dev/sda1 ]; do attempt=$((attempt+1)); [ "$attempt" -lt 50 ] || poweroff -f; sleep .1; done
mount -t vfat -o nodev,nosuid,codepage=437,iocharset=utf8 /dev/sda1 /mnt/SDCARD || poweroff -f
cp /aotbuild.zip /mnt/SDCARD/aotbuild.zip || poweroff -f
cp /aot.sha /mnt/SDCARD/aot.sha || poweroff -f
echo 'HASH  /mnt/SDCARD/aotbuild.zip' | sha256sum -c
echo TRANSPORT_GUEST_VERIFY_EXIT=$?
sync
umount /mnt/SDCARD
echo TRANSPORT_FIXTURE_DONE
poweroff -f
'''.replace('MODULES',' '.join(MODULES)).replace('HASH',expected)
    archive=directory/'test.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','poweroff','sleep','mount','umount','cp','sync','sha256sum']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode());c.add('load-module',HERE/'load-module')
        for name,value in pinned_modules().items():c.put('modules/'+name,FILE,value)
        c.add('aotbuild.zip',bundle);c.put('aot.sha',FILE,checks.encode());c.put('TRAILER!!!',0)
    log=directory/'test.log'
    with log.open('wb') as out:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','512','-smp','2',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd',
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=90)
    text=log.read_text(errors='replace');print(text)
    assert result.returncode==0 and 'TRANSPORT_GUEST_VERIFY_EXIT=0' in text and 'TRANSPORT_FIXTURE_DONE' in text
    reader=FatReader(disk)
    try:assert hashlib.sha256(reader.root_file('aotbuild.zip')).hexdigest()==expected
    finally:reader.stream.close()
    extract(disk,directory/'extracted-probes')
    for name,path in inputs.items():assert file_hash(directory/'extracted-probes'/name)==file_hash(path)
    assert file_hash(base)==manifest['sha256']
    print('AOT_SD_TRANSPORT_CRC_SHA256_PASS')


if __name__=='__main__':main()
