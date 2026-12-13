"""Parse generated save/reload harness with the actual Stock BusyBox shell.

Only syntax is tested; no Minecraft/world PASS is produced here.
"""
import gzip,stat,subprocess,sys
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK


def main():
    subprocess.run([sys.executable,HERE/'test_minecraft.py','--revision','r3','--world','--reload-world',
        '--supervised','--kernel49','--prepare-only','--label','syntax-only'],check=True)
    source=HERE/'game-native-world-syntax-only.cpio.gz';script=None
    with gzip.open(source,'rb') as stream:
        while True:
            header=stream.read(110)
            if not header:break
            assert header[:6]==b'070701'
            size=int(header[54:62],16);namesize=int(header[94:102],16)
            name=stream.read(namesize).rstrip(b'\0').decode();stream.read(-(110+namesize)%4)
            data=stream.read(size);stream.read(-size%4)
            if name=='test-init':script=data;break
    assert script is not None
    archive=HERE/'world-script-syntax.cpio.gz'
    with gzip.open(archive,'wb') as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REFERENCE/'fixture-init')
        c.put('full-test-init',FILE,script)
        for name,path in [('launch',HERE/'app-template/launch.sh'),('session',HERE/'app-template/session.sh'),('check',HERE/'native_check.sh')]:
            data=path.read_bytes();assert b'\r\n' not in data and not data.startswith(b'\xef\xbb\xbf')
            c.put('app-'+name+'.sh',FILE,data)
        c.put('test-init',FILE,b'#!/bin/sh\n/bin/busybox sh -n /full-test-init && echo WORLD_RELOAD_STOCK_SHELL_SYNTAX_PASS\nfor file in /app-*.sh; do /bin/busybox sh -n "$file" || { echo APP_SHELL_SYNTAX_FAILED; /bin/busybox poweroff -f; }; done\necho APP_SHELL_BYTES_STOCK_SYNTAX_PASS\n/bin/busybox poweroff -f\n')
        c.put('TRAILER!!!',0)
    log=HERE/'world-script-syntax.log'
    with log.open('wb') as out:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','512','-smp','2',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=30)
    text=log.read_text(errors='replace');print(text)
    assert result.returncode==0 and 'WORLD_RELOAD_STOCK_SHELL_SYNTAX_PASS' in text
    assert 'APP_SHELL_BYTES_STOCK_SYNTAX_PASS' in text and 'APP_SHELL_SYNTAX_FAILED' not in text


if __name__=='__main__':main()
