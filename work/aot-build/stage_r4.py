"""Pinned r4: initialize both Mojang resource hooks, full trace, exact online models."""
from pathlib import Path
import gzip,json,shutil,stat,subprocess
from build_disk import MOUNT,BUILD
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from prepare_sd_fixture import pinned_modules
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,file_hash

JAVA=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'


def merge(records,incoming):
    for item in incoming:
        old=next((r for r in records if r.get('name')==item.get('name')),None)
        if old is None:records.append(item);continue
        for key,value in item.items():
            if key=='name':continue
            if isinstance(value,bool):old[key]=old.get(key,False) or value
            elif isinstance(value,list):
                for entry in value:
                    if entry not in old.setdefault(key,[]):old[key].append(entry)
            elif key not in old:old[key]=value


def main():
    destination=HERE/'minecraft-input-r4'
    if destination.exists():raise RuntimeError('Refusing to overwrite r4 input')
    original=HERE/'minecraft-input-r3'
    records=json.loads((original/'manifest.json').read_text())
    for record in records:assert file_hash(original/'jars'/record['name'])==record['sha256']
    shutil.copytree(original,destination)
    classes=HERE/'resource-adapter-classes-r4';classes.mkdir(exist_ok=True)
    names=['BrickNativeMain','EmbeddedResourceContract','AuthlibJsonContract','ResourceAdapterHostContract','NativeResourceContractTest']
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',str(destination/'jars/*'),'-d',classes,
        *[HERE/('src/'+name+'.java') for name in names]],check=True)
    with (HERE/'resource-virtual-fs-r4.log').open('wb') as log:
        subprocess.run([JAVA/'java.exe','-Dlog4j2.disableJmx=true','-cp',str(classes)+';'+str(destination/'jars/*'),
            'brick.nativegame.ResourceAdapterHostContract',original/'jars/1.16.5.jar'],check=True,stdout=log,stderr=subprocess.STDOUT,timeout=60)
    adapter=destination/'jars/brick-native-adapter.jar'
    subprocess.run([JAVA/'jar.exe','--create','--file',adapter,
        *[part for name in names[:3] for part in ['-C',str(classes),'brick/nativegame/'+name+'.class']]],check=True)
    for record in records:
        if record['name']==adapter.name:record.update(size=adapter.stat().st_size,sha256=file_hash(adapter),source='r4 resource/JSON adapter sources')
    (destination/'manifest.json').write_text(json.dumps(records,indent=2))
    recovery=HERE/'game-jvm-trace-world-r3-trace-recover-recovered'
    metadata=destination/'metadata'
    selected={}
    for kind in ['reflect','jni']:
        snapshots=sorted(recovery.glob('agent-*--'+kind+'-config.json'))
        if not snapshots:raise RuntimeError('Missing actual runtime trace')
        selected[kind]={'name':snapshots[-1].name,'sha256':file_hash(snapshots[-1])}
        traced=json.loads(snapshots[-1].read_text())
        if kind=='reflect':
            traced=[entry for entry in traced if not entry['name'].startswith('org.apache.logging.log4j')
                and entry['name'] not in ['jakarta.servlet.Servlet','org.osgi.framework.FrameworkUtil','org.lwjgl.system.MemoryManage$DebugAllocator']]
        values=json.loads((metadata/(kind+'-config.json')).read_text());merge(values,traced)
        if kind=='reflect':
            merge(values,json.loads((HERE/'authlib-json-fixture/reflect-config.json').read_text()))
            merge(values,[{'name':'abm','fields':[{'name':'a'},{'name':'b'}],
                'methods':[{'name':'<init>','parameterTypes':['java.lang.String[]']},
                    {'name':'a','parameterTypes':['abk','java.lang.String','java.lang.String','int','java.util.function.Predicate']},
                    {'name':'a','parameterTypes':['abk','vk']}]},
                {'name':'abk','methods':[{'name':'a','parameterTypes':[]},{'name':'values','parameterTypes':[]}]},
                {'name':'vk','methods':[{'name':'<init>','parameterTypes':['java.lang.String','java.lang.String']}]}])
        (metadata/(kind+'-config.json')).write_text(json.dumps(values,indent=2))
    # No broad resource-regex replacement from tracing: keep exact input resources
    # (including roots) and the package's existing built-in Log4j registrations.
    revision=json.loads((destination/'revision.json').read_text())
    revision.update(revision='r4',reason='Actual r3 NPE abm.getResources line106: generatedDir requires clientObject',
        resource_host_contract='MOJANG_REAL_JAR_VIRTUAL_FS_ADAPTER_PASS; b starts null, adapter alone sets it',
        embedded_contract_modes=['--brick-resource-check','--brick-authlib-json-check'],
        trace_metadata=selected,authlib_models='12 response types; synthetic flags/error tests, no real accounts',
        optimization_level='-O2; performance remains NOT TESTED until measured')
    (destination/'revision.json').write_text(json.dumps(revision,indent=2))
    init=INIT.replace('echo AOT_GUEST_START',MOUNT+'\necho AOT_GUEST_START')
    init=init.replace('for applet in mkdir ','for applet in mkdir sha256sum sync umount mount ')
    build=BUILD.replace('AOT_R2_','AOT_R4_').replace('-Ob @','-O2 @')
    archive=HERE/'build-r4.cpio.gz'
    if archive.exists():raise RuntimeError('Refusing to overwrite archive')
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox');c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','etc','output','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('bin/aot-cc',FILE,COMPILER.encode());c.put('build-probes.sh',FILE,build.encode())
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode());c.add('load-module',HERE/'load-module')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        print('R4_PACK_GRAAL',add_tar(c,TOOLS/'graalvm-arm64.tar.gz','graal',('man/','legal/')),flush=True)
        print('R4_PACK_ZIG',add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/')),flush=True)
        add_tar(c,TOOLS/'zlib.tar.gz','zlib')
        for path in destination.rglob('*'):
            if path.is_file():c.add('minecraft/'+path.relative_to(destination).as_posix(),path)
        c.put('TRAILER!!!',0)
    print('R4_INPUT_READY',file_hash(archive),flush=True)


if __name__=='__main__':main()
