"""Disposable ARM64 demo fixture: native client at 1 GiB, or JVM metadata tracing.

The virtual SD is opened through QEMU's temporary snapshot. No user accounts,
existing worlds, physical SD cards or original game artifacts are modified.
"""
from pathlib import Path
import argparse,base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,zipfile
from prepare_sd_fixture import pinned_modules,MODULES
from build_guest import add_tar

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
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C LD_LIBRARY_PATH=/usr/lib:/lib
echo GAME_FIXTURE_MODE=@MODE@
head -n 3 /proc/meminfo
fixture_margin_mib=@FIXTURE_MARGIN_MIB@
if [ "$fixture_margin_mib" -gt 0 ]; then
    /bin/busybox dd if=/dev/zero of=/tmp/fixture-stock-ram-reserve bs=1048576 count="$fixture_margin_mib" >/dev/null 2>&1 || { echo GAME_FIXTURE_RAM_RESERVE_FAILED; poweroff -f; }
    echo GAME_FIXTURE_RAM_MARGIN_MIB=$fixture_margin_mib
    head -n 3 /proc/meminfo
fi
hostname brick-aot-fixture
uname -a
NATIVE_NO_JVM_CHECK
for module in MODULE_LIST; do /load-module /modules/$module || { echo SD_MODULE_ERROR; poweroff -f; }; done
attempt=0
while [ ! -b /dev/sda1 ]; do
    attempt=$((attempt+1)); [ "$attempt" -lt 50 ] || { echo SD_DEVICE_MISSING; poweroff -f; }; sleep .1
done
mount -t vfat -o nodev,nosuid,codepage=437,iocharset=utf8 /dev/sda1 /mnt/SDCARD || { echo SD_MOUNT_FAILED; poweroff -f; }
mkdir -p /mnt/SDCARD/minecraft/demo-fixture /metadata
cp /options.txt /mnt/SDCARD/minecraft/demo-fixture/options.txt
export LD_LIBRARY_PATH=@AOT_LIBS@:/mnt/SDCARD/minecraft/bin:/mesa:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy BRICK_WINDOWED=1
export EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa
export LIBGL_ES=2 LIBGL_GL=21 SDL_NO_SIGNAL_HANDLERS=1 BRICK_RENDER_640=1 BRICK_RENDER_WIDTH=512
export ALSOFT_DRIVERS=null BRICK_METRICS=/tmp/performance.log
# This fixture creates an account-free demo directory on a disposable snapshot.
# Preserve its full diagnostic on failure; the production supervisor continues
# to filter real launcher output and never enables this function.
fixture_diagnose() {
    echo SYNTHETIC_DEMO_DIAGNOSTIC_BEGIN
    for diagnostic in /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log /mnt/SDCARD/minecraft/demo-fixture/crash-reports/*.txt; do
        [ -f "$diagnostic" ] && cat "$diagnostic"
    done
    echo SYNTHETIC_DEMO_DIAGNOSTIC_END
}
fixture_export_player() {
    phase="$1"
    if [ -s /mnt/SDCARD/minecraft/demo-fixture/saves/Demo_World/level.dat ]; then
        echo WORLD_LEVEL_BEGIN=$phase
        base64 /mnt/SDCARD/minecraft/demo-fixture/saves/Demo_World/level.dat
        echo WORLD_LEVEL_END=$phase
        echo WORLD_LOGIN_BEGIN=$phase
        grep 'AotDemo.*logged in with entity id' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log
        echo WORLD_LOGIN_END=$phase
    fi
}
cd /mnt/SDCARD/minecraft/demo-fixture || poweroff -f
FIXTURE_OBSERVER
LD_PRELOAD=/capture-fixture.so RUN_COMMAND
code=$?
[ "$code" = 0 ] && [ ! -f /tmp/fixture-server-failure ] && ! grep -Eq 'OutOfMemoryError|Encountered an unexpected exception' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log 2>/dev/null && ! grep -q 'Event=MemoryAllocationError' /mnt/SDCARD/minecraft/logs/native.log 2>/dev/null || fixture_diagnose
if [ -n "${observer_pid:-}" ]; then kill "$observer_pid" 2>/dev/null; wait "$observer_pid" 2>/dev/null; fi
cd /
echo MINECRAFT_FIXTURE_COMMAND_EXIT=$code
if [ -r /mnt/SDCARD/minecraft/logs/native.log ]; then cat /mnt/SDCARD/minecraft/logs/native.log; fi
if [ -r /mnt/SDCARD/minecraft/logs/memory.log ]; then cat /mnt/SDCARD/minecraft/logs/memory.log; fi
[ ! -f /tmp/fixture-player-joined ] || fixture_export_player first
POST_RUN
if [ -f /tmp/performance.log ]; then cat /tmp/performance.log; fi
previous_metadata=/metadata/.no-snapshot
latest_metadata=/metadata/.no-snapshot
for directory in /metadata/agent-*; do
    [ -d "$directory" ] || continue
    previous_metadata=$latest_metadata
    latest_metadata=$directory
done
for file in /metadata/*.json "$previous_metadata"/*.json "$latest_metadata"/*.json; do
    [ -f "$file" ] || continue
    label="$(basename "$(dirname "$file")")--$(basename "$file")"
    echo "METADATA_BEGIN=$label"
    base64 "$file"
    echo "METADATA_END=$label"
done
for file in /tmp/frame-*.ppm; do
    [ -f "$file" ] || continue
    echo "FRAME_BEGIN=$(basename "$file")"
    base64 "$file"
    echo "FRAME_END=$(basename "$file")"
done
sync
umount /mnt/SDCARD || { echo MINECRAFT_FIXTURE_UNMOUNT_ERROR; poweroff -f; }
echo MINECRAFT_FIXTURE_DONE
poweroff -f
'''


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    group=parser.add_mutually_exclusive_group()
    group.add_argument('--trace',action='store_true',help='JVM metadata tracing; does NOT prove AOT compatibility')
    group.add_argument('--reference',action='store_true',help='Uninstrumented JVM rendering control, not native')
    parser.add_argument('--seconds',type=int,default=360)
    parser.add_argument('--heap-mib',type=int,choices=[128,160,176,192,224,256,288,512],default=288,help='Explicit game heap budget, recorded in the result;512 is JVM study only')
    parser.add_argument('--spawn-budget-study',action='store_true',help='JVM reference world only: study the audited separate spawn class overrides; NOT native acceptance')
    parser.add_argument('--fixture-ram-margin-mib',type=int,choices=[0,32],help='Fixture-only resident RAM reserve; r15 native defaults32, all other modes0; never part of the SD app')
    parser.add_argument('--new-mib',type=int,choices=[8,16,24,32],help='Explicit Native Image young-generation maximum')
    parser.add_argument('--malloc-arenas',type=int,choices=[1,2],help='glibc allocator arena cap for this isolated fixture')
    parser.add_argument('--small-netty-pools',action='store_true',help='Test pinned Netty one arena each and 1MiB chunks; does not cap packet size')
    parser.add_argument('--gc-log',action='store_true',help='Synthetic diagnostic only: Native Image GC detail on stdout')
    parser.add_argument('--separate-young-gc',action='store_true',help='Collect young generation separately before a full native GC')
    parser.add_argument('--icu-data',action='store_true',help='Use verified ICU external data from the virtual SD')
    action=parser.add_mutually_exclusive_group()
    action.add_argument('--world',action='store_true',help='Click official Play Demo World after resource loading')
    action.add_argument('--quit-menu',action='store_true',help='Capture then close the menu through SDL_QUIT')
    parser.add_argument('--prepare-only',action='store_true')
    parser.add_argument('--world-ready-wait-seconds',type=int,choices=[30,60,90,120],default=30,help='Allow client world loading after server join; movement and saved-player evidence still mandatory')
    parser.add_argument('--label',default='',help='Unique suffix for fixture evidence files')
    parser.add_argument('--revision',choices=['r2','r3','r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28'],default='r2')
    parser.add_argument('--contract',choices=['resources','authlib-json','dfu','netty-local','bootstrap','bootstrap-host'],help='Native contract, or explicit JVM-only bootstrap host study')
    parser.add_argument('--kernel49',action='store_true',help='Test-only ENOSYS filter for AArch64 calls newer than Linux4.9')
    parser.add_argument('--reload-world',action='store_true',help='Verify saved files, restart the native client and rejoin the same demo world')
    parser.add_argument('--supervised',action='store_true',help='Run the actual native game under the production C supervisor')
    args=parser.parse_args()
    if not 5<=args.seconds<=1800:parser.error('seconds must be 5..1800')
    jvm=args.trace or args.reference
    if args.fixture_ram_margin_mib is None:args.fixture_ram_margin_mib=32 if not jvm and args.revision in ['r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28'] else 0
    if args.heap_mib==512 and not jvm:parser.error('512MiB heap is reserved for JVM study')
    if args.spawn_budget_study and not (args.reference and args.world):parser.error('spawn-budget study requires --reference --world')
    spawn_study=None
    if args.spawn_budget_study:
        spawn_study=json.loads((HERE/'spawn-budget-v2/provenance.json').read_text())
        assert spawn_study['total_changed_bytes']==6 and spawn_study['all_other_bytes_identical']
        assert file_hash(HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar')==spawn_study['agent_sha256']
        for name,sha in [('net/minecraft/server/MinecraftServer.class',spawn_study['output_class_sha256']),
                ('aag.class',spawn_study['server_level_spawn_move']['output_class_sha256'])]:
            assert file_hash(HERE/'spawn-budget-v2/overrides'/name)==sha
    if args.reload_world and (not args.world or jvm):parser.error('--reload-world requires native --world')
    if args.contract and (args.world or args.quit_menu or jvm and not (args.trace and args.contract in ['netty-local','bootstrap-host'])):parser.error('Invalid contract mode')
    if args.contract=='bootstrap-host' and not jvm:parser.error('bootstrap-host is a JVM-only study')
    mode='jvm-trace' if args.trace else 'jvm-reference' if args.reference else 'native'
    if args.contract:mode+='-contract-'+args.contract
    if args.world:mode+='-world'
    if args.quit_menu:mode+='-menu-exit'
    if args.label:
        if not re.fullmatch('[a-z0-9-]{1,24}',args.label):parser.error('invalid label')
        mode+='-'+args.label
    if args.supervised and jvm:parser.error('--supervised is for the actual native client')
    artifact_dir=HERE/('artifacts-'+args.revision)
    binary=artifact_dir/'minecraft-native'
    if not jvm and not binary.exists():raise SystemExit('Full Minecraft AOT executable is not built yet')
    assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
    manifest_path=HERE/'sd-fixture'/('manifest.json' if jvm else 'native-manifest'+('' if args.revision=='r2' else '-'+args.revision)+'.json')
    if args.icu_data:
        if jvm or args.revision not in ['r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28']:parser.error('external ICU fixture requires r4 or later')
        if args.revision=='r4':manifest_path=HERE/'sd-fixture/native-manifest-r4-icu.json'
    if not manifest_path.exists():raise SystemExit('Prepare the file-backed native SD first')
    manifest=json.loads(manifest_path.read_text())
    disk=HERE/'sd-fixture'/manifest['disk']
    assert file_hash(disk)==manifest['sha256']
    memory=2048 if jvm else 1024
    common=f'-Xms32m -Xmx{args.heap_mib}m -XX:ActiveProcessorCount=2 -Djava.awt.headless=true -Dlog4j.configurationFile=/native-log4j.xml -Dorg.lwjgl.glfw.libname=/app/libbrickglfw.so -Dorg.lwjgl.opengl.libname=/app/libbrickGL.so -Djava.library.path=/app/natives -Dorg.lwjgl.librarypath=/app/natives'
    native_libs=manifest.get('native_library_dir','/mnt/SDCARD/minecraft/bin')
    if args.new_mib:common+=' -XX:MaxNewSize='+str(args.new_mib*1024*1024)
    if args.gc_log:common+=' -XX:+PrintGC -XX:+VerboseGC'
    if args.separate_young_gc:common+=' -XX:+CollectYoungGenerationSeparately'
    if args.contract=='bootstrap-host':common=common.replace('-Dlog4j.configurationFile=/native-log4j.xml','-Dlog4j.configurationFile=/bootstrap-build-log4j.xml')
    if args.small_netty_pools:
        common+=' -Dio.netty.allocator.numDirectArenas=1 -Dio.netty.allocator.numHeapArenas=1 -Dio.netty.allocator.pageSize=8192 -Dio.netty.allocator.maxOrder=7'
        if args.contract=='netty-local':common+=' -Djava.util.logging.config.file=/pool-logging.properties'
    if manifest.get('icu_data'):common+=' -Dcom.ibm.icu.impl.ICUBinary.dataPath='+manifest['icu_data']
    if not jvm:common=common.replace('-Djava.library.path=/app/natives','-Djava.library.path='+native_libs+':/app/natives')
    limiter='/fixture-run '+('--kernel49 ' if args.kernel49 else '')+('--guard-owns-ram ' if args.supervised else '')+str(args.seconds)
    game='--demo --username AotDemo --uuid 00000000000000000000000000000000 --accessToken 0 --version 1.16.5 --userType legacy --gameDir /mnt/SDCARD/minecraft/demo-fixture --assetsDir /mnt/SDCARD/minecraft/assets --assetIndex 1.16 --width 512 --height 384'
    if args.contract:game={'resources':'--brick-resource-check','authlib-json':'--brick-authlib-json-check','dfu':'--brick-dfu-check','netty-local':'--brick-netty-local-check','bootstrap':'--brick-bootstrap-check','bootstrap-host':''}[args.contract]
    if jvm:
        agent='-agentlib:native-image-agent=config-output-dir=/metadata,config-write-period-secs=30,config-write-initial-delay-secs=10 ' if args.trace else ''
        main_class=('brick.tools.BootstrapHostMeasure' if args.contract=='bootstrap-host' else 'brick.nativegame.NativeNettyContract') if args.contract else 'net.minecraft.client.main.Main'
        if args.contract=='bootstrap-host':agent+='-Xlog:class+init=info '
        if spawn_study:agent+='-javaagent:/spawn-transform-agent.jar '
        classpath='/contract:/jars/*' if args.contract else '/jars/*'
        command=f"{limiter} /graal/bin/java {agent}-XX:+UseSerialGC {common} -cp '{classpath}' {main_class} {'' if args.contract else game}"
    else:
        data=binary.read_bytes()
        assert data[:6]==b'\x7fELF\x02\x01' and data[18:20]==b'\xb7\x00'
        print('AOT_CLIENT_SHA256',hashlib.sha256(data).hexdigest())
        assert manifest['client_sha256']==file_hash(binary)
        wrapper='/supervisor /mnt/SDCARD/minecraft -- ' if args.supervised else ''
        command=f"{limiter} {wrapper}{manifest['client_path']} {common} {game}"
    observer=''
    if args.world or args.quit_menu:
        observer="( cd /; while ! grep -q 'Created:.*mob_effects' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log 2>/dev/null; do sleep 1; done; sleep 30; echo "+('P' if args.world else 'Q')+" > /tmp/fixture-action; "
        if args.world:observer+="""retry_ticks=0; retries=0
while ! grep -q 'AotDemo joined the game' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log 2>/dev/null; do
/bin/busybox awk 'match($0,/Preparing spawn area: [0-9]+%/) { p=substr($0,RSTART,RLENGTH) } END { if (p) print "GAME_FIXTURE_SPAWN_PROGRESS=" p }' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log
if grep -q 'Encountered an unexpected exception' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log; then echo GAME_FIXTURE_SERVER_FAILURE_SEEN; echo failed > /tmp/fixture-server-failure; echo Q > /tmp/fixture-action; exit 0; fi
retry_ticks=$((retry_ticks+1))
if [ "$retry_ticks" -ge 6 ] && [ "$retries" -lt 10 ] && ! grep -Eq 'Ambiguity between arguments|Starting integrated minecraft server|Preparing start region' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log; then
    retries=$((retries+1)); retry_ticks=0; echo GAME_FIXTURE_MENU_CLICK_RETRY=$retries; echo P > /tmp/fixture-action
fi
sleep 5; done; echo yes > /tmp/fixture-player-joined; echo GAME_FIXTURE_PLAYER_JOINED; sleep CLIENT_READY_WAIT; echo M > /tmp/fixture-action; sleep 30; echo M > /tmp/fixture-action; sleep 30; echo Q > /tmp/fixture-action; """
        observer=observer.replace('CLIENT_READY_WAIT',str(args.world_ready_wait_seconds))
        observer+=") &\nobserver_pid=$!"
    else:observer=''
    post_run=''
    if args.world:
        post_run="grep -q 'Saving worlds' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log && echo GAME_FIXTURE_SAVE_LOG_SEEN\n"
    if args.reload_world:
        post_run+=r'''
if [ "$code" = 0 ] && [ -f /tmp/fixture-player-joined ] && [ -s /mnt/SDCARD/minecraft/demo-fixture/saves/Demo_World/level.dat ]; then
    region_present=0
    for file in /mnt/SDCARD/minecraft/demo-fixture/saves/Demo_World/region/*.mca; do
        [ ! -s "$file" ] || region_present=1
    done
    if [ "$region_present" = 1 ]; then
        echo GAME_FIXTURE_SAVED_LEVEL_AND_REGION_PRESENT
        echo GAME_FIXTURE_RELOAD_BEGIN
        for file in /tmp/frame-*.ppm; do [ ! -f "$file" ] || mv "$file" "${file%.ppm}-first.ppm"; done
        : > /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log
        : > /tmp/fixture-action
        cd /mnt/SDCARD/minecraft/demo-fixture || poweroff -f
        RELOAD_OBSERVER
        LD_PRELOAD=/capture-fixture.so RELOAD_COMMAND
        reload_code=$?
        [ "$reload_code" = 0 ] && [ ! -f /tmp/fixture-server-failure ] || fixture_diagnose
        if [ -n "${observer_pid:-}" ]; then kill "$observer_pid" 2>/dev/null; wait "$observer_pid" 2>/dev/null; fi
        cd /
        echo MINECRAFT_FIXTURE_RELOAD_EXIT=$reload_code
        grep -q 'AotDemo joined the game' /mnt/SDCARD/minecraft/demo-fixture/logs/latest.log && echo GAME_FIXTURE_RELOAD_JOINED
        fixture_export_player reload
        if [ -r /mnt/SDCARD/minecraft/logs/native.log ]; then cat /mnt/SDCARD/minecraft/logs/native.log; fi
        if [ -r /mnt/SDCARD/minecraft/logs/memory.log ]; then cat /mnt/SDCARD/minecraft/logs/memory.log; fi
    fi
fi
'''.replace('RELOAD_OBSERVER',observer).replace('RELOAD_COMMAND',command)
    init=INIT.replace('FIXTURE_OBSERVER',observer).replace('POST_RUN',post_run).replace('NATIVE_NO_JVM_CHECK', '' if jvm else 'if [ -d /graal ] || [ -d /jre ] || [ -x /bin/java ]; then echo UNEXPECTED_JVM_PRESENT; poweroff -f; fi').replace('@MODE@',mode).replace('@AOT_LIBS@',native_libs).replace('MODULE_LIST',' '.join(MODULES)).replace('RUN_COMMAND',command)
    init=init.replace('@FIXTURE_MARGIN_MIB@',str(args.fixture_ram_margin_mib))
    if args.malloc_arenas:init=init.replace('echo GAME_FIXTURE_MODE=',f'export MALLOC_ARENA_MAX={args.malloc_arenas}\necho GAME_FIXTURE_MODE=')
    archive=HERE/f'game-{mode}.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output)
        c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','head','poweroff','sleep','mkdir','mount','umount','cp','mv','sync','cat','base64','basename','dirname','uname','hostname','grep']:
            c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        # Stock glibc 2.33 loads hosts/DNS through separate NSS providers.
        # These fixture-only files came from the same official TG4040 rootfs;
        # omitting them produced a false localhost lookup error in r2.
        for provider in ['files','dns']:
            c.add('lib/libnss_'+provider+'.so.2',HERE/('stock-nss/libnss_'+provider+'-2.33.so'))
        for name in ['dev','proc','sys','tmp','etc','mnt/SDCARD']:c.put(name,DIR)
        if args.small_netty_pools and args.contract=='netty-local':
            c.put('pool-logging.properties',FILE,b'handlers=java.util.logging.ConsoleHandler\n.level=FINE\njava.util.logging.ConsoleHandler.level=FINE\n')
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost brick-aot-fixture\n')
        c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('etc/nsswitch.conf',FILE,b'hosts: files dns\npasswd: files\ngroup: files\n')
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode())
        c.add('capture-fixture.so',HERE/'capture-fixture.so')
        c.add('fixture-run',HERE/'game-fixture-run');c.add('load-module',HERE/'load-module')
        if args.supervised:c.add('supervisor',HERE/'guard/bin/brick-run')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        c.add('options.txt',ROOT/'work/guard-r7/package/Apps/MinecraftJava/options.default.txt')
        c.add('native-log4j.xml',HERE/'app-template/log4j-native.xml')
        if jvm:
            if spawn_study:
                c.add('spawn-transform-agent.jar',HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar')
            if args.contract:
                contract_classes=HERE/('bootstrap-contract-classes' if args.contract=='bootstrap-host' else 'netty-contract-classes')
                for path in contract_classes.rglob('*.class'):
                    c.add('contract/'+path.relative_to(contract_classes).as_posix(),path)
                if args.contract=='bootstrap-host':c.add('bootstrap-build-log4j.xml',HERE/'minecraft-input-r10/build-log4j.xml')
            print('TRACE_JDK_BYTES',add_tar(c,ROOT/'work/aot-study/toolchain/graalvm-arm64.tar.gz','graal',('man/','legal/','jmods/','include/','lib/svm/','lib/static/')),flush=True)
            input_dir=HERE/('minecraft-input' if args.revision=='r2' else 'minecraft-input-'+args.revision)
            for record in json.loads((input_dir/'manifest.json').read_text()):
                path=input_dir/'jars'/record['name']
                assert file_hash(path)==record['sha256']
                c.add('jars/'+path.name,path)
        else:
            assert b'/graal/bin/java' not in init.encode()
        for name in ['libbrickglfw.so','libbrickGL.so']:c.add('app/'+name,ROOT/'work/guard-r7/bin'/name)
        for path in (ROOT/'work/aot-study/lwjgl333').glob('*natives-linux-arm64.jar'):
            with zipfile.ZipFile(path) as z:
                for name in z.namelist():
                    if name.endswith('.so'):c.put('app/natives/'+Path(name).name,FILE,z.read(name))
        c.add('mesa/libSDL2-2.0.so.0',REFERENCE/'libSDL2-2.0.so.0')
        mesa_unique={};mesa_saved=0
        for path in sorted((REFERENCE/'mesa-arm64').glob('*.so*')):
            sha=file_hash(path)
            if sha in mesa_unique:
                c.put('mesa/'+path.name,LINK,mesa_unique[sha].encode());mesa_saved+=path.stat().st_size
            else:
                mesa_unique[sha]=path.name;c.add('mesa/'+path.name,path)
        c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}')
        if not jvm:assert not any(name.startswith(('graal/','jre/','jars/')) or name=='bin/java' for name in c.names)
        c.put('TRAILER!!!',0)
    print('GAME_FIXTURE_PREPARED',mode,'RAM_MIB',memory,'DUPLICATE_MESA_BYTES_REMOVED',mesa_saved,flush=True)
    if args.prepare_only:return
    log=HERE/f'game-{mode}.log'
    with log.open('wb') as output:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m',str(memory),'-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-drive',f'file={disk},format=raw,if=none,id=sd,snapshot=on','-device','qemu-xhci','-device','usb-storage,drive=sd',
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=args.seconds*(2 if args.reload_world else 1)+(600 if args.trace or args.reload_world else 180))
    text=log.read_text(errors='replace')
    player_evidence={}
    from fixture_nbt import player_position,level_summary
    for phase,payload in re.findall(r'WORLD_LEVEL_BEGIN=(first|reload)\r?\n(.*?)WORLD_LEVEL_END=\1',text,re.S):
        evidence={}
        try:
            raw=base64.b64decode(payload);saved=player_position(raw)
            block=re.search(r'WORLD_LOGIN_BEGIN='+phase+r'\r?\n(.*?)WORLD_LOGIN_END='+phase,text,re.S)
            match=re.search(r'at \(([-+\d.eE]+),\s*([-+\d.eE]+),\s*([-+\d.eE]+)\)',block.group(1)) if block else None
            start=[float(n) for n in match.groups()] if match else None
            evidence={'saved_position':saved,'login_position':start,'level_sha256':hashlib.sha256(raw).hexdigest(),
                'horizontal_motion_verified':bool(start and abs(saved[0]-start[0])+abs(saved[2]-start[2])>=0.1)}
            evidence.update(level_summary(raw))
            generated=HERE/'generated-world-evidence';generated.mkdir(exist_ok=True)
            (generated/(mode+'-'+phase+'-level.dat')).write_bytes(raw)
        except (ValueError,KeyError,OSError,EOFError,TypeError,struct.error) as error:evidence={'parse_error':type(error).__name__,'horizontal_motion_verified':False}
        player_evidence[phase]=evidence
    first_saved=player_evidence.get('first',{}).get('saved_position')
    reload_login=player_evidence.get('reload',{}).get('login_position')
    restored_delta=max(abs(a-b) for a,b in zip(first_saved,reload_login)) if first_saved and reload_login else None
    first_seed=player_evidence.get('first',{}).get('world_seed')
    reload_seed=player_evidence.get('reload',{}).get('world_seed')
    destination=HERE/('traced-metadata-'+mode);destination.mkdir(exist_ok=True)
    for name,payload in re.findall(r'METADATA_BEGIN=([\w.-]+)\r?\n(.*?)METADATA_END=\1',text,re.S):
        value=base64.b64decode(payload);json.loads(value)
        (destination/name).write_bytes(value)
        print('TRACE_METADATA',name,len(value))
    frames=HERE/(mode+'-frames');frames.mkdir(exist_ok=True)
    for name,payload in re.findall(r'FRAME_BEGIN=([\w.-]+)\r?\n(.*?)FRAME_END=\1',text,re.S):
        value=base64.b64decode(payload)
        assert value.startswith(b'P6\n')
        (frames/name).write_bytes(value)
    filtered=re.sub(r'(METADATA_BEGIN=.*?METADATA_END|FRAME_BEGIN=.*?FRAME_END)=[^\r\n]+','[fixture file saved]',text,flags=re.S)
    filtered=re.sub(r'WORLD_LEVEL_BEGIN=(first|reload)\r?\n.*?WORLD_LEVEL_END=\1','[synthetic level saved]',filtered,flags=re.S)
    print('\n'.join(l[:500] for l in filtered.splitlines()[-50:]))
    oom_before=[int(x) for x in re.findall(r'KernelOomBefore=(\d+)',text)]
    oom_after=[int(x) for x in re.findall(r'KernelOomAfter=(\d+)',text)]
    report={'mode':mode,'fixture_ram_margin_mib':args.fixture_ram_margin_mib,
        'fixture_ram_margin_confirmed':args.fixture_ram_margin_mib==0 or 'GAME_FIXTURE_RAM_MARGIN_MIB='+str(args.fixture_ram_margin_mib) in text,
        'client_ready_wait_seconds':args.world_ready_wait_seconds,'spawn_budget_jvm_study':spawn_study,'world_requested':args.world,'menu_quit_requested':args.quit_menu,'production_supervisor':args.supervised,'ram_mib':memory,'heap_mib':args.heap_mib,'cpu':'Cortex-A53 x4 QEMU TCG','kernel':'Debian 6.1.0-50-arm64',
        'libc':'TG4040 Stock 2.33','graphics':'SDL offscreen, Mesa softpipe, GL4ES',
        'allocation_failure_seen':'Event=MemoryAllocationError' in text or bool(re.search(r'\bOutOfMemoryError:',text)),
        'low_system_memory_stop_seen':'StopReason=LowSystemMemory' in text,
        'outer_low_memory_stop_seen':'GAME_FIXTURE_LOW_MEMORY_STOP' in text,
        'first_world_joined':'GAME_FIXTURE_PLAYER_JOINED' in text.split('GAME_FIXTURE_RELOAD_BEGIN')[0],
        'low_ram_owner':'production-supervisor-96MiB-2s' if args.supervised else 'fixture-96MiB-2s',
        'player_position_evidence':player_evidence,
        'first_world_motion_verified':player_evidence.get('first',{}).get('horizontal_motion_verified',False),
        'world_reload_motion_verified':player_evidence.get('reload',{}).get('horizontal_motion_verified',False),
        'world_reload_position_restored':restored_delta is not None and restored_delta<=0.1,
        'world_reload_position_max_delta':restored_delta,
        'world_reload_same_seed':first_seed is not None and first_seed==reload_seed,
        'vertex_dedup_stats':[{'calls':int(a),'unique_arrays_created':int(b),'shared_vertex_payload_bytes':int(c)} for a,b,c in re.findall(r'VertexDedupCalls=(\d+) UniqueArraysCreated=(\d+) SharedVertexPayloadBytes=(\d+)',text)],
        'qemu_exit':result.returncode,'completed':'MINECRAFT_FIXTURE_DONE' in text,
        'game_exit':re.findall(r'GAME_FIXTURE_EXIT=([^\s]+)',text),
        'world_joined':'AotDemo joined the game' in text or 'GAME_FIXTURE_PLAYER_JOINED' in text,
        'world_save_started':'Saving worlds' in text or 'GAME_FIXTURE_SAVE_LOG_SEEN' in text,
        'server_failure_seen':'GAME_FIXTURE_SERVER_FAILURE_SEEN' in text or 'Encountered an unexpected exception' in text,
        'saved_level_and_region_present':'GAME_FIXTURE_SAVED_LEVEL_AND_REGION_PRESENT' in text,
        'world_reload_joined':'GAME_FIXTURE_RELOAD_JOINED' in text,
        'world_reload_exit':re.findall(r'MINECRAFT_FIXTURE_RELOAD_EXIT=([^\s]+)',text),
        'native_client_sha256':None if jvm else manifest['client_sha256'],
        'kernel49_syscall_filter':args.kernel49 and 'GAME_FIXTURE_KERNEL49_FILTER=nr-ge291-ENOSYS' in text,
        'source_frame_count':len(list(frames.glob('*.ppm'))),
        'process_peak_hwm_kib':max([int(x) for x in re.findall(r'\bHwmKiB=(\d+)',text)] or [int(x) for x in re.findall(r'\bHWM_KIB=(\d+)',text)] or [0]),
        'sampled_min_available_kib':min([int(x) for x in re.findall(r'(?:\bMemAvailableKiB|\bAVAILABLE_KIB)=(\d+)',text)] or [0]),
        'fixture_duplicate_mesa_bytes_removed':mesa_saved,'icu_external_data':bool(manifest.get('icu_data')),
        'young_generation_max_mib':args.new_mib,'malloc_arena_max':args.malloc_arenas,
        'small_netty_pools':args.small_netty_pools,
        'gc_logging':args.gc_log,'collect_young_separately':args.separate_young_gc,
        'netty_pool_native_budget_logged':all(s in text for s in ['-Dio.netty.allocator.numHeapArenas: 1','-Dio.netty.allocator.numDirectArenas: 1','-Dio.netty.allocator.chunkSize: 1048576']) if args.small_netty_pools and args.contract=='netty-local' else None,
        'kernel_oom_before':oom_before,'kernel_oom_after':oom_after,
        'no_kernel_oom_increase':bool(oom_before) and oom_before==oom_after,
        'emulated_run_wall_ms':[int(x) for x in re.findall(r'GAME_FIXTURE_EXIT=[^\r\n]*WALL_MS=(\d+)',text)],
        'physical_TG4040':'NOT TESTED','log':log.name,'sd_base_unchanged':file_hash(disk)==manifest['sha256']}
    if args.supervised:report['app_group_remaining']=re.findall(r'AppGroupRemaining=(\d+)',text)
    (HERE/f'game-{mode}-result.json').write_text(json.dumps(report,indent=2))
    if not report['completed'] or not report['sd_base_unchanged']:raise RuntimeError('Fixture did not finish cleanly')
    print('GAME_FIXTURE_RECORDED',mode,'(not a device acceptance)')


if __name__=='__main__':main()
