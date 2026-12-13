"""Stage evidence-based AOT compatibility fixes in a separate, private revision."""
from pathlib import Path
import gzip,hashlib,json,re,shutil,stat,subprocess
from build_disk import MOUNT,BUILD
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from prepare_sd_fixture import pinned_modules
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,file_hash

JAVA=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'


def parameters(signature):
    result=[];index=1
    primitive=dict(B='byte',C='char',D='double',F='float',I='int',J='long',S='short',Z='boolean')
    while signature[index]!=')':
        dimensions=0
        while signature[index]=='[':dimensions+=1;index+=1
        if signature[index]=='L':
            end=signature.index(';',index);name=signature[index+1:end].replace('/','.');index=end+1
        else:name=primitive[signature[index]];index+=1
        result.append(name+'[]'*dimensions)
    return result


def jna_metadata():
    source=(HERE/'jna-4.4.0-dispatch.c').read_text()
    header=(HERE/'jna-4.4.0-dispatch.h').read_text()
    callback=(HERE/'jna-4.4.0-callback.c').read_text()
    classes={key:name.replace('/','.') for key,name in re.findall(r'LOAD_P?CREF\(env,\s*(\w+),\s*"([^"]+)"',source+callback)}
    classes.update(Native='com.sun.jna.Native',System='java.lang.System')
    entries={name:{'name':name} for name in classes.values()}
    def field(owner,name):
        record=entries.setdefault(owner,{'name':owner})
        value={'name':name}
        if value not in record.setdefault('fields',[]):record['fields'].append(value)
    def method(owner,name,signature):
        record=entries.setdefault(owner,{'name':owner})
        value={'name':name,'parameterTypes':parameters(signature)}
        if value not in record.setdefault('methods',[]):record['methods'].append(value)
    for kind,key,name,signature in re.findall(r'LOAD_([MF])ID\(env,\s*\w+,\s*class(\w+),\s*"([^"]+)",\s*"([^"]+)"',source):
        if kind=='M':method(classes[key],name,signature)
        else:field(classes[key],name)
    for key,name,signature in re.findall(r'Get(?:Static)?MethodID\(env,\s*class(\w+),\s*"([^"]+)",\s*"([^"]+)"',source):
        method(classes[key],name,signature)
    for key in re.findall(r'LOAD_PCREF\(env,\s*(\w+),',source):field(classes[key],'TYPE')
    for name in re.findall(r'#define E\w+ "([^"]+)"',header):
        method(name.replace('/','.'),'<init>','(Ljava/lang/String;)V')
    ffi='com.sun.jna.Structure$FFIType$FFITypes'
    for name in ['void','float','double','longdouble','uint8','sint8','uint16','sint16','uint32','sint32','uint64','sint64','pointer']:
        field(ffi,'ffi_type_'+name)
    method('com.sun.jna.ToNativeConverter','nativeType','()Ljava/lang/Class;')
    # Callback exception path in the exact upstream callback.c.
    method('com.sun.jna.Callback$UncaughtExceptionHandler','uncaughtException','(Lcom/sun/jna/Callback;Ljava/lang/Throwable;)V')
    field('com.sun.jna.Native','callbackExceptionHandler')
    return list(entries.values())


def main():
    destination=HERE/'minecraft-input-r3'
    if destination.exists():raise RuntimeError('Refusing to overwrite r3 staged input')
    records=json.loads((HERE/'minecraft-input-r2/manifest.json').read_text())
    for record in records:assert file_hash(HERE/'minecraft-input-r2/jars'/record['name'])==record['sha256']
    shutil.copytree(HERE/'minecraft-input-r2',destination)
    lazy=HERE/'dfu-lazy-experiment/datafixerupper-4.0.26-lazy.jar'
    audit=json.loads((lazy.parent/'provenance-and-contracts.json').read_text())
    assert file_hash(lazy)==audit['output_sha256'] and audit['original_unchanged'] and all(t['result']=='PASS' for t in audit['tests'])
    # Keep the basename for deterministic classpath order; only the staged copy changes.
    for record in records:
        if record['name']=='datafixerupper-4.0.26.jar':
            output=destination/'jars'/record['name'];shutil.copyfile(lazy,output)
            record.update(source=str(lazy),size=output.stat().st_size,sha256=file_hash(output))
    classes=HERE/'resource-adapter-classes-r3';classes.mkdir(exist_ok=True)
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',str(destination/'jars/*'),'-d',classes,HERE/'src/BrickNativeMain.java'],check=True)
    adapter=destination/'jars/brick-native-adapter.jar'
    subprocess.run([JAVA/'jar.exe','--create','--file',adapter,'-C',classes,'.'],check=True)
    records.append({'name':adapter.name,'source':'src/BrickNativeMain.java','size':adapter.stat().st_size,'sha256':file_hash(adapter)})
    metadata=destination/'metadata'
    reflections=json.loads((metadata/'reflect-config.json').read_text())
    def reflect(name,**values):
        entry=next((r for r in reflections if r['name']==name),None)
        if entry is None:entry={'name':name};reflections.append(entry)
        entry.update(values)
    reflect('java.util.BitSet',methods=[{'name':'clone','parameterTypes':[]}])
    reflect('abm',fields=[{'name':'a'}])
    (metadata/'reflect-config.json').write_text(json.dumps(reflections,indent=2))
    jni=json.loads((metadata/'jni-config.json').read_text())
    for record in jna_metadata():
        entry=next((r for r in jni if r['name']==record['name']),None)
        if entry is None:jni.append(record)
        else:
            for key in ('fields','methods'):
                for value in record.get(key,[]):
                    if value not in entry.setdefault(key,[]):entry[key].append(value)
    (metadata/'jni-config.json').write_text(json.dumps(jni,indent=2))
    resources=json.loads((metadata/'resource-config.json').read_text())
    resources['resources']['includes'] += [{'pattern':r'\Qpack.mcmeta\E'},{'pattern':r'\Qpack.png\E'}]
    (metadata/'resource-config.json').write_text(json.dumps(resources,indent=2))
    arguments=(destination/'native-image.args').read_text().replace('net.minecraft.client.main.Main','brick.nativegame.BrickNativeMain')
    (destination/'native-image.args').write_text(arguments)
    (destination/'manifest.json').write_text(json.dumps(records,indent=2))
    provenance={'based_on':'r2 actual 1GiB native fixture failure',
        'fixes':['Register BitSet.clone for Commons Lang DFU clone','Use Mojang generatedDir hook with native resource filesystem',
            'JNI registrations derived from exact upstream JNA4.4.0 C sources','Defer DFU precache; migration contracts PASS'],
        'game_jar_unchanged':True,'sources':{p.name:file_hash(p) for p in HERE.glob('jna-4.4.0-*') if p.is_file()},
        'source_url':'https://github.com/java-native-access/jna/tree/4.4.0/native',
        'physical_TG4040':'NOT TESTED','optimization_level':'-Ob compatibility baseline'}
    (destination/'revision.json').write_text(json.dumps(provenance,indent=2))
    init=INIT.replace('echo AOT_GUEST_START',MOUNT+'\necho AOT_GUEST_START')
    init=init.replace('for applet in mkdir ','for applet in mkdir sha256sum sync umount mount ')
    archive=HERE/'build-r3.cpio.gz'
    if archive.exists():raise RuntimeError('Refusing to overwrite build archive')
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox');c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','etc','output','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('bin/aot-cc',FILE,COMPILER.encode());c.put('build-probes.sh',FILE,BUILD.replace('AOT_R2_','AOT_R3_').encode())
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode());c.add('load-module',HERE/'load-module')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        print('R3_PACK_GRAAL',add_tar(c,TOOLS/'graalvm-arm64.tar.gz','graal',('man/','legal/')),flush=True)
        print('R3_PACK_ZIG',add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/')),flush=True)
        add_tar(c,TOOLS/'zlib.tar.gz','zlib')
        for path in destination.rglob('*'):
            if path.is_file():c.add('minecraft/'+path.relative_to(destination).as_posix(),path)
        c.put('TRAILER!!!',0)
    print('R3_BUILD_INPUT_READY',file_hash(archive),flush=True)


if __name__=='__main__':main()
