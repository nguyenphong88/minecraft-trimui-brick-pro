"""Build/run a synthetic ARM64 resource FS probe; not a Minecraft or device test."""
from pathlib import Path
import gzip,stat,subprocess
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK


def main():
    java=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'
    classes=HERE/'resource-fs-classes';classes.mkdir(exist_ok=True)
    subprocess.run([java/'javac.exe','--release','17','-d',classes,HERE/'src/NativeResourceFsProbe.java'],check=True)
    build='\n'.join(['#!/bin/sh',
        "/graal/bin/native-image -J-Xmx1536m -J-XX:ActiveProcessorCount=2 --parallelism=2 --no-fallback -Ob -march=compatibility --native-compiler-path=/bin/aot-cc '-H:IncludeResources=(assets|data)/.*' -cp /classes NativeResourceFsProbe /output/resource-fs",
        'echo RESOURCE_FS_BUILD_EXIT=$?', '/output/resource-fs', 'echo RESOURCE_FS_RUN_EXIT=$?', 'poweroff -f', ''])
    archive=HERE/'resource-fs-native.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox');c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','etc','output']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('bin/aot-cc',FILE,COMPILER.encode());c.put('build-probes.sh',FILE,build.encode())
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,INIT.encode())
        add_tar(c,TOOLS/'graalvm-arm64.tar.gz','graal',('man/','legal/'))
        add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/'));add_tar(c,TOOLS/'zlib.tar.gz','zlib')
        c.add('classes/NativeResourceFsProbe.class',classes/'NativeResourceFsProbe.class')
        for name in ['assets/.mcassetsroot','data/.mcassetsroot']:c.put('classes/'+name,FILE,b'')
        c.put('classes/assets/aot_fixture/textures/probe.txt',FILE,b'fixture-only\n')
        c.put('TRAILER!!!',0)
    log=HERE/'resource-fs-native.log'
    with log.open('wb') as output:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','4096','-smp','2',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=900)
    text=log.read_text(errors='replace')
    print('\n'.join(line for line in text.splitlines() if any(word in line for word in ['PASS','EXIT=','Exception','Error:','Finished generating'])))
    assert result.returncode==0 and 'RESOURCE_FS_BUILD_EXIT=0' in text and 'RESOURCE_FS_RUN_EXIT=0' in text
    assert 'NATIVE_RESOURCE_FILESYSTEM_READ_WALK_ISOLATION_PASS' in text
    print('RESOURCE_FS_NATIVE_PROBE_PASS; full Minecraft/device NOT TESTED by this probe')


if __name__=='__main__':main()
