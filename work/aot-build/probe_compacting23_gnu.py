"""Build-only4GiB probe then JVM-free1GiB ARM64/Stock runtime; not Minecraft acceptance."""
from pathlib import Path
import gzip,json,subprocess,sys,stat,zipfile,hashlib,time
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from build_disk import MOUNT,FatReader
from prepare_sd_fixture import pinned_modules
from arm_fixture import Cpio,STOCK_LIBS,STOCK,KERNEL,QEMU,FILE,DIR,LINK,file_hash
from elf_abi import inspect
from probe_gnu23 import add_gnu
COMPILER='#!/bin/sh\nexec /usr/bin/gcc-10 -mcpu=cortex-a53 -I/zlib -L/output/lib "$@"\n'
INIT=INIT.replace('export PATH=/bin ', 'export PATH=/usr/bin:/bin ').replace('export LD_LIBRARY_PATH=/usr/lib:/lib','export LD_LIBRARY_PATH=/usr/lib/aarch64-linux-gnu:/lib/aarch64-linux-gnu:/usr/lib:/lib')
P=HERE/'compact23-probe-gnu';P.mkdir(exist_ok=True)
new=ROOT/'work/aot-study/toolchain23';provenance=json.loads((new/'provenance.json').read_text());assert file_hash(new/'graalvm-arm64.tar.gz')==provenance['graalvm']['sha256']
source=P/'CompactingProbe.java';source.write_text("""public class CompactingProbe {
 static final int[][] kept=new int[16][];
 public static void main(String[] args){int n=2048;long sum=0;
  for(int i=0;i<n;i++){int[] a=new int[65536];a[0]=i;a[65535]=i^0x55;kept[i%16]=a;sum+=a[0];if(i%128==127)System.gc();}
  if(sum!=(long)n*(n-1)/2)throw new AssertionError();
  for(int j=0;j<16;j++)if(kept[j][0]!=n-16+j||kept[j][65535]!=((n-16+j)^0x55))throw new AssertionError();
  System.out.println("COMPACTING_PROBE_ALLOCATIONS_AND_RETAINED_DATA_PASS");
 }}""",newline='\n')
java=Path('E:/casino-99/build/tools/REAStatic/runtime/jdk-21.0.13.1+2/bin')
subprocess.run([java/'javac.exe','--release','17','-d',P,source],check=True)
base=HERE/'sd-fixture/minecraft-assets-v3.raw';assert file_hash(base)=='b1a05383d36e564af19d8a7eb0cd08031b8e154cd6aacbf0148606412cbc29e9'
disk=P/'probe-build.raw';assert not disk.exists();import shutil;shutil.copyfile(base,disk)
script=r"""#!/bin/sh
/graal/bin/native-image -J-Xmx2048m -J-XX:ActiveProcessorCount=2 --parallelism=2 --no-fallback -Ob -march=compatibility --gc=serial -H:+UnlockExperimentalVMOptions -H:+CompactingOldGen --native-compiler-path=/bin/aot-cc -H:+ReportExceptionStackTraces -cp /classes CompactingProbe /output/compact-probe
code=$?; echo COMPACT23_BUILD_EXIT=$code
[ "$code" = 0 ] || poweroff -f
set -- compact-probe
for file in /output/*.so; do [ ! -f "$file" ] || set -- "$@" "$(basename "$file")"; done
cd /output
sha256sum "$@" > /mnt/SDCARD/aot.sha
/graal/bin/jar --create --file /mnt/SDCARD/aotbuild.zip --no-manifest "$@"
sync; umount /mnt/SDCARD
echo COMPACT23_ARTIFACTS_WRITTEN
poweroff -f
"""
init=INIT.replace('echo AOT_GUEST_START',MOUNT+'\necho AOT_GUEST_START').replace('for applet in mkdir ','for applet in mkdir sha256sum sync umount mount ')
def archive(path,body,builder):
 with gzip.open(path,'wb',compresslevel=1) as stream:
  c=Cpio(stream);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
  for name in ['sh','poweroff','mkdir','mount','umount','sleep','cat','head','sha256sum']:c.put('bin/'+name,LINK,b'busybox')
  for name,path2 in STOCK_LIBS.items():c.add(name,STOCK/path2)
  c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for name in ['dev','proc','sys','tmp','etc','output','mnt/SDCARD']:c.put(name,DIR)
  c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
  c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,body.encode())
  if builder:
   add_gnu(c)
   c.put('bin/aot-cc',FILE,COMPILER.encode());c.put('build-probes.sh',FILE,script.encode());c.add('load-module',HERE/'load-module')
   for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
   print('PACK_GRAAL23',add_tar(c,new/'graalvm-arm64.tar.gz','graal',('man/','legal/')),flush=True)
   add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/'));add_tar(c,TOOLS/'zlib.tar.gz','zlib');c.add('classes/CompactingProbe.class',P/'CompactingProbe.class')
  else:
   for path2 in (P/'artifacts').iterdir():
    if path2.name=='compact-probe' or path2.name.endswith('.so'):c.add('probe/'+path2.name,path2)
   c.add('fixture-run',HERE/'fixture-run')
  c.put('TRAILER!!!',0)
def run(path,log,memory,extra,timeout):
 with log.open('wb') as output:
  r=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m',str(memory),'-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',path,*extra,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=timeout)
 return r.returncode,log.read_text(errors='replace')
build=P/'build.cpio.gz';archive(build,init,True)
code,text=run(build,P/'build.log',4096,['-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd'],1800)
assert code==0 and 'COMPACT23_BUILD_EXIT=0' in text and 'COMPACT23_ARTIFACTS_WRITTEN' in text
reader=FatReader(disk)
try:checks=reader.root_file('aot.sha').decode();bundle=reader.root_file('aotbuild.zip')
finally:reader.stream.close()
expected={line.split()[1]:line.split()[0] for line in checks.splitlines()};dest=P/'artifacts';dest.mkdir()
with zipfile.ZipFile(__import__('io').BytesIO(bundle)) as z:
 assert set(z.namelist())==set(expected)
 for name in z.namelist():
  assert name=='compact-probe' or name.startswith('lib') and name.endswith('.so')
  data=z.read(name);assert hashlib.sha256(data).hexdigest()==expected[name];target=dest/name;target.write_bytes(data);assert inspect(target)['max_glibc']<=(2,33)
runtime=r"""#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/probe:/usr/lib:/lib HOME=/tmp
if [ -d /graal ] || [ -x /bin/java ]; then echo UNEXPECTED_JVM_PRESENT; poweroff -f; fi
/fixture-run --kernel49 90 /probe/compact-probe -Xmx64m -Xmn8m -XX:+PrintGC
code=$?; echo COMPACT23_RUNTIME_EXIT=$code
poweroff -f
"""
a=P/'runtime.cpio.gz';archive(a,runtime,False);code,text=run(a,P/'runtime.log',1024,[],150)
result={'archive':provenance,'build_vm_mib':4096,'runtime_vm_mib':1024,'runtime_has_jvm':False,'input_archive_sha256':file_hash(build),'build_compiler':json.loads((ROOT/'work/aot-study/gnu23/provenance.json').read_text()),'gc':'serial with -H:+CompactingOldGen','probe_sha256':expected['compact-probe'],'abi':inspect(dest/'compact-probe'),'cpu':'Cortex-A53 x2 QEMU TCG','libc':'Stock TG4040 glibc2.33','kernel':'Debian6.1 with kernel49 ENOSYS filter; not physical kernel4.9 proof','pass':code==0 and 'COMPACT23_RUNTIME_EXIT=0' in text and 'COMPACTING_PROBE_ALLOCATIONS_AND_RETAINED_DATA_PASS' in text,'minecraft_world':'NOT TESTED','physical_TG4040':'NOT TESTED'}
(P/'result.json').write_text(json.dumps(result,indent=2));assert result['pass'];assert file_hash(base)=='b1a05383d36e564af19d8a7eb0cd08031b8e154cd6aacbf0148606412cbc29e9';print('ARM64_STOCK_COMPACTING_GC_PROBE_PASS',flush=True)
