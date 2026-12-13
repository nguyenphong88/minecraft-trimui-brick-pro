"""Create a private hardware-test package from verified native game evidence only.

No account/world discovery, physical SD writes, firmware or guest OS bundling.
"""
from pathlib import Path
import hashlib,json,tarfile,zipfile
from datetime import datetime,timezone
from elf_abi import inspect as inspect_elf

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
BASE=ROOT/'outputs/Minecraft-Java-1.16.5-TG4040-FULL-r7-PRIVATE.zip'
TARGET=ROOT/'outputs/Minecraft-Java-1.16.5-TG4040-AOT-TEST01-PRIVATE.zip'
APP='Apps/MinecraftJava/'
REVISION='r27'


def digest(path):
    with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()


def main():
    if TARGET.exists():raise RuntimeError('Refusing to overwrite a published local candidate')
    assert digest(BASE)=='6eee9389f9b216df207be71b9346e49881824ca90be64398eb58277b352d56f9'
    artifacts=HERE/('artifacts-'+REVISION)
    records=json.loads((artifacts/'manifest.json').read_text())
    client=next(r for r in records if r['name']=='minecraft-native')
    for record in records:
        path=artifacts/record['name'];assert digest(path)==record['sha256']
        assert inspect_elf(path)['max_glibc']<=(2,33)
    spawn_static_dir=ROOT/'work/rea-minecraft'/(REVISION+'-candidate')
    spawn_static=json.loads((spawn_static_dir/'spawn-elf-proof.json').read_text())
    spawn_decode=(spawn_static_dir/'spawn-wait-ghidra.txt').read_text()
    assert spawn_static['input_sha256']==client['sha256'] and spawn_static['expected_wait_chunks']==25
    assert spawn_static['function']['symbol'].startswith('MinecraftServer_b_') and spawn_static['function']['size']==3052
    assert [site['offset'] for site in spawn_static['function']['wait_compares']]==[728,888]
    sites=spawn_static['function']['wait_compares'];assert sites and all(site['immediate']==25 for site in sites)
    assert client['sha256'] in spawn_decode and 'AARCH64:LE:64' in spawn_decode
    assert 'VERIFIED_WAIT_CHUNKS=25 SITES='+str(len(sites)) in spawn_decode
    review=json.loads((HERE/('visual-review-'+REVISION+'.json')).read_text())
    assert review['client_sha256']==client['sha256'] and review['menu_visible'] and review['world_visible']
    assert review['first_world_visible']
    menu=json.loads((HERE/review['menu_result']).read_text())
    assert menu['native_client_sha256']==client['sha256'] and menu['game_exit']==['0']
    assert menu['ram_mib']==1024 and menu['completed'] and menu['sd_base_unchanged']
    assert menu['fixture_ram_margin_mib']==32 and menu['fixture_ram_margin_confirmed']
    assert menu['heap_mib']==192 and menu['icu_external_data'] and menu['production_supervisor']
    assert menu['young_generation_max_mib']==16 and menu['malloc_arena_max']==2
    assert menu['small_netty_pools']
    assert not menu['allocation_failure_seen'] and not menu['low_system_memory_stop_seen'] and not menu['outer_low_memory_stop_seen']
    assert menu['kernel49_syscall_filter'] and menu['app_group_remaining']==['0']
    assert menu['no_kernel_oom_increase'] and len(menu['kernel_oom_before'])==1
    world=json.loads((HERE/review['world_result']).read_text())
    assert world['native_client_sha256']==client['sha256']
    assert world['ram_mib']==1024 and world['game_exit']==['0','0'] and world['world_joined'] and world['world_save_started']
    assert world['fixture_ram_margin_mib']==32 and world['fixture_ram_margin_confirmed']
    assert world['saved_level_and_region_present'] and world['world_reload_joined'] and world['world_reload_exit']==['0']
    assert world['completed'] and world['sd_base_unchanged']
    assert world['production_supervisor'] and world['app_group_remaining']==['0','0']
    assert world['kernel49_syscall_filter']
    assert world['heap_mib']==192 and world['icu_external_data']
    assert world['young_generation_max_mib']==16 and world['malloc_arena_max']==2 and not world['server_failure_seen']
    assert world['small_netty_pools'] and world['first_world_joined']
    assert world['first_world_motion_verified'] and world['world_reload_motion_verified']
    assert world['world_reload_position_restored'] and world['world_reload_same_seed']
    for phase in ['first','reload']:
        assert world['player_position_evidence'][phase]['data_version']==2586
    assert not world['allocation_failure_seen'] and not world['low_system_memory_stop_seen'] and not world['outer_low_memory_stop_seen']
    assert world['low_ram_owner']=='production-supervisor-96MiB-2s'
    assert world['no_kernel_oom_increase'] and len(world['kernel_oom_before'])==2
    contracts={}
    for name in ['resources','authlib-json','dfu','netty-local','bootstrap']:
        result=json.loads((HERE/('game-native-contract-'+name+'-'+REVISION+'-result.json')).read_text())
        assert result['completed'] and result['game_exit']==['0'] and result['native_client_sha256']==client['sha256']
        assert result['fixture_ram_margin_mib']==32 and result['fixture_ram_margin_confirmed']
        contracts[name]=result
    for file,markers in {
        'guard/guard-arm64.log':['GUARD_ARM64_PASS','PASS=oom-bias-app-only','PASS=secret-filter','PASS=supervisor-sigkill-cleans-group'],
        'native-exec-guard.log':['SUPERVISED_JVM_TO_AOT_EXEC_PASS','AppGroupRemaining=0'],
        'fixture-guard-ownership.log':['StopReason=LowSystemMemory','AppGroupRemaining=0','KernelOomAfter=0'],
    }.items():
        text=(HERE/file).read_text(errors='replace')
        # The harness prints its PASS after parsing; the guest contains all
        # constituent markers and is the archived source of runtime evidence.
        for marker in markers:
            if marker=='SUPERVISED_JVM_TO_AOT_EXEC_PASS':
                assert 'NATIVE_EXEC_SAME_PID_PASS' in text and 'NATIVE_EXEC_FIXTURE_EXIT=0' in text
            else:assert marker in text
    updates={APP+'bin/minecraft-native':(artifacts/'minecraft-native').read_bytes(),
        APP+'bin/brick-run':(HERE/'guard/bin/brick-run').read_bytes(),
        APP+'runtime/exec-agent.jar':(HERE/'aot-exec-agent.jar').read_bytes(),
        APP+'native-target.sha256':(client['sha256']+'\n').encode(),
        APP+'check.sh':(HERE/'native_check.sh').read_bytes()}
    for name in ['launch.sh','session.sh','config.json','log4j-native.xml']:
        updates[APP+name]=(HERE/'app-template'/name).read_bytes()
    icu=json.loads((HERE/'icu-data-provenance.json').read_text())
    for name,sha in icu['files'].items():
        path=HERE/'icu-data'/name;assert digest(path)==sha
        updates[APP+'icu-data/'+name]=path.read_bytes()
    with zipfile.ZipFile(HERE/'minecraft-input-r4/jars/icu4j-66.1.jar') as jar:
        updates[APP+'licenses/aot-dependencies/icu4j-66.1-LICENSE.txt']=jar.read('LICENSE')
    for record in records:
        if record['name'] not in ('minecraft-native','libawt_xawt.so'):
            updates[APP+'aot-natives/'+record['name']]=(artifacts/record['name']).read_bytes()
    for path in (ROOT/'work/aot-study/lwjgl333').glob('*natives-linux-arm64.jar'):
        with zipfile.ZipFile(path) as source:
            for name in source.namelist():
                if name.endswith('.so'):
                    updates[APP+'aot-natives/'+Path(name).name]=source.read(name)
    build_state=json.loads((HERE/('build-'+REVISION+'-durable.status.json')).read_text())
    spawn=json.loads((HERE/'beans-spawn-provenance-r15.json').read_text())
    build_log=(HERE/('build-'+REVISION+'-durable.serial.log')).read_text(errors='replace')
    assert build_log.index('BRICK_DFU_ONLY_BUILD_FEATURE_READY_REGISTRIES_RUNTIME')<build_log.index('[2/8]')
    for marker in ['BRICK_SPAWN_TRANSFORM_APPLIED=net/minecraft/server/MinecraftServer ORIGINAL_SIGNERS_PRESENT=true EDITED_BYTES=4',
            'BRICK_SPAWN_TRANSFORM_APPLIED=aag ORIGINAL_SIGNERS_PRESENT=true EDITED_BYTES=2']:
        assert marker in build_log
    revision_record=json.loads((HERE/('minecraft-input-'+REVISION)/'revision.json').read_text())
    assert revision_record['builder_agent_sha256']==spawn['builder_agent_sha256']
    assert revision_record['registry_bootstrap_mode']=='original runtime'
    toolchain_archive=ROOT/revision_record.get('graal_toolchain_archive','work/aot-study/toolchain/graalvm-arm64.tar.gz')
    assert toolchain_archive.resolve().is_relative_to((ROOT/'work/aot-study').resolve())
    if revision_record.get('graal_toolchain_archive_sha256'):
        assert digest(toolchain_archive)==revision_record['graal_toolchain_archive_sha256']
    toolchain_provenance=json.loads((toolchain_archive.parent/'provenance.json').read_text())
    assert not json.loads((HERE/('r27-class-init-hierarchy-audit.json')).read_text())['runtime_ancestor_conflicts']
    provenance={'build':'AOT-TEST01','game':'Minecraft Java1.16.5','client':client,
        'packaged_at_utc':datetime.now(timezone.utc).isoformat(),
        'native_build_evidence':{k:build_state.get(k) for k in ['phase','archive_sha256','started_epoch','completed_epoch']},
        'firmware_reference':'TG4040 Stockv1.1.1-20260717, Linux4.9.191, glibc2.33',
        'physical_test':'NOT TESTED','boot':'/mnt/SDCARD/Apps/MinecraftJava/launch.sh',
        'windows_host':'Windows 11 Pro 10.0.26300 x64; Ryzen 7 5700X 8C/16T; 32 GB RAM',
        'native_build':'GraalVM ARM64 Native Image; -O2; compatibility ISA; QEMU Cortex-A53 x4; 12288 MiB build VM, not runtime requirement',
        'build_toolchain':toolchain_provenance,
        'revision':json.loads((HERE/('minecraft-input-'+REVISION)/'revision.json').read_text()),
        'omitted_optional_library':'libawt_xawt.so; headless mode is forced, no X11 dependency required for the game',
        'game_inputs':json.loads((HERE/('minecraft-input-'+REVISION)/'manifest.json').read_text()),
        'native_embedded_contracts':contracts,
        'icu_external_data':icu,
        'prepared_dfu_init_audit':json.loads((HERE/'dfu-init-provenance.json').read_text()),
        'prepared_dfu_support_init_audit':json.loads((HERE/'dfu-support-init-audit-r9.json').read_text()),
        'netty_metadata':json.loads((HERE/'netty-metadata-provenance-r10.json').read_text()),
        'prepared_bootstrap_experiment':json.loads((HERE/'bootstrap-quad-provenance-r11.json').read_text()),
        'os_native_init':json.loads((HERE/'os-native-init-provenance-r12.json').read_text()),
        'process_state_init':json.loads((HERE/'process-state-init-provenance-r13.json').read_text()),
        'initializer_owners':json.loads((HERE/'initializer-owner-provenance-r14.json').read_text()),
        'beans_and_spawn_budget':json.loads((HERE/'beans-spawn-provenance-r15.json').read_text()),
        'strict_heap':json.loads((HERE/'strict-heap-provenance-r16.json').read_text()),
        'early_bootstrap_experiment':json.loads((HERE/'early-bootstrap-provenance-r17.json').read_text()),
        'bounded_builder_diagnostics':json.loads((HERE/'bounded-diagnostics-provenance-r18.json').read_text()),
        'functional_interface_heap_policy_experiment':json.loads((HERE/'lambda-interface-provenance-r20.json').read_text()),
        'runtime_registry_base_candidate':json.loads((HERE/'runtime-registry-fresh-tls-provenance-r21.json').read_text()),
        'active_runtime_registry':json.loads((HERE/'precise-runtime-registry-provenance-r22.json').read_text()),
        'bytecode_parent_policy_audit':json.loads((HERE/'r27-class-init-hierarchy-audit.json').read_text()),
        'compiled_spawn_static':spawn_static,
        'active_nbt_factories':json.loads((HERE/'nbt-factory-provenance-r26.json').read_text()),
        'active_data_support':json.loads((HERE/'data-support-provenance-r25.json').read_text()),
        'active_tls_policy':json.loads((HERE/'precise-tls-provenance-r24.json').read_text()),
        'thirdparty_data_support':json.loads((HERE/'thirdparty-support-provenance-r23.json').read_text()),
        'spawn_jvm_reference_only':json.loads((HERE/'game-jvm-reference-world-spawn-agent2-study-result.json').read_text()),
        'spawn_jvm_visual_review_only':json.loads((HERE/'spawn-budget-arm64-reference-review.json').read_text()),
        'quad_stats_limit':'Cumulative reused payload bytes are not a retained-heap saving measurement; cache overhead is separate.',
        'visual_review':review,'arm64_menu_result':menu,'arm64_world_result':world,
        'private_only':'Contains locally compiled commercial game and locally staged legal assets. Do not redistribute.'}
    updates['BAO-CAO-AOT-TEST01.json']=json.dumps(provenance,indent=2).encode()
    install=(HERE/'INSTALL-AOT-DRAFT.txt').read_text(encoding='utf-8')
    install=install.replace('BẢN NHÁP: chưa phải chứng nhận gói đã hoàn tất. Kết quả thật được điền khi đóng ZIP.',
        'AOT-TEST01: gói thử trên máy thật; xem kết quả ARM64 và giới hạn trong báo cáo đi kèm.')
    updates['DOC-TRUOC.txt']=install.encode()
    updates['DU-LIEU-HOP-LE.txt']=(HERE/'LEGAL-DATA.txt').read_bytes()
    updates['Source/AOT/game-input-manifest.json']=(HERE/('minecraft-input-'+REVISION)/'manifest.json').read_bytes()
    input_dir=HERE/('minecraft-input-'+REVISION)
    updates['Source/AOT/native-image/native-image.args']=(input_dir/'native-image.args').read_bytes()
    updates['Source/AOT/native-image/revision.json']=(input_dir/'revision.json').read_bytes()
    for path in (input_dir/'metadata').glob('*.json'):
        updates['Source/AOT/native-image/metadata/'+path.name]=path.read_bytes()
    trace_dir=HERE/'traced-metadata-jvm-trace-contract-netty-local-r10-fulltrace'
    for path in trace_dir.glob('metadata--*.json'):
        updates['Source/AOT/netty-arm64-trace/'+path.name]=path.read_bytes()
    trace_result=HERE/'game-jvm-trace-contract-netty-local-r10-fulltrace-result.json'
    updates['Source/AOT/netty-arm64-trace/result.json']=trace_result.read_bytes()
    updates['Source/AOT/prepared-dfu-host-contract.log']=(HERE/'prepared-dfu-host.log').read_bytes()
    for name in ['provenance.json','brick-spawn-transform-agent.jar']:
        updates['Source/AOT/spawn-budget-v2/'+name]=(HERE/'spawn-budget-v2'/name).read_bytes()
    updates['Source/AOT/spawn-budget-experiment/start-ticket-references.json']=(HERE/'spawn-budget-experiment/start-ticket-references.json').read_bytes()
    for name in ['spawn-budget-arm64-reference-review.json','game-jvm-reference-world-spawn-agent2-study-result.json']:
        updates['Source/AOT/'+name]=(HERE/name).read_bytes()
    for name in ['dfu-init-static-audit.json','dfu-init-class-selection.json','dfu-init-provenance.json','netty-local-host.log',
            'dfu-support-init-selection-r9.json','dfu-support-init-audit-r9.json','netty-reflection-audit-r10.json',
            'netty-metadata-provenance-r10.json','netty-local-host-r10.log','bootstrap-host-contract-r11.json',
            'bootstrap-init-selection-r11.json','bootstrap-init-audit-r11.json','quad-bytecode-audit-r11.json',
            'bootstrap-quad-provenance-r11.json','prepared-bootstrap-host.log','vertex-interner-host.log','fixture-guard-ownership.log','os-native-init-provenance-r12.json','process-state-init-provenance-r13.json','initializer-owner-provenance-r14.json','beans-spawn-provenance-r15.json','beans-init-policy-r15.json','spawn-agent-host.log','strict-heap-provenance-r16.json','early-bootstrap-provenance-r17.json','bounded-diagnostics-provenance-r18.json','lambda-interface-provenance-r20.json','r18-lambda-interface-audit.json','r18-lambda-interface-selection.json','runtime-registry-fresh-tls-provenance-r21.json','r20-extra-interface-audit.json','r20-extra-interface-selection.json','precise-runtime-registry-provenance-r22.json','thirdparty-support-provenance-r23.json','r23-thirdparty-support-selection.json','r23-thirdparty-support-audit.json','precise-tls-provenance-r24.json','data-support-provenance-r25.json','r24-data-support-selection.json','r24-data-support-audit.json','r24-data-support-exact-bytecode.txt','nbt-factory-provenance-r26.json','quad-test-api-provenance-r27.json','nbt-factory-audit-r26.json','nbt-factory-selection-r26.json','nbt-factory-static-audit-r26.json','nbt-factory-bytecode-r26.txt','r27-class-init-hierarchy-audit.json']:
        updates['Source/AOT/'+name]=(HERE/name).read_bytes()
    for name in ['guard-review.json','provider-check.json','guard-inspect.json','MinecraftGuardAudit.java','inspect_guard.ps1','guard-results/guard-static.txt','guard-results/guard-functions.c']:
        updates['Source/AOT/rea-ghidra/'+name]=(ROOT/'work/rea-minecraft'/name).read_bytes()
    for name in ['r25-brigadier-no-capture-proof.json','r25-brigadier-lambda-bytecode.txt']:
        updates['Source/AOT/'+name]=(HERE/name).read_bytes()
    for name in ['audit_spawn_elf.py','MinecraftSpawnAudit.java','inspect_spawn.ps1','spawn-audit-readiness.json','r10-baseline/spawn-elf-proof.json','r10-baseline/spawn-wait-ghidra.txt']:
        updates['Source/AOT/rea-ghidra/'+name]=(ROOT/'work/rea-minecraft'/name).read_bytes()
    for name in ['spawn-elf-proof.json','spawn-wait-ghidra.txt']:
        updates['Source/AOT/rea-ghidra/candidate/'+name]=(spawn_static_dir/name).read_bytes()
    updates['Source/AOT/dfu-patch-provenance.json']=(HERE/'dfu-lazy-experiment/provenance-and-contracts.json').read_bytes()
    for key,name in [('menu_frame','native-menu.png'),('first_world_frame','native-first-world.png'),('world_frame','native-world-reload.png')]:
        path=(HERE/review[key]).resolve()
        if not path.is_relative_to(HERE.resolve()):raise ValueError('Review image outside fixture workspace')
        updates['Source/AOT/evidence/'+name]=path.read_bytes()
    for folder in ['launcher-src','guard/src']:
        for path in (HERE/folder).rglob('*'):
            if path.is_file():updates['Source/AOT/'+path.relative_to(HERE).as_posix()]=path.read_bytes()
    for name in ['DfuLazyPatch.java','BrickNativeMain.java','EmbeddedResourceContract.java','AuthlibJsonContract.java','NativeResourceContractTest.java','ResourceAdapterHostContract.java',
            'PreparedDfu.java','TargetDataFixers.java','PreparedDfuNativeContract.java','PreparedDfuHostContract.java','MinecraftDfuContractTest.java',
            'DfuRandomAccess.java','TargetDfuRandom.java','NativeNettyContract.java','DfuInitAudit.java',
            'MathRuntimeRandomAccess.java','TargetMathRandom.java','NettyReflectionAudit.java',
            'RegistryContract.java','RuntimeBootstrapContract.java','DfuOnlyBuildFeature.java','NativeBootstrapFeature.java','PreparedBootstrap.java','PreparedBootstrapHostContract.java','BootstrapHostMeasure.java',
            'ItemRandomAccess.java','TargetItemRandom.java','BootstrapStdoutAccess.java','TargetBootstrapStdout.java',
            'VertexDataInterner.java','VertexInternerHostContract.java','TargetBakedQuad.java','BakedQuadAudit.java','BootstrapNativeContract.java',
            'SpawnTransformAgent.java','BuilderDiagnosticsAgent.java','SpawnAgentHostContract.java','SpawnTicketAudit.java','InitHierarchyAudit.java','NbtFactoryAudit.java','game_fixture_run.c','kernel49_filter.h','capture_fixture.c','capture_input_contract.c']:
        updates['Source/AOT/src/'+name]=(HERE/'src'/('dfu-only/BrickNativeMain.java' if name=='BrickNativeMain.java' else name)).read_bytes()
    for name in ['stage_r3.py','stage_r4.py','stage_r5.py','stage_r6.py','stage_r7.py','stage_r8.py','stage_r9.py','stage_r10.py','stage_r11.py','stage_r12.py','stage_r13.py','stage_r14.py','stage_r15.py','stage_r16.py','stage_r17.py','stage_r18.py','stage_r20.py','stage_r21.py','stage_r22.py','stage_r23.py','stage_r24.py','stage_r25.py','stage_r26.py','stage_r27.py','build_diagnostics_agent.py','prepare_beans_policy.py','prepare_spawn_budget.py','build_spawn_agent.py','audit_bootstrap.py','test_bootstrap_host.py','audit_r9.py','stage_app.py','build_launcher.py','package_aot.py','elf_abi.py','prepare_icu_fixture.py','test_minecraft.py','test_prepared_dfu.py','fixture_nbt.py','test_fixture_nbt.py','build_fixture_run.py','test_fixture_guard_ownership.py']:
        updates['Source/AOT/'+name]=(HERE/name).read_bytes()
    for path in (HERE/'dependency-notices').glob('*'):
        if path.is_file():updates[APP+'licenses/aot-dependencies/'+path.name]=path.read_bytes()
    # Preserve Graal/OpenJDK notices for the native runtime and its sidecars.
    with tarfile.open(toolchain_archive) as source:
        for entry in source:
            relative=entry.name.partition('/')[2]
            if entry.isfile() and relative.startswith('legal/'):
                updates[APP+'licenses/graal-native/'+relative[6:]]=source.extractfile(entry).read()
    with zipfile.ZipFile(BASE) as source:
        for name in source.namelist():
            if not name.startswith(APP) or name.endswith('/') or name in updates:continue
            relative=name[len(APP):]
            if relative=='startup-events.awk':continue # no log-filter process in the supervised launcher
            if relative.startswith(('data/launcher-private/','logs/')) or '/saves/' in relative:
                raise RuntimeError('Unexpected private data in pinned base package')
            updates[name]=source.read(name)
    # Native libraries and helpers have an explicit install manifest.
    native_checks={name[len(APP):]:hashlib.sha256(data).hexdigest() for name,data in updates.items()
        if name.startswith(APP) and (name.startswith(APP+'aot-natives/') or name.startswith(APP+'bin/') or name.startswith(APP+'icu-data/')
            or name in [APP+'runtime/exec-agent.jar',APP+'log4j-native.xml'])}
    updates[APP+'native-files.sha256']=''.join(f'{sha}  {name}\n' for name,sha in sorted(native_checks.items())).encode()
    for name,data in updates.items():
        if name.startswith(APP) and name.endswith('.sh'):
            assert b'\r\n' not in data and not data.startswith(b'\xef\xbb\xbf'),name
    pending=TARGET.with_suffix('.pending')
    manifest={}
    with zipfile.ZipFile(pending,'w') as output:
        for name,data in sorted(updates.items()):
            if name.startswith('/') or '..' in Path(name).parts:raise ValueError('Unsafe package path')
            entry=zipfile.ZipInfo(name,(2026,11,28,0,0,0));entry.create_system=3
            executable=name.endswith('.sh') or '/bin/' in name or data[:4]==b'\x7fELF'
            entry.external_attr=(0o100755 if executable else 0o100644)<<16
            output.writestr(entry,data,compress_type=zipfile.ZIP_DEFLATED,compresslevel=4)
            manifest[name]=hashlib.sha256(data).hexdigest()
    with zipfile.ZipFile(pending) as verify:
        assert set(verify.namelist())==set(manifest)
        for name,sha in manifest.items():
            with verify.open(name) as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==sha
        assert not any('/launcher-private/' in n or '/saves/' in n or n.endswith(('.raw','.qcow2','.cpio.gz')) for n in manifest)
        assert sum(n.endswith('/config.json') for n in manifest if n.startswith('Apps/'))==1
        assert b'BRICK_EXEC_NATIVE=' in verify.read(APP+'session.sh')
        assert b'-Xms32m -Xmx192m' in verify.read(APP+'session.sh')
        assert b'MALLOC_ARENA_MAX=2' in verify.read(APP+'session.sh')
        assert b'| awk' not in verify.read(APP+'session.sh')
        assert b'libjvm.so' not in '\n'.join(n for n in manifest if n.startswith(APP+'bin/')).encode()
    pending.replace(TARGET)
    (TARGET.with_suffix('.sha256')).write_text(digest(TARGET)+'  '+TARGET.name+'\n')
    (TARGET.with_suffix('.manifest.json')).write_text(json.dumps(manifest,indent=2))
    print('AOT_HARDWARE_TEST_PACKAGE_VERIFIED',TARGET,TARGET.stat().st_size,digest(TARGET))


if __name__=='__main__':main()
