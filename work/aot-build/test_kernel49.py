"""Validate a test-only syscall filter. Does not run the Stock kernel."""
import gzip,os,stat,subprocess
from pathlib import Path
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK


def main():
    zig=Path('E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe')
    env=dict(os.environ,ZIG_LIB_DIR=str(zig.parent/'lib'),ZIG_GLOBAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-global'),ZIG_LOCAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-local'))
    actor=HERE/'kernel49-actor'
    subprocess.run([zig,'cc','-target','aarch64-linux-musl','-mcpu=cortex_a53','-O2','-Wall','-Wextra','-Werror',
        HERE/'src/kernel49_actor.c','-o',actor],env=env,check=True)
    init=b'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
/fixture-run --kernel49 10 /actor
echo KERNEL49_ACTOR_EXIT=$?
/fixture-run 5 /bin/sh -c 'exit 7'
[ $? = 7 ] && echo FIXTURE_OLD_CLI_PASS
/fixture-run --kernel49 1 /bin/sh -c 'trap "" TERM; sleep 30 & wait'
[ $? = 124 ] && echo KERNEL49_TIMEOUT_PASS
echo KERNEL49_FILTER_TEST_DONE
poweroff -f
'''
    archive=HERE/'kernel49.cpio.gz'
    with gzip.open(archive,'wb') as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','sleep','poweroff']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init)
        c.add('fixture-run',HERE/'game-fixture-run');c.add('actor',actor);c.put('TRAILER!!!',0)
    log=HERE/'kernel49.log'
    with log.open('wb') as output:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','512','-smp','2',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=30)
    text=log.read_text(errors='replace');print(text)
    assert result.returncode==0
    for marker in ['AARCH64_KERNEL49_ENOSYS_FILTER_AND_OLD_FILE_IO_PASS','KERNEL49_ACTOR_EXIT=0','FIXTURE_OLD_CLI_PASS','KERNEL49_TIMEOUT_PASS']:
        assert marker in text


if __name__=='__main__':main()
