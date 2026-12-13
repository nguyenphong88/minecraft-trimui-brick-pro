"""Build Native Image probes inside an isolated ARM64 guest. No host installation."""
from pathlib import Path
import base64,gzip,hashlib,json,os,re,stat,subprocess,sys,tarfile,threading,time

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
REFERENCE=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work')
sys.path.insert(0,str(REFERENCE/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash
ANALYSIS=Path('E:/casino-99/analysis')
TOOLS=ROOT/'work/aot-study/toolchain'

INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
for applet in mkdir uname head cat ln rm cp dirname basename readlink realpath grep sed awk find xargs env which sleep base64 poweroff touch ps; do /bin/busybox ln -sf /bin/busybox /bin/$applet; done
/bin/busybox mkdir -p /usr/bin
/bin/busybox ln -sf /bin/env /usr/bin/env
/bin/busybox ln -s /lib /lib64
/bin/busybox ln -s /usr/lib /usr/lib64
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C
export LD_LIBRARY_PATH=/usr/lib:/lib
export ZIG_LIB_DIR=/zig/lib ZIG_GLOBAL_CACHE_DIR=/tmp/zig-global ZIG_LOCAL_CACHE_DIR=/tmp/zig-local
mkdir -p /output/lib /tmp/zig-global /tmp/zig-local
echo AOT_GUEST_START
uname -a
head -n 3 /proc/meminfo
/graal/bin/java -version
/graal/bin/native-image --version
/zig/zig version
echo AOT_TOOLCHAIN_READY
cd /zlib
for source in adler32 crc32 deflate infback inffast inflate inftrees trees zutil compress uncompr gzclose gzlib gzread gzwrite; do
    /zig/zig cc -target aarch64-linux-gnu.2.33 -mcpu=cortex_a53 -O2 -DHAVE_UNISTD_H -I/zlib -c "$source.c" -o "/output/lib/$source.o" || break
done
/zig/zig ar rcs /output/lib/libz.a /output/lib/*.o
echo AOT_ZLIB_READY
cd /output
sh /build-probes.sh
echo AOT_BUILD_SCRIPT_FINISHED
echo AOT_CONSOLE_READY
exec /bin/sh
'''

BUILD=r'''#!/bin/sh
echo AOT_HELLO_BUILD_START
/graal/bin/native-image -J-Xmx1536m -J-XX:ActiveProcessorCount=4 --parallelism=4 --no-fallback -Ob -march=compatibility --native-compiler-path=/bin/aot-cc -H:+ReportExceptionStackTraces -cp /classes HelloAot /output/hello
code=$?
echo AOT_HELLO_BUILD_EXIT=$code
if [ "$code" != 0 ]; then exit "$code"; fi
/output/hello
echo AOT_HELLO_RUN_EXIT=$?
echo AOT_GRAPHICS_BUILD_START
/graal/bin/native-image -J-Xmx2048m -J-XX:ActiveProcessorCount=4 --parallelism=4 --no-fallback -Ob -march=compatibility --native-compiler-path=/bin/aot-cc -H:+ReportExceptionStackTraces -cp '/classes:/jars/*' --initialize-at-run-time=org.lwjgl '-H:IncludeResources=.*\.so' AotGraphics /output/aot-graphics
code=$?
echo AOT_GRAPHICS_BUILD_EXIT=$code
if [ "$code" != 0 ]; then exit "$code"; fi
for artifact in hello aot-graphics; do
    echo "AOT_ARTIFACT_BEGIN=$artifact"
    base64 "/output/$artifact"
    echo "AOT_ARTIFACT_END=$artifact"
done
echo AOT_ARTIFACTS_WRITTEN
'''

MINECRAFT_BUILD=r'''#!/bin/sh
echo AOT_MINECRAFT_BUILD_START
(
    while [ ! -e /output/build-ended ]; do
        awk '/^MemAvailable:/ { print "AOT_BUILD_MEM_AVAILABLE_KIB=" $2 }' /proc/meminfo
        sleep 30
    done
) &
observer=$!
/graal/bin/native-image -J-Xmx6144m -J-XX:ActiveProcessorCount=4 -Ob @/minecraft/native-image.args
code=$?
touch /output/build-ended
kill "$observer" 2>/dev/null || :
echo AOT_MINECRAFT_BUILD_EXIT=$code
if [ "$code" != 0 ]; then exit "$code"; fi
echo AOT_ARTIFACT_BEGIN=minecraft-native
base64 /output/minecraft-native
echo AOT_ARTIFACT_END=minecraft-native
echo AOT_ARTIFACTS_WRITTEN
'''

COMPILER=r'''#!/bin/sh
case "$*" in
    -v|--version|-dumpmachine|-dumpversion) exec /zig/zig cc -target aarch64-linux-gnu "$@" ;;
esac
exec /zig/zig cc -target aarch64-linux-gnu.2.33 -mcpu=cortex_a53 -I/zlib -L/output/lib "$@"
'''

def add_tar(c,filename,prefix,skip=()):
    with tarfile.open(filename) as t:
        total=0
        for entry in t:
            relative=entry.name.partition('/')[2]
            if not relative or any(relative.startswith(s) for s in skip):continue
            if '..' in Path(relative).parts:raise ValueError('Unsafe archive member')
            name=prefix+'/'+relative
            if entry.isdir():c.put(name,DIR)
            elif entry.issym():c.put(name,LINK,entry.linkname.encode())
            elif entry.isfile() or entry.islnk():
                data=t.extractfile(entry).read();c.put(name,FILE,data);total+=len(data)
            else:raise ValueError(entry.name)
        return total

def prepare(minecraft=False):
    assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
    provenance=json.loads((TOOLS/'provenance.json').read_text())
    assert file_hash(TOOLS/'graalvm-arm64.tar.gz')==provenance['graalvm']['sha256']
    assert file_hash(TOOLS/'zig-arm64.tar.xz')==provenance['zig']['shasum']
    assert file_hash(TOOLS/'zlib.tar.gz')=='9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23'
    archive=HERE/('build-minecraft.cpio.gz' if minecraft else 'build-guest.cpio.gz')
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output)
        c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for directory in ['dev','proc','sys','tmp','etc','output']:c.put(directory,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n')
        c.put('bin/aot-cc',FILE,COMPILER.encode())
        c.put('build-probes.sh',FILE,(MINECRAFT_BUILD if minecraft else BUILD).encode())
        c.add('init',REFERENCE/'fixture-init')
        c.put('test-init',FILE,INIT.encode())
        print('AOT_PACK_GRAAL_BYTES',add_tar(c,TOOLS/'graalvm-arm64.tar.gz','graal',('man/','legal/')),flush=True)
        print('AOT_PACK_ZIG_BYTES',add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/')),flush=True)
        print('AOT_PACK_ZLIB_BYTES',add_tar(c,TOOLS/'zlib.tar.gz','zlib'),flush=True)
        for path in (HERE/'classes').glob('*.class'):c.add('classes/'+path.name,path)
        for path in (ROOT/'work/aot-study/lwjgl333').glob('*.jar'):c.add('jars/'+path.name,path)
        if minecraft:
            source=HERE/'minecraft-input'
            for record in json.loads((source/'manifest.json').read_text(encoding='utf-8')):
                path=source/'jars'/record['name']
                if file_hash(path)!=record['sha256']:raise ValueError('Changed Minecraft build input')
            for path in source.rglob('*'):
                if path.is_file():c.add('minecraft/'+path.relative_to(source).as_posix(),path)
        c.put('TRAILER!!!',0)
    print('AOT_GUEST_ARCHIVE',archive.stat().st_size,flush=True)
    return archive

def extract_artifacts(log):
    content=log.read_bytes()
    for name,payload in re.findall(rb'AOT_ARTIFACT_BEGIN=([\w-]+)\r?\n(.*?)AOT_ARTIFACT_END=\1',content,re.S):
        data=base64.b64decode(payload)
        if data[:6]!=b'\x7fELF\x02\x01':raise ValueError('Not an ELF artifact')
        target=HERE/'artifacts'/name.decode();target.write_bytes(data)
        print('AOT_EXTRACTED',target.name,len(data),hashlib.sha256(data).hexdigest(),flush=True)

def main():
    minecraft='--minecraft' in sys.argv
    archive=prepare(minecraft) if '--reuse' not in sys.argv else HERE/('build-minecraft.cpio.gz' if minecraft else 'build-guest.cpio.gz')
    control=HERE/('control-minecraft.txt' if minecraft else 'control.txt');control.write_text('',encoding='utf-8')
    log=HERE/('build-minecraft.log' if minecraft else 'build-guest.log')
    command=[str(QEMU),'-machine','virt,accel=tcg','-cpu','cortex-a53','-m',('12288' if minecraft else '6144'),'-smp','4',
        '-nodefaults','-display','none','-monitor','none','-serial','stdio','-nic','none','-no-reboot',
        '-kernel',str(KERNEL),'-initrd',str(archive),'-append','console=ttyAMA0 panic=1 rdinit=/init quiet']
    process=subprocess.Popen(command,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (HERE/('minecraft-guest.pid' if minecraft else 'guest.pid')).write_text(str(process.pid),encoding='ascii')
    def send_control():
        sent=0
        while process.poll() is None:
            text=control.read_text(encoding='utf-8')
            if len(text)>sent:
                try:
                    for byte in text[sent:].encode():
                        process.stdin.write(bytes([byte]));process.stdin.flush();time.sleep(.025)
                except (BrokenPipeError,OSError):return
                sent=len(text)
            time.sleep(.5)
    threading.Thread(target=send_control,daemon=True).start()
    started=time.monotonic()
    with log.open('wb',buffering=0) as stream:
        for line in process.stdout:
            stream.write(line)
            if line.startswith((b'AOT_',b'NATIVE_')):print(line.decode(errors='replace').strip(),flush=True)
            if b'AOT_ARTIFACTS_WRITTEN' in line:
                extract_artifacts(log)
                process.stdin.write(b'poweroff -f\n');process.stdin.flush()
            if time.monotonic()-started>10800:
                process.terminate();raise TimeoutError('Native build guest exceeded three hours')
    result=process.wait();extract_artifacts(log)
    print('AOT_GUEST_EXIT',result,flush=True)
    return result

if __name__=='__main__':sys.exit(main())
