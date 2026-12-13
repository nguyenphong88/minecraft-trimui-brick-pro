"""Build-only GNU23 probe; Stock glibc retained, no physical acceptance."""
import gzip,hashlib,io,json,stat,subprocess,tarfile
from pathlib import Path
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU
P=HERE/'gnu23-compiler-probe';P.mkdir(exist_ok=True)
D=ROOT/'work/aot-study/gnu23'
def add_gnu(c):
 seen=set()
 for rec in json.loads((D/'provenance.json').read_text())['packages']:
  data=(D/(rec['Package']+'.deb')).read_bytes();assert hashlib.sha256(data).hexdigest()==rec['SHA256']
  pos=8
  while pos<len(data):
   size=int(data[pos+48:pos+58]);name=data[pos:pos+16].decode().strip().rstrip('/')
   if name.startswith('data.tar'):payload=data[pos+60:pos+60+size];break
   pos+=60+size+(size%2)
  else:raise ValueError('No data.tar')
  with tarfile.open(fileobj=io.BytesIO(payload)) as t:
   for e in t:
    n=e.name.removeprefix('./').rstrip('/')
    if not n or n in seen or not n.startswith(('usr/bin/','usr/lib/','usr/libexec/','usr/include/','lib/')):continue
    if '..' in Path(n).parts:raise ValueError('Unsafe')
    seen.add(n)
    if e.isdir():c.put(n,DIR)
    elif e.issym():c.put(n,LINK,e.linkname.encode())
    elif e.isfile() or e.islnk():c.put(n,FILE,t.extractfile(e).read())
 for name in ['as','ld']:
  c.put('usr/bin/'+name,LINK,('aarch64-linux-gnu-'+name).encode())
 for n in STOCK_LIBS:
  if n.startswith(('lib/','usr/lib/')):
   alias='lib/aarch64-linux-gnu/'+Path(n).name
   if alias not in seen:c.put(alias,LINK,('/'+n).encode())

def main():
 script='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/usr/bin:/bin LD_LIBRARY_PATH=/usr/lib/aarch64-linux-gnu:/lib/aarch64-linux-gnu:/usr/lib:/lib
/usr/bin/gcc-10 --version
/usr/bin/aarch64-linux-gnu-ld.bfd --version
/usr/bin/gcc-10 -mcpu=cortex-a53 -z noexecstack -z text /probe.c -o /tmp/probe
code=$?; echo GNU23_COMPILE_EXIT=$code
if [ "$code" = 0 ]; then /tmp/probe; echo GNU23_RUNTIME_EXIT=$?; fi
/usr/bin/gcc-10 -fPIE -pie -z text /textrel.c -o /tmp/textrel
negative=$?; echo GNU23_TEXTREL_REJECT_EXIT=$negative
if [ "$negative" != 0 ]; then echo GNU23_TEXTREL_NEGATIVE_PASS; fi
poweroff -f
'''
 archive=P/'test.cpio.gz'
 with gzip.open(archive,'wb',compresslevel=1) as stream:
  c=Cpio(stream);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff','mkdir']:c.put('bin/'+n,LINK,b'busybox')
  for n in ['dev','proc','sys','tmp','etc']:c.put(n,DIR)
  c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));add_gnu(c)
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so');c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,script.encode());c.put('probe.c',FILE,b'#include <stdio.h>\nint main(void){puts("GNU23_ZTEXT_NATIVE_ARM64_PASS");return 0;}\n');c.put('textrel.c',FILE,b'__asm__(".section .rodata\\n.quad main\\n.text"); int main(void){return 0;}\n');c.put('TRAILER!!!',0)
 with (P/'run.log').open('wb') as out:r=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1024','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=150)
 log=(P/'run.log').read_text(errors='replace');passed=r.returncode==0 and 'GNU23_COMPILE_EXIT=0' in log and 'GNU23_RUNTIME_EXIT=0' in log and 'GNU23_ZTEXT_NATIVE_ARM64_PASS' in log and 'GNU23_TEXTREL_NEGATIVE_PASS' in log and 'read-only segment has dynamic relocations' in log
 (P/'result.json').write_text(json.dumps({'pass':passed,'physical':'NOT TESTED','stock_glibc':'2.33','vm_mib':1024,'provenance':str(D/'provenance.json')},indent=2));print(log[-2500:]);assert passed
if __name__=='__main__':main()
