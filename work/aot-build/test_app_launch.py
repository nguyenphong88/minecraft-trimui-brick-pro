"""Stock BusyBox/C supervisor launcher-flow regression. Authentication/game are stubs.

Separately tested real JVM->AOT and actual game fixtures remain required.
"""
import gzip,hashlib,stat,subprocess
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK

APP='sd/Apps/MinecraftJava'
INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
cd /sd/Apps/MinecraftJava || poweroff -f
sh ./launch.sh --check || { echo CHECK_FLOW_FAILED; poweroff -f; }
sh ./launch.sh
[ "$?" = 0 ] && grep -q MicrosoftLoginCompleted logs/native.log || { echo AUTH_MARKER_FLOW_FAILED; poweroff -f; }
[ -f data/launcher-private/auth-command-ok ] || { echo NO_PERSISTENT_MARKER; poweroff -f; }
sh ./launch.sh
[ "$?" = 42 ] || { echo OFFLINE_FLOW_FAILED; cat logs/native.log; poweroff -f; }
grep -Fxq 'CachedSessionMode=--offline' logs/native.log || { echo OFFLINE_MODE_FAILED; poweroff -f; }
grep -Fxq 'AppGroupRemaining=0' logs/native.log || { echo GROUP_CLEANUP_FAILED; poweroff -f; }
grep -Fxq 'NativeClient=AOT-ELF-ARM64' logs/native.log || { echo NATIVE_LABEL_FAILED; poweroff -f; }
! grep -q FIXTUREONLYSECRET logs/native.log || { echo LOG_FILTER_FAILED; poweroff -f; }
sh ./launch.sh --online
[ "$?" = 42 ] && grep -Fxq 'CachedSessionMode=online' logs/native.log || { echo ONLINE_FLOW_FAILED; poweroff -f; }
grep -Fxq 'renderDistance:2' data/minecraft/vanilla-1.16.5/options.txt || { echo OPTIONS_FAILED; poweroff -f; }
grep -Fxq 'mipmapLevels:0' data/minecraft/vanilla-1.16.5/options.txt || { echo MIPMAP_MIGRATION_FAILED; poweroff -f; }
grep -Fxq 'custom-test-option:keep' data/minecraft/vanilla-1.16.5/options.txt || { echo CUSTOM_OPTION_LOST; poweroff -f; }
grep -Fxq 'renderDistance:12' data/minecraft/vanilla-1.16.5/options.before-aot-test01.txt || { echo OPTIONS_BACKUP_FAILED; poweroff -f; }
[ -f data/minecraft/vanilla-1.16.5/.performance-aot-test01 ] || { echo AOT_PRESET_MARKER_FAILED; poweroff -f; }
[ ! -e /tmp/green-probe-called ] || { echo UNREQUESTED_PROBE_FAILED; poweroff -f; }
echo AOT_APP_SHELL_FLOW_PASS
echo AUTHENTICATION_AND_GAME_STUBBED
poweroff -f
'''
JAVA=r'''#!/bin/sh
case " $* " in *" -javaagent:"*) : ;; *) exit 94 ;; esac
[ "$SDL_NO_SIGNAL_HANDLERS" = 1 ] || exit 92
[ "$MALLOC_ARENA_MAX" = 2 ] || exit 92
[ "$BRICK_APP_ROOT" = /sd/Apps/MinecraftJava ] || exit 93
[ "$BRICK_EXEC_NATIVE" = /sd/Apps/MinecraftJava/bin/minecraft-native ] || exit 93
[ "$BRICK_NATIVE_SHA256" = HASH ] || exit 93
case "$LD_LIBRARY_PATH" in *aot-natives*) exit 93 ;; esac
echo 'java --accessToken FIXTUREONLYSECRET'
echo BRICK_EXEC_ADAPTER_READY
echo BRICK_AOT_TARGET_READY
echo BRICK_EXEC_REPLACING_LAUNCHER
echo BRICK_GLFW_CONTEXT_READY
exit 42
'''


def main():
    probe=HERE/'artifacts/hello';target=hashlib.sha256(probe.read_bytes()).hexdigest()
    archive=HERE/'app-launch.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in 'sh uname cat poweroff mkdir dirname awk grep chmod sha256sum rm cp sleep dmesg mv'.split():c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,INIT.encode())
        for name in ['launch.sh','session.sh']:c.add(APP+'/'+name,HERE/'app-template'/name)
        c.add(APP+'/bin/brick-run',HERE/'guard/bin/brick-run')
        c.add(APP+'/bin/minecraft-native',probe)
        c.put(APP+'/native-target.sha256',FILE,(target+'\n').encode())
        source=ROOT/'work/private/TG4040-SD/Apps/MinecraftJava'
        for name in ['data/minecraft/versions/1.16.5/1.16.5.jar','data/minecraft/versions/1.16.5/1.16.5.json']:
            c.add(APP+'/'+name,source/name)
        c.add(APP+'/options.default.txt',ROOT/'work/guard-r7/package/Apps/MinecraftJava/options.default.txt')
        c.put(APP+'/data/minecraft/vanilla-1.16.5/options.txt',FILE,b'renderDistance:12\nmaxFps:120\nmipmapLevels:4\ncustom-test-option:keep\n')
        c.put(APP+'/data/minecraft/vanilla-1.16.5/.performance-r5',FILE,b'')
        stubs={'check.sh':b'#!/bin/sh\n[ "$1" = --check ]\n',
            'runtime/java25/bin/java':JAVA.replace('HASH',target).encode(),'runtime/java8/bin/java':b'#!/bin/sh\nexit 99\n',
            'bin/brick-auth':b'#!/bin/sh\nexit 0\n','bin/brick-ui':b'#!/bin/sh\n: >/tmp/green-probe-called\nexit 97\n'}
        for name in ['runtime/headlessmc.jar','runtime/exec-agent.jar','bin/libmc-exec.so','bin/libbrickGL.so','bin/libbrickglfw.so']:
            stubs[name]=b'fixture only'
        for name,data in stubs.items():c.put(APP+'/'+name,FILE,data)
        c.put('TRAILER!!!',0)
    log=HERE/'app-launch.log'
    with log.open('wb') as output:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','896','-smp','2',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=60)
    text=log.read_text(errors='replace');print(text)
    assert result.returncode==0 and 'AOT_APP_SHELL_FLOW_PASS' in text


if __name__=='__main__':main()
