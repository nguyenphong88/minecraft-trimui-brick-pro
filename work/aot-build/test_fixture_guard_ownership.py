"""Prove the real guard owns 96MiB low-RAM cleanup, with an outer deadline."""
import gzip,stat,subprocess
from test_minecraft import HERE,REFERENCE,Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,ANALYSIS
init=b'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
/fixture-run --guard-owns-ram 2 /bin/sh -c 'exit 0'
[ $? = 64 ] && echo GUARD_RAM_OWNER_REJECTS_OTHER_EXECUTABLE_PASS
/fixture-run --kernel49 --guard-owns-ram 20 /supervisor /app -- /bin/sh -c 'trap "exit 0" TERM; while :; do sleep 1; done'
cat /app/logs/native.log
echo GUARD_RAM_OWNER_FIXTURE_DONE
poweroff -f
'''
archive=HERE/'fixture-guard-ownership.cpio.gz'
with gzip.open(archive,'wb') as out:
    c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
    for name in ['sh','sleep','cat','poweroff']:c.put('bin/'+name,LINK,b'busybox')
    for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
    c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
    for name in ['dev','proc','sys','tmp','app','app/logs']:c.put(name,DIR)
    c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REFERENCE/'fixture-init')
    c.put('test-init',FILE,init);c.add('fixture-run',HERE/'game-fixture-run')
    c.add('supervisor',HERE/'guard/bin/brick-run');c.put('TRAILER!!!',0)
log=HERE/'fixture-guard-ownership.log'
with log.open('wb') as out:
    result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','128','-smp','2',
        '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
        '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=35)
text=log.read_text(errors='replace')
required=['GUARD_RAM_OWNER_REJECTS_OTHER_EXECUTABLE_PASS','GAME_FIXTURE_MEMORY_GUARD=production-supervisor-96MiB-2s',
    'StopReason=LowSystemMemory','AppGroupRemaining=0','KernelOomBefore=0','KernelOomAfter=0','GUARD_RAM_OWNER_FIXTURE_DONE']
assert result.returncode==0 and all(s in text for s in required) and 'GAME_FIXTURE_LOW_MEMORY_STOP' not in text,text
print('PRODUCTION_GUARD_LOW_RAM_OWNERSHIP_CLEANUP_NO_OOM_PASS')
