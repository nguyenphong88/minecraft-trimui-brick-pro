"""Run actual AOT ELF probes in a 1-GiB ARM64 guest containing no JVM."""
from pathlib import Path
import gzip,hashlib,json,re,stat,struct,subprocess,sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
REFERENCE=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work')
sys.path.insert(0,str(REFERENCE/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash
ANALYSIS=Path('E:/casino-99/analysis')

INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C
export LD_LIBRARY_PATH=/usr/lib:/lib
echo AOT_RUNTIME_NO_JVM_GUEST
head -n 3 /proc/meminfo
if [ -d /graal ] || [ -d /jre ] || [ -x /bin/java ]; then echo UNEXPECTED_JVM_PRESENT; poweroff -f; fi
/native-run /hello -Xms48m -Xmx288m -XX:ActiveProcessorCount=2
echo NATIVE_HELLO_FIXTURE_EXIT=$?
export LD_LIBRARY_PATH=/mesa:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy BRICK_WINDOWED=1
export EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa
export LIBGL_ES=2 LIBGL_GL=21 SDL_NO_SIGNAL_HANDLERS=1 BRICK_RENDER_640=1 BRICK_RENDER_WIDTH=512
export ALSOFT_DRIVERS=null
/native-run /capture-input-contract
echo NATIVE_INPUT_CONTRACT_EXIT=$?
LD_PRELOAD=/capture-fixture.so /native-run /aot-graphics -Xms48m -Xmx288m -XX:ActiveProcessorCount=2 -Dorg.lwjgl.glfw.libname=/app/libbrickglfw.so -Dorg.lwjgl.opengl.libname=/app/libbrickGL.so destroy
echo NATIVE_GRAPHICS_FIXTURE_EXIT=$?
if [ -f /tmp/frame-00.ppm ]; then
 echo FRAME_BEGIN
 /bin/busybox base64 /tmp/frame-00.ppm
 echo FRAME_END
fi
echo NATIVE_AOT_FIXTURE_DONE
poweroff -f
'''

def main():
    assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
    records=[]
    for name in ['hello','aot-graphics']:
        path=HERE/'artifacts'/name;data=path.read_bytes()
        assert data[:6]==b'\x7fELF\x02\x01' and struct.unpack_from('<H',data,18)[0]==183
        versions=[tuple(map(int,v.split(b'.'))) for v in re.findall(rb'\bGLIBC_([0-9.]+)\x00',data)]
        assert max(versions,default=(0,))<=(2,33)
        records.append({'name':name,'size':len(data),'sha256':hashlib.sha256(data).hexdigest(),'max_glibc':max(versions,default=(0,))})
    (HERE/'artifacts/manifest.json').write_text(json.dumps(records,indent=2),encoding='utf-8')
    archive=HERE/'capture-runtime.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output)
        c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','head','poweroff']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,INIT.encode())
        c.add('hello',HERE/'artifacts/hello');c.add('aot-graphics',HERE/'artifacts/aot-graphics')
        c.add('native-run',HERE/'native-run');c.add('capture-fixture.so',HERE/'capture-fixture.so')
        c.add('capture-input-contract',HERE/'capture-input-contract')
        for name in ['libbrickglfw.so','libbrickGL.so']:c.add('app/'+name,ROOT/'work/guard-r7/bin'/name)
        c.add('mesa/libSDL2-2.0.so.0',REFERENCE/'libSDL2-2.0.so.0')
        for path in sorted((REFERENCE/'mesa-arm64').glob('*.so*')):c.add('mesa/'+path.name,path)
        c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}')
        c.put('TRAILER!!!',0)
    log=HERE/'capture-runtime.log'
    with log.open('wb') as output:
        run=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1024','-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,
            '-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=120)
    text=log.read_text(errors='replace')
    payload=re.search(r'FRAME_BEGIN\r?\n(.*?)FRAME_END',text,re.S)
    assert payload
    import base64
    data=base64.b64decode(payload.group(1));header,dimensions,maximum,pixels=data.split(b'\n',3)
    width,height=map(int,dimensions.split())
    assert header==b'P6' and maximum==b'255' and len(pixels)==width*height*3
    offset=((height//2)*width+width//2)*3
    actual=tuple(pixels[offset:offset+3])
    assert all(abs(a-b)<=3 for a,b in zip(actual,(64,128,191))),actual
    (HERE/'capture-test.ppm').write_bytes(data)
    print('CAPTURE_FIXTURE_PIXEL_PASS',width,height,actual)
    print('\n'.join(l for l in text.splitlines() if 'PASS' in l or 'EXIT=' in l))
    for marker in ['NATIVE_HELLO_PASS','NATIVE_HELLO_FIXTURE_EXIT=0','NATIVE_CALLBACK_PASS','JAVA_GL_SHADER_PIXEL_PASS',
                   'FIXTURE_REPEATED_PLAY_AND_ONESHOT_QUIT_PASS','NATIVE_INPUT_CONTRACT_EXIT=0',
                   'FIXTURE_WORLD_MOVEMENT_PRESS_RELEASE_STATES_PASS',
                   'NATIVE_GRAPHICS_AUDIO_PASS','NATIVE_GRAPHICS_FIXTURE_EXIT=0','NATIVE_AOT_FIXTURE_DONE']:
        if marker not in text:raise ValueError('Missing '+marker)
    assert run.returncode==0
    print('NATIVE_AOT_RUNTIME_PASS')

if __name__=='__main__':main()
