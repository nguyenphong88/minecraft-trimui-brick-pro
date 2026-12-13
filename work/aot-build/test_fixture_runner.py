from pathlib import Path
import sys,gzip,stat,subprocess
sys.path.insert(0,str(Path('work/aot-build').resolve()))
from test_minecraft import HERE,REFERENCE,Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,ANALYSIS
init=b'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
/fixture-run 5 /bin/sh -c 'exit 7'
[ $? = 7 ] && echo FIXTURE_EXIT_CODE_PASS
/fixture-run 1 /bin/sh -c 'trap "" TERM; sleep 30 & wait'
[ $? = 124 ] && echo FIXTURE_TIMEOUT_PASS
echo FIXTURE_RUNNER_DONE
poweroff -f
'''
low='--low-memory' in sys.argv
if low:
 init=init.replace(b'/fixture-run 1 ',b'/fixture-run 20 ').replace(b'[ $? = 124 ] && echo FIXTURE_TIMEOUT_PASS',b'[ $? = 125 ] && echo FIXTURE_LOW_MEMORY_PASS')
a=HERE/('fixture-runner-low.cpio.gz' if low else 'fixture-runner.cpio.gz')
with gzip.open(a,'wb') as out:
 c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
 for name in ['sh','sleep','poweroff']:c.put('bin/'+name,LINK,b'busybox')
 for name,p in STOCK_LIBS.items():c.add(name,STOCK/p)
 c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REFERENCE/'fixture-init')
 c.put('test-init',FILE,init);c.add('fixture-run',HERE/'game-fixture-run');c.put('TRAILER!!!',0)
with (HERE/('fixture-runner-low.log' if low else 'fixture-runner.log')).open('wb') as out:
 r=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m',('128' if low else '512'),'-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',a,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=30)
s=(HERE/('fixture-runner-low.log' if low else 'fixture-runner.log')).read_text();print(s)
assert r.returncode==0 and all(x in s for x in ['FIXTURE_EXIT_CODE_PASS',('FIXTURE_LOW_MEMORY_PASS' if low else 'FIXTURE_TIMEOUT_PASS'),'FIXTURE_RUNNER_DONE'])
