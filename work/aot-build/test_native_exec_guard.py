"""Test the launcher adapter's actual JVM-to-AOT exec, without user authentication data."""
from pathlib import Path
import gzip,hashlib,stat,subprocess,sys,zipfile

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
REFERENCE=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work')
sys.path.insert(0,str(REFERENCE/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash
ANALYSIS=Path('E:/casino-99/analysis')
HASH=hashlib.sha256((HERE/'artifacts/aot-graphics').read_bytes()).hexdigest()
INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C
export LD_LIBRARY_PATH=/mesa:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy BRICK_WINDOWED=1
export EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa
export LIBGL_ES=2 LIBGL_GL=21 SDL_NO_SIGNAL_HANDLERS=1 BRICK_RENDER_640=1 BRICK_RENDER_WIDTH=512
export ALSOFT_DRIVERS=null BRICK_METRICS=/tmp/performance.log
export MALLOC_ARENA_MAX=2
export BRICK_EXEC_LIB=/app/bin/libmc-exec.so BRICK_EXEC_JAVA=/app/runtime/java8/bin/java
export BRICK_APP_ROOT=/app BRICK_EXEC_NATIVE=/app/bin/minecraft-native
export BRICK_NATIVE_SHA256=EXPECTED_HASH
/app/bin/brick-run /app -- /jre/bin/java -Xmx80m -XX:+UseSerialGC -javaagent:/aot-exec-agent.jar -cp /fixture:/hmc.jar NativeExecFixture
code=$?
echo NATIVE_EXEC_FIXTURE_EXIT=$code
cat /app/logs/native.log
pid=$(cat /tmp/before.pid)
grep -q "GamePid=$pid " /tmp/performance.log && echo NATIVE_EXEC_SAME_PID_PASS
echo NATIVE_EXEC_FIXTURE_DONE
poweroff -f
'''.replace('EXPECTED_HASH',HASH)

def main():
    assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
    archive=HERE/'native-exec-guard.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output)
        c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','head','cat','grep','poweroff']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,INIT.encode())
        c.java('25')
        c.add('aot-exec-agent.jar',HERE/'aot-exec-agent.jar')
        c.add('hmc.jar',ROOT/'work/hmc.jar')
        c.add('app/bin/brick-run',HERE/'guard/bin/brick-run')
        c.add('app/bin/libmc-exec.so',ROOT/'work/exec-r6/bin/libmc-exec.so')
        c.add('app/bin/minecraft-native',HERE/'artifacts/aot-graphics')
        c.put('app/runtime/java8/bin/java',FILE,b'#!/bin/sh\nexit 88\n')
        for path in (HERE/'integration-classes').rglob('*.class'):c.add('fixture/'+path.relative_to(HERE/'integration-classes').as_posix(),path)
        for name in ['libbrickglfw.so','libbrickGL.so']:c.add('app/bin/'+name,ROOT/'work/guard-r7/bin'/name)
        for path in (ROOT/'work/aot-study/lwjgl333').glob('*natives-linux-arm64.jar'):
            with zipfile.ZipFile(path) as z:
                for name in z.namelist():
                    if name.endswith('.so'):c.put('app/aot-natives/'+Path(name).name,FILE,z.read(name))
        # Presence of SVM libjava/libjvm must not break launcher HotSpot startup.
        # The adapter adds this directory only to the replacement process env.
        for path in (HERE/'artifacts-r2').glob('lib*.so'):
            c.add('app/aot-natives/'+path.name,path)
        c.add('app/log4j-native.xml',HERE/'app-template/log4j-native.xml')
        c.add('mesa/libSDL2-2.0.so.0',REFERENCE/'libSDL2-2.0.so.0')
        for path in sorted((REFERENCE/'mesa-arm64').glob('*.so*')):c.add('mesa/'+path.name,path)
        c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}')
        c.put('TRAILER!!!',0)
    log=HERE/'native-exec-guard.log'
    with log.open('wb') as output:
        run=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1536','-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,
            '-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=150)
    text=log.read_text(errors='replace')
    print('\n'.join(l for l in text.splitlines() if any(x in l for x in ['PASS','EXIT=','Event=','AppGroupRemaining=','ClientExit=','Exception','Error'])))
    for marker in ['Event=AotTargetVerified','Event=GameGraphicsContextReady','AppGroupRemaining=0','ClientExit=0','NATIVE_EXEC_FIXTURE_EXIT=0','NATIVE_EXEC_SAME_PID_PASS']:
        if marker not in text:raise ValueError('Missing '+marker)
    assert run.returncode==0
    print('SUPERVISED_JVM_TO_AOT_EXEC_PASS')

if __name__=='__main__':main()
