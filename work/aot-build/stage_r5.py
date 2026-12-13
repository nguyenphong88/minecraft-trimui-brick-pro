"""R5: precompute original DFU graph in the image; no original game JAR edits."""
from pathlib import Path
import gzip,json,shutil,stat,subprocess
from build_disk import MOUNT,BUILD
from build_guest import HERE,ROOT,REFERENCE,ANALYSIS,TOOLS,INIT,COMPILER,add_tar
from prepare_sd_fixture import pinned_modules
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,file_hash
from stage_r4 import merge,JAVA


def main(revision='r5',source_revision='r4',runtime_blacklist=True,extra_build_classes=(),extra_metadata=None,prepare_bootstrap=False,extra_runtime_classes=(),extra_image_args=(),builder_headless=False,builder_agent=None,builder_diagnostics_agent=None,runtime_registry=False,toolchain_directory=None,builder_gnu_tools=False):
    revision_record=revision
    destination=HERE/('minecraft-input-'+revision)
    if destination.exists():raise RuntimeError('Refusing to overwrite staged input')
    assert 'PREPARED_ORIGINAL_MINECRAFT_DFU_HOST_PASS' in (HERE/'prepared-dfu-host.log').read_text()
    original=HERE/('minecraft-input-'+source_revision);records=json.loads((original/'manifest.json').read_text())
    source_revision_record=json.loads((original/'revision.json').read_text())
    inherited_runtime_group='--initialize-at-run-time='+','.join(source_revision_record.get('extra_runtime_classes',[]))
    for record in records:assert file_hash(original/'jars'/record['name'])==record['sha256']
    shutil.copytree(original,destination)
    builder_agent=Path(builder_agent) if builder_agent else None
    builder_diagnostics_agent=Path(builder_diagnostics_agent) if builder_diagnostics_agent else None
    for build_only_agent in [p for p in [builder_agent,builder_diagnostics_agent] if p]:
        assert build_only_agent.name in ['brick-spawn-transform-agent.jar','brick-builder-diagnostics-agent.jar'] and build_only_agent.is_file()
        existing=next((record for record in records if record['name']==build_only_agent.name),None)
        if existing:
            assert existing['sha256']==file_hash(build_only_agent)
        else:
            shutil.copyfile(build_only_agent,destination/'jars'/build_only_agent.name)
            records.append({'name':build_only_agent.name,'size':build_only_agent.stat().st_size,
                'sha256':file_hash(build_only_agent),'source':'Own pinned build-only instrumentation; original game and compiler JARs remain unchanged'})
    classes=HERE/('resource-adapter-classes-'+revision);classes.mkdir(exist_ok=True)
    names=['BrickNativeMain','EmbeddedResourceContract','AuthlibJsonContract','PreparedDfu','TargetDataFixers',
        'PreparedDfuNativeContract','MinecraftDfuContractTest','NativeNettyContract','DfuRandomAccess','TargetDfuRandom',
        'MathRuntimeRandomAccess','TargetMathRandom']
    if prepare_bootstrap:names+=['RegistryContract','PreparedBootstrap','ItemRandomAccess','TargetItemRandom',
        'BootstrapStdoutAccess','TargetBootstrapStdout','VertexDataInterner','TargetBakedQuad','BootstrapNativeContract','PreparedBootstrapHostContract','NativeBootstrapFeature']
    if runtime_registry:
        assert not prepare_bootstrap
        names+=['RegistryContract','VertexDataInterner','TargetBakedQuad','RuntimeBootstrapContract','DfuOnlyBuildFeature']
    selected_tools=Path(toolchain_directory) if toolchain_directory else TOOLS
    sdk=selected_tools/'nativeimage-sdk-compile-only.jar'
    graal_archive=selected_tools/'graalvm-arm64.tar.gz'
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',str(destination/'jars/*')+';'+str(sdk),'-d',classes,
        *[HERE/('src/dfu-only/BrickNativeMain.java' if runtime_registry and name=='BrickNativeMain' else 'src/'+name+'.java') for name in names]],check=True)
    if prepare_bootstrap:
        with (HERE/'prepared-bootstrap-host.log').open('wb') as log:
            subprocess.run([JAVA/'java.exe','-Xmx1024m','-XX:+UseSerialGC','-XX:ActiveProcessorCount=2',
                '-Dlog4j.configurationFile='+(destination/'build-log4j.xml').as_uri(),
                '-cp',str(classes)+';'+str(destination/'jars/*')+';'+str(sdk),
                'brick.tools.PreparedBootstrapHostContract'],check=True,stdout=log,stderr=subprocess.STDOUT,timeout=120)
    adapter=destination/'jars/brick-native-adapter.jar'
    subprocess.run([JAVA/'jar.exe','--create','--file',adapter,'-C',classes,'.'],check=True)
    for record in records:
        if record['name']==adapter.name:record.update(size=adapter.stat().st_size,sha256=file_hash(adapter),source='r5 original-DFU image precomputation and native substitution')
    assert file_hash(destination/'jars/1.16.5.jar')=='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
    (destination/'manifest.json').write_text(json.dumps(records,indent=2))
    metadata=destination/'metadata';values=json.loads((metadata/'reflect-config.json').read_text())
    merge(values,[{'name':name,'methods':[{'name':'a','parameterTypes':[]}]} for name in ['w','agb']])
    merge(values,[{'name':'akn','fields':[{'name':n} for n in ['l','p','m']]}])
    merge(values,[{'name':'afm','methods':[{'name':'a','parameterTypes':[]},{'name':'a','parameterTypes':['java.util.Random']}]}])
    merge(values,[{'name':'io.netty.channel.local.'+name,'methods':[{'name':'<init>','parameterTypes':[]}]} for name in ['LocalChannel','LocalServerChannel']])
    if extra_metadata:merge(values,extra_metadata.get('reflect',[]))
    (metadata/'reflect-config.json').write_text(json.dumps(values,indent=2))
    if extra_metadata:
        for kind,incoming in extra_metadata.items():
            if kind=='reflect':continue
            assert kind=='jni'
            path=metadata/(kind+'-config.json');entries=json.loads(path.read_text())
            merge(entries,incoming);path.write_text(json.dumps(entries,indent=2))
    inherited_extra_args=set(source_revision_record.get('extra_image_args',[]))
    args=(destination/'native-image.args').read_text().splitlines()
    args=[a for a in args if not a.startswith('--initialize-at-build-time=brick.nativegame.PreparedDfu')
        and a not in extra_image_args and a not in inherited_extra_args
        and a!=inherited_runtime_group
        and a!='--initialize-at-run-time=brick.nativegame.VertexDataInterner'
        and a!='--initialize-at-run-time=agb,x,w' and a not in ['--initialize-at-run-time=brick.nativegame.DfuRandomAccess$RuntimeHolder','--initialize-at-run-time=brick.nativegame.MathRuntimeRandomAccess$RuntimeHolder']
        and not a.startswith('--initialize-at-run-time=brick.nativegame.ItemRandomAccess$RuntimeHolder')
        and not a.startswith('--initialize-at-run-time=com.sun.jna')
        and not a.startswith('--trace-class-initialization=')
        and a!='-Dlog4j.configurationFile=/minecraft/build-log4j.xml']
    build_classes='brick.nativegame.PreparedDfu'+(',brick.nativegame.PreparedBootstrap' if prepare_bootstrap else '')+',com.mojang.datafixers,com.mojang.serialization'+('' if runtime_blacklist else ',agb,x,w')
    if extra_build_classes:build_classes+=','+','.join(extra_build_classes)
    args=['--initialize-at-build-time='+build_classes,
        *(['--initialize-at-run-time=agb,x,w'] if runtime_blacklist else []),
        '--initialize-at-run-time=brick.nativegame.DfuRandomAccess$RuntimeHolder',
        '--initialize-at-run-time=brick.nativegame.MathRuntimeRandomAccess$RuntimeHolder',
        '-Dlog4j.configurationFile=/minecraft/build-log4j.xml',*args]
    if prepare_bootstrap:args.insert(1,'--initialize-at-run-time=brick.nativegame.ItemRandomAccess$RuntimeHolder,brick.nativegame.BootstrapStdoutAccess$RuntimeHolder,brick.nativegame.VertexDataInterner')
    if runtime_registry:args.insert(1,'--initialize-at-run-time=brick.nativegame.VertexDataInterner')
    if extra_runtime_classes:args.insert(1,'--initialize-at-run-time='+','.join(extra_runtime_classes))
    args+=list(extra_image_args)
    (destination/'native-image.args').write_text('\n'.join(args)+'\n')
    (destination/'build-log4j.xml').write_text('<Configuration status="ERROR"><Appenders><Console name="Console" target="SYSTEM_OUT"><PatternLayout pattern="%level %msg%n"/></Console></Appenders><Loggers><Root level="warn"><AppenderRef ref="Console"/></Root></Loggers></Configuration>\n')
    revision=json.loads((destination/'revision.json').read_text())
    revision.update(revision=revision_record,reason='r4 heap160 level-init OOM; heap192 nativeRSS lowRAM stop. Host DFU initialization retained heap delta47781KiB; native savings require runtime measurement.',
        changes=['Native-image-only agb.b factory returns original precomputed DFU graph','All original schemas/fixers retained; no game JAR byte changed'],
        host_contract='prepared-dfu-host.log: actual1.16.5 synthetic legacy item/entity/block and current data PASS',
        embedded_contract_modes=['--brick-resource-check','--brick-authlib-json-check','--brick-dfu-check','--brick-netty-local-check'],
        physical_test='NOT TESTED',compile_only_sdk_jar_sha256=file_hash(sdk),runtime_blacklist=runtime_blacklist,
        compiler_active_processors=4 if runtime_blacklist else 2,extra_build_classes=list(extra_build_classes))
    if extra_metadata:revision['extra_metadata_counts']={k:len(v) for k,v in extra_metadata.items()}
    revision['prepared_bootstrap_and_weak_quad_sharing']=prepare_bootstrap
    revision['registry_bootstrap_mode']='original runtime' if runtime_registry else 'prepared image' if prepare_bootstrap else 'original runtime without quad sharing'
    revision['extra_runtime_classes']=list(extra_runtime_classes)
    revision['extra_image_args']=list(extra_image_args);revision['builder_headless']=builder_headless
    if builder_agent:revision['builder_agent_sha256']=file_hash(builder_agent)
    revision['builder_diagnostics_agent_sha256']=file_hash(builder_diagnostics_agent) if builder_diagnostics_agent else None
    revision['graal_toolchain_archive_sha256']=file_hash(graal_archive)
    revision['graal_toolchain_archive']=str(graal_archive.relative_to(ROOT))
    (destination/'revision.json').write_text(json.dumps(revision,indent=2))
    init=INIT.replace('echo AOT_GUEST_START',MOUNT+'\necho AOT_GUEST_START')
    init=init.replace('for applet in mkdir ','for applet in mkdir sha256sum sync umount mount ')
    build=BUILD.replace('AOT_R2_','AOT_'+revision_record.upper()+'_').replace('-Ob @','-O2 @')
    if not runtime_blacklist:build=build.replace('-J-XX:ActiveProcessorCount=4','-J-XX:ActiveProcessorCount=2')
    if builder_headless:build=build.replace('-J-XX:ActiveProcessorCount=2','-J-XX:ActiveProcessorCount=2 -J-Djava.awt.headless=true')
    if builder_agent:build=build.replace('/graal/bin/native-image -J-Xmx6144m','/graal/bin/native-image -J-javaagent:/minecraft/jars/'+builder_agent.name+' -J-Xmx6144m')
    if builder_diagnostics_agent:build=build.replace('/graal/bin/native-image ','/graal/bin/native-image -J-javaagent:/minecraft/jars/'+builder_diagnostics_agent.name+' ')
    selected_compiler=COMPILER
    if builder_gnu_tools:
        from gnu_compiler import COMPILER as selected_compiler,add_gnu
        assert json.loads((HERE/'gnu23-compiler-probe/result.json').read_text())['pass']
        init=init.replace('export PATH=/bin ', 'export PATH=/usr/bin:/bin ').replace('export LD_LIBRARY_PATH=/usr/lib:/lib','export LD_LIBRARY_PATH=/usr/lib/aarch64-linux-gnu:/lib/aarch64-linux-gnu:/usr/lib:/lib')
        revision['build_gnu_tools']=json.loads((ROOT/'work/aot-study/gnu23/provenance.json').read_text())
        (destination/'revision.json').write_text(json.dumps(revision,indent=2))
    archive=HERE/('build-'+revision_record+'.cpio.gz')
    if archive.exists():raise RuntimeError('Refusing to overwrite archive')
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox');c.put('bin/sh',LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','etc','output','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.put('etc/hosts',FILE,b'127.0.0.1 localhost\n');c.put('etc/passwd',FILE,b'root:x:0:0:root:/tmp:/bin/sh\n')
        c.put('bin/aot-cc',FILE,selected_compiler.encode());c.put('build-probes.sh',FILE,build.encode())
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode());c.add('load-module',HERE/'load-module')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        if builder_gnu_tools:add_gnu(c)
        print('R5_PACK_GRAAL',add_tar(c,graal_archive,'graal',('man/','legal/')),flush=True)
        print('R5_PACK_ZIG',add_tar(c,TOOLS/'zig-arm64.tar.xz','zig',('doc/','lib/compiler/')),flush=True)
        add_tar(c,TOOLS/'zlib.tar.gz','zlib')
        for path in destination.rglob('*'):
            if path.is_file():c.add('minecraft/'+path.relative_to(destination).as_posix(),path)
        c.put('TRAILER!!!',0)
    print(revision_record.upper()+'_INPUT_READY',file_hash(archive),flush=True)


if __name__=='__main__':main()
