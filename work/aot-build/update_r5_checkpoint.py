"""Durable continuation map; no install/account/world inspection."""
import json,time,sys
from datetime import datetime,timezone,timedelta
from pathlib import Path
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
state=json.loads((HERE/'STATUS.json').read_text())
revision=sys.argv[1] if len(sys.argv)>1 else 'r28'
assert revision in ['r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28']
build=json.loads((HERE/('build-'+revision+'-durable.status.json')).read_text())
runner=json.loads((HERE/('background-build-'+revision+'.json')).read_text())
state['active_build']={'revision':revision,'controller_pid':runner['pid'],'controller':'background-build-'+revision+'.json',
    'status_file':'work/aot-build/build-'+revision+'-durable.status.json','serial_file':'work/aot-build/build-'+revision+'-durable.serial.log',
    'runner_log':'work/aot-build/background-build-'+revision+'.log','archive_sha256':build['archive_sha256'],
    'vm':build.get('vm'),'target_output':'artifacts-'+revision,'optimization':'-O2; compatibility ISA',
    'change':'Native-only agb.b() substitution returns original PreparedDfu.FIXER from image heap; original signed game JAR unchanged',
    'host_dfu_init_heap_delta_kib':47781,'native_memory_saving':'NOT YET MEASURED',
    'host_contract':'prepared-dfu-host.log: actual1.16.5 schema item/entity/block legacy migrations and current passthrough PASS',
    'automatic_next_steps':['extract and verify ELF/sidecars hashes+ABI','prepare revision-specific virtual SD incl pinned ICU data',
        'embedded resources, synthetic authlib JSON, preparedDFU and Netty native contracts','menu:1GiB,heap192,young16,arena2,guard,kernel49,600s',
        'if menu exit0: default demo world create/save/reload with same policy,1800s per launch'],
    'failure_behavior':'Compiler failure is checkpointed with diagnostic VM preserved; inspect error and quit only that VM before next revision. Do not change the pinned initramfs.'}
state['r5_failure']='Class agb initialized by PreparedDfu conflicts with forced runtime policy at phase1; diagnostic checkpoint retained, VM explicitly quit. r6 marks prepared holders build-time and uses compilerActiveProcessorCount2 to match runtime.'
state['r6_failure']='Image heap contained agu (a DataFixer) with runtime class policy. r7/r8 mark211 actual mapped datafix classes after static audit. Diagnostic checkpoint retained; VM explicitly quit.'
state['r7_failure']='Graal rejects final modifier on Alias fields. r8 removes final and explicitly reconfigures runtime logging before resource setup. Diagnostic checkpoint retained; VM explicitly quit.'
state['r8_failure']='Phase2 after31m29: 168 DFU-initialized support classes conflict with runtime policy. Exact class list and bytecode audited for r9; diagnostic checkpoint retained and VM explicitly quit.'
state['r9_details']={'support_classes':168,'selection':'dfu-support-init-selection-r9.json',
    'static_audit':'dfu-support-init-audit-r9.json','mapped_dfu_classes':211,
    'runtime_random':'Separate fresh runtime holders for aip.a and afm.c; no build-time random seed in game',
    'logging':'Explicit runtime reconfigure to app log4j configuration',
    'native_memory_saving':'NOT YET MEASURED','physical_device':'NOT TESTED'}
state['r9_native_failure']='Netty LocalServerChannel init fails: ResourceLeakDetector.addExclusions cannot query AbstractByteBufAllocator.toLeakAwareBuffer. resources/authlib/dfu native contracts PASS; no R9 package.'
state['r9_menu_diagnostic']={'result':'game-native-menu-exit-r9-dfu-mem-result.json',
    'exit':0,'process_peak_hwm_kib':724216,'sampled_min_available_kib':151524,
    'memory_delta_from_r4_menu_kib':772504-724216,
    'comparison_limit':'Combined configuration comparison: R4 menu had default young-generation/allocator; R9 uses16MiB/arenas2. Not an isolated DFU saving measurement.',
    'app_group_remaining':0,'no_kernel_oom_increase':True,
    'actual_reviewed_frame':'native-menu-exit-r9-dfu-mem-frames/frame-02.png',
    'world':'NOT PASSED; known Netty blocker','physical_TG4040':'NOT TESTED'}
state['r10_details']={'input_archive_sha256':'38b9b8882072ef6057a149cb1272743a89189df088ff67736610bcb4570ab392',
    'change':'Merge metadata from actual Graal ARM64 local-channel bind/connect/pooled-direct-buffer echo/clean shutdown trace; query methods of 3 audited leak-exclusion classes',
    'trace':'game-jvm-trace-contract-netty-local-r10-fulltrace-result.json: exit0; not native proof',
    'provenance':'netty-metadata-provenance-r10.json','audit':'netty-reflection-audit-r10.json',
    'unchanged':'Original game/Netty JARs, DFU schemas, runtime memory and guard policy',
    'physical_TG4040':'NOT TESTED'}
if (HERE/'artifacts-r10/manifest.json').exists():
    state['r10_details'].update(build='PASS;50m34 compiler time',
        client=next(r for r in json.loads((HERE/'artifacts-r10/manifest.json').read_text()) if r['name']=='minecraft-native'),
        native_contract_results={p.name:json.loads(p.read_text()) for p in HERE.glob('game-native-contract-*-r10-result.json')},
        menu_world_results={p.name:json.loads(p.read_text()) for pattern in ['game-native-menu-exit-r10*-result.json','game-native-world-r10*-result.json'] for p in HERE.glob(pattern)},
        extra_candidate='background-world-r10-pools.json; independent1GiB default-demo world save/reload with small Netty pools, heap192/new16/arena2/guard/kernel49')
if (HERE/'artifacts-r9/manifest.json').exists():
    client=next(r for r in json.loads((HERE/'artifacts-r9/manifest.json').read_text()) if r['name']=='minecraft-native')
    state['r9_details'].update(build='PASS;57m19 compiler time',client=client,
        native_contract_results={p.name:json.loads(p.read_text()) for p in HERE.glob('game-native-contract-*-r9-result.json')})
state['r8_details']={'host_dfu_init_heap_delta_kib':47781,'host_current_and_legacy':'PASS prepared-dfu-host.log',
    'mapped_classes':211,'audit':'dfu-init-static-audit.json','mapping_source':'dfu-init-provenance.json',
    'reviewed_hazard':'aip.a Random is redirected with InjectAccessors to runtime-only DfuRandomAccess$RuntimeHolder; fresh per process seed',
    'native_contracts':['resources','authlib-json','dfu','netty-local'],'native_memory_saving':'NOT YET MEASURED',
    'guard':'owned-group-aot-r2; app-only oom_score_adj500; full ARM64 checks PASS including scoped bias, parent/supervisor death and MainUI cleanup',
    'launcher':'Final heap192/new16/arena2 same-PID JVM25 -> AOT graphics probe PASS; app flow stubbed PASS',
    'no_distribution_zip_yet':True}
state['current_native_world_test']=None
state['r10_final_blockers']={
    'client_sha256':'4e9f4f5f86329530dc06b7ccea79f2741802f1d765baaa34e026c93d521c9fe9',
    'native_contracts':'resources/authlib-json/dfu/netty-local PASS; menu PASS',
    'heap192_world':'FAIL125 lowRAM, also with small Netty pools; no join',
    'heap160_world':'FAIL despite exit0: Event=MemoryAllocationError; no join. Actual group0 and kernelOOM0->0.',
    'raw_gc_study':'Incomplete; full-GC old heap reached180.6MiB, world remained0%. Not native acceptance.',
    'zip':'No native package offered'}
state['r11_plan']={'archive_sha256':'3dce1cc63134f73517245176f697210b4e98728c8bdc034aac99aed6a5a39b25',
    'change':'Original registry bootstrap in image heap plus weak sharing of immutable vanilla quad payloads',
    'bootstrap_reference':'bootstrap-host-contract-r11.json;763blocks/976items/17112states; ID/order/contentSHA match Windows AMD64 and GraalJVM21 ARM64',
    'arm_initializer_audit':'bootstrap-init-audit-r11.json;2118 actually initialized pinned classes;17 reviewed hazards',
    'runtime_isolation':'afm/aip/blx RNGs fresh and separate; original stdout captured at runtime; build streams restored',
    'quad_validation':'quad-bytecode-audit-r11.json; no subclasses/one ctor write/three read-only getters; host bytes/collisions/concurrency/weak lifetime PASS',
    'host_prepared_bootstrap':'prepared-bootstrap-host.log PASS registry hashes and stream restoration',
    'automatic_native_contracts':['resources','authlib-json','dfu','netty-local','bootstrap'],
    'runtime_policy':'1GiB;heap192/new16/arena2/smallNetty/guard96MiB2s/kernel49',
    'world_gate':'First actual join, no allocation error or lowRAM stop, saved level/region, reload join, exit0 twice, group0 twice, no kernelOOM increase, actual images',
    'fixture_fix':'Actual production guard owns lowRAM policy; outer timeout remains. fixture-guard-ownership.log PASS. Exit0 alone is never acceptance.',
    'native_runtime':'PENDING','physical_TG4040':'NOT TESTED','package':'NOT YET CREATED'}
state['r11_failure']='Phase2: auto-initialized com.sun.jna.platform.win32.Advapi32 during analysis of Windows OSHI getProcessors on Linux ARM64. No ELF. Diagnostic checkpoint retained; verified VM20792 explicitly QMP quit.'
state['r12_active_plan']={'archive_sha256':'9c20a9b7d9b9960e71fcbdce1a1d2f6e3310b61885516f41286feb608d2b6228',
    'base':'r11 registry/bootstrap/quad features, unchanged Java source and original game JAR',
    'fix':'com.sun.jna and oshi initialize at runtime; not included in the2118 audited bootstrap init classes',
    'provenance':'os-native-init-provenance-r12.json',
    'automatic':'5 native contracts; menu; 1GiB default demo world with movement, save and reload under actual production guard96MiB2s',
    'movement_evidence':'Synthetic SDL continue/walk/jump; compare saved level.dat player X/Z with real server login coordinates for first and reload',
    'exit0_not_enough':'Reject allocation error, lowRAM stop, missing first/reload join or missing saved movement',
    'launcher':'Updated agent pins Netty budget; host launch contract, actual JVM25-to-AOT exec/group0 and BusyBox flow(stubauth/game) PASS',
    'fixture':'Movement press/release states, pixel/shader/callback/OpenAL-null and Stock shell syntax PASS; NBT endian/CRC/bounds PASS',
    'physical_TG4040':'NOT TESTED','package':'NOT YET CREATED'}
state['r12_failure']='Phase2 delayed-initialization check:26 classes, including9 JNA core classes forced runtime, AWT/color-profile classes and5 vertex/buffer classes. No ELF. Diagnostic checkpoint retained and verified VM2852 explicitly QMP quit.'
state['r13_active_plan']={'archive_sha256':'264073e8995c08515c7cbc81d3f724de00a181a8b9952c0b288a76e5fae4d5c0',
    'provenance':'process-state-init-provenance-r13.json',
    'change':'Keep JNA/OSHI, java.awt and5 observed vertex/buffer classes runtime; headless builder; exact clinit tracing; six Log4j data helpers build-time',
    'reason':'None of those machine/process/render classes initialized in the actual ARM bootstrap trace. Tesselator owns a2MiB process buffer and must not be baked.',
    'quad_contract':'Non-initializing class lookup for quad/sprite type metadata',
    'automatic_native_contracts':['resources','authlib-json','dfu','netty-local','bootstrap'],
    'runtime_policy':'1GiB;heap192/new16/arena2/smallNetty/actualguard96MiB2s/kernel49',
    'world_gate':'First and reloaded world must join, move, save, no allocation/lowRAM event, group0 twice, kernelOOM unchanged, actual menu/first/reload frames reviewed',
    'retained_outputs':'R9/R10 manifests and every ELF/sidecar SHA reverified; only redundant compiler qcow2 caches deleted, final raw outputs/logs/inputs retained',
    'physical_TG4040':'NOT TESTED','package':'NOT YET CREATED'}
state['r4_final_findings']={'client_sha256':'25cb01529133575f4dea08dd828bb24f3d50f3e98038884407b77b329f1860b1',
    'resources':'PASS','authlib_json':'PASS','menu':'PASS192heap+ICU; actual reviewed frame native-menu-exit-r4-icu192-frames/frame-02.png',
    'world_heap160':'FAIL255: level-init OutOfMemoryError; game-native-world-r4-icu160-progress-result.json, AppGroupRemaining0',
    'world_heap192':'FAIL125 low RAM, including young16/arena2; game-native-world-r4-h192-y16-a2-result.json',
    'old_blind_test':'VM26248 explicitly stopped: cancel-r4-icu160-blind.json; NO ACCEPTANCE',
    'fixture_corrections':['Deduplicated82609960bytes Mesa libraries as symlinks; baselineMemAvailable~788MiB',
        'capture hook consumes action file and permits Play retry; repeatedPlay/oneShotQuit ARM64 PASS',
        'world observer reports spawn progress, detects server failure and retries Play before world starts; BusyBox awk called explicitly'],
    'note':'No R4 AOT ZIP offered. Only a usable world result permits private candidate packaging.'}
if revision in ['r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28']:
    state['active_build']['change']='Delay the three traced native-state initializer families (render, narrator, ImageIO); preserve audited original registry/DFU image precomputation and weak quad sharing'
    state['active_build']['automatic_next_steps']=['Verify ELF/sidecars SHA and ABI',
        'Five same-ELF native contracts: resources, authlib-json, dfu, netty-local, bootstrap',
        '1GiB menu and default demo world: heap192/new16/arena2/smallNetty/production guard96MiB2s/kernel49',
        'Require first/reload join, actual movement, save and no allocation/lowRAM/kernelOOM event']
if revision in ['r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28']:
    state['active_build']['change']='R14 native initializer owners retained at runtime; audited JDK21 concrete Beans runtime policy; six-byte signed-source spawn budget transform at image build, no game JAR/signature or auth changes'
    state['active_build']['spawn_reference']='game-jvm-reference-world-spawn-agent2-study-result.json; JVM-only2GiB control, never native acceptance'
    state['active_build']['compiler_cache_prune']='superseded-failed-vm-cache-prune.json; only stopped r11-r13 generated qcow2 disks removed, r14 diagnostic and all logs/inputs retained'
    state['active_build']['runtime_fixture_margin_mib']=32
    state['active_build']['persistence_gate']='Both saved DataVersion2586; seed unchanged; reload login restores first saved XYZ within0.1block; each launch moves horizontally; all prior OOM/group cleanup gates remain'
    reference=HERE/'game-jvm-reference-world-spawn-agent2-study-result.json'
    if reference.exists():
        state['r15_reference_only']={'scope':'JVM ARM64 2GiB/heap512; never native or hardware acceptance',
            'result':json.loads(reference.read_text()),
            'actual_visual_review':json.loads((HERE/'spawn-budget-arm64-reference-review.json').read_text()),
            'actual_saved_version':json.loads((HERE/'spawn-jvm-saved-level-summary.json').read_text())}
    state['r15_shell_verification']='world-script-syntax.log: WORLD_RELOAD_STOCK_SHELL_SYNTAX_PASS and APP_SHELL_BYTES_STOCK_SYNTAX_PASS; exactLF launcher/session/check bytes under Stock BusyBox; optional checker CRLF normalized'
state['next_after_native_results']=['Check real game_exit and all five native contracts; phase complete alone is not PASS',
    'Inspect actual menu, first world and reloaded world frame images',
    'Integrate final verified runtime flags/allocator in stage_app.py and AotCommand; rebuild agent and rerun native-exec guard',
    'Confirm package_aot.py uses the final verified revision, input SHA and exact runtime flags',
    'Set visual-review JSON only after viewing pixels, then produce and CRC/SHA-verify private TEST01 ZIP',
    'No physical SD copy. Final link to ZIP; Stock hardware remains NOT TESTED until user run.']
state['r13_failure']='Phase2: JNA/RenderSystem/JPEG process-state initializer owners discovered by clinit trace; no ELF. Diagnostic VM10996 explicitly quit after checkpoint.'
state['r14_active_plan']=json.loads((HERE/'initializer-owner-provenance-r14.json').read_text())
state['r14_failure']='Phase2: native-state roots fixed; java.beans.Introspector remained. Diagnostic checkpoint retained and VM26536 explicitly quit.'
state['r15_active_plan']=json.loads((HERE/'beans-spawn-provenance-r15.json').read_text()) if (HERE/'beans-spawn-provenance-r15.json').exists() else None
state['r15_failure']='Phase2: JavaBeansAccessor -> Introspector unexpected initializer. Original signed spawn agent transformations succeeded. Diagnostic VM14204 explicitly quit after checkpoint.'
state['r16_active_plan']=json.loads((HERE/'strict-heap-provenance-r16.json').read_text()) if (HERE/'strict-heap-provenance-r16.json').exists() else None
if revision=='r16':state['active_build']['change']='Official --strict-image-heap separates builder initialization from runtime state; preserve audited original registries/DFU and six-byte signed-source low-memory spawn policy'
state['r16_failure']='Strict heap mode delayed original bootstrap; metadata brx clinit caused codec cycle brx->gm->ayd->gf->brx. Diagnostic VM26456 explicitly quit after checkpoint.'
state['r17_active_plan']=json.loads((HERE/'early-bootstrap-provenance-r17.json').read_text()) if (HERE/'early-bootstrap-provenance-r17.json').exists() else None
if revision=='r17':state['active_build']['change']='Strict image heap plus early original bootstrap in Feature.duringSetup before metadata analysis; signed six-byte spawn policy and all runtime-state isolation retained'
state['r17_failure']='Watchdog exit30:4 workers formatting unsupported image-heap field via cej.toString; exact root diagnostic blocked. Early bootstrap marker observed before phase2. VM5680 explicitly quit after diagnostic checkpoint.'
state['r18_active_plan']=json.loads((HERE/'bounded-diagnostics-provenance-r18.json').read_text()) if (HERE/'bounded-diagnostics-provenance-r18.json').exists() else None
if revision=='r18':state['active_build']['change']='Builder-only bounded ObjectScanner diagnostics to expose strict heap error; validation/watchdog/game/runtime policy unchanged'
state['r18_failure']='Explicit strict heap rejection of generated registry lambdas; six stateless factory/predicate interfaces suggested by compiler, bytecode audit has no fields/clinit/hazards. VM25368 stopped after checkpoint/error capture; compiler exit NOT OBSERVED. cancel-r18-after-known-errors.json prevents resume.'
state['r19_minimal_fallback']=json.loads((HERE/'runtime-registry-provenance-r19.json').read_text())
state['r20_active_plan']=json.loads((HERE/'lambda-interface-provenance-r20.json').read_text()) if (HERE/'lambda-interface-provenance-r20.json').exists() else None
if revision=='r20':state['active_build']['change']='Add exactly6 stateless functional interfaces advised by actual strict image-heap errors; keep full original bootstrap, native-state isolation, spawn25 and all runtime acceptance gates'
state['r20_failure']='FAIL1: additional registry lambdas and Random instances (aup.b worldgen through frozen registries; SecureRandom through HTTPS default socket factory). Diagnostic checkpoint retained, VM1852 explicitly quit. Do not allow frozen RNG seeds.'
state['r21_active_plan']=json.loads((HERE/'runtime-registry-fresh-tls-provenance-r21.json').read_text()) if (HERE/'runtime-registry-fresh-tls-provenance-r21.json').exists() else None
if revision=='r21':state['active_build']['change']='Proven r10 DFU/native metadata plus original runtime registries, fresh TLS,13 audited stateless interfaces, spawn25 and weak quad sharing; all native world/OOM/persistence gates retained'
state['r21_failure']='Early class policy conflict: runtime Guava Predicate parent versus build-time DFU CharMatcher. No ELF. Diagnostic VM16076 explicitly quit.'
state['r22_active_plan']=json.loads((HERE/'precise-runtime-registry-provenance-r22.json').read_text()) if (HERE/'precise-runtime-registry-provenance-r22.json').exists() else None
if revision=='r22':state['active_build']['change']='Precise11 game registry runtime roots plus native/process/TLS families; shared third-party parent interfaces follow strict/inherited policy. Same spawn25, DFU, quad sharing and native acceptance gates.'
state['r22_failure']='FAIL phase2: Log4j PluginType metadata object not explicitly build-time in strict heap mode. No ELF. Diagnostic VM5024 explicitly quit after checkpoint.'
state['r23_active_plan']=json.loads((HERE/'thirdparty-support-provenance-r23.json').read_text()) if (HERE/'thirdparty-support-provenance-r23.json').exists() else None
if revision=='r23':state['active_build']['change']='Runtime game registries with previously ARM-observed853 third-party metadata types; reviewed8 logger threadlocal/version hazards; all process/TLS states runtime and acceptance gates unchanged'
state['client_date']=datetime.now(timezone(timedelta(hours=7))).date().isoformat()
state['checkpoint_epoch']=time.time()
state['r24_active_plan']=json.loads((HERE/'precise-tls-provenance-r24.json').read_text()) if (HERE/'precise-tls-provenance-r24.json').exists() else None
if revision=='r24':state['active_build']['change']='Precise HttpsURLConnection runtime owner; Graal TLS internals retain built-in initialization policy; runtime registries, spawn25, quad sharing and all memory/world gates unchanged'
state['r24_failure']='Explicit strict image-heap rejection in8246 methods; captured17 unique object types; stopped VM29340 after checkpoint, compiler exit NOT OBSERVED. See cancel-r24-after-known-errors.json.'
state['r25_active_plan']=json.loads((HERE/'data-support-provenance-r25.json').read_text()) if (HERE/'data-support-provenance-r25.json').exists() else None
if revision=='r25':state['active_build']['change']='Add exactly10 audited immutable/stateless Unit, NBT, DFU TypeToken and Brigadier interface support types; precise TLS and all native world/memory gates unchanged'
state['r25_failure']='FAIL1: StringTag.TYPE stateless TagType factory ms$1 missing explicit image-heap policy; checkpoint preserved and VM13916 quit, cancel-r25-after-failure.json. No ELF.'
state['r26_active_plan']=json.loads((HERE/'nbt-factory-provenance-r26.json').read_text()) if (HERE/'nbt-factory-provenance-r26.json').exists() else None
if revision=='r26':state['active_build']['change']='Add13 bytecode-verified stateless NBT TagType factories (12new); no fields/clinit, all world/memory/strict-heap gates retained'
state['r28_active_plan']=json.loads((HERE/'compacting-gc-provenance-r28.json').read_text()) if (HERE/'compacting-gc-provenance-r28.json').exists() else None
if revision=='r28':state['active_build']['change']='GraalVM CE23 compacting Serial old generation; same signed game, spawn25, DFU, runtime registries and all world/memory/visual gates'
(HERE/'STATUS.json').write_text(json.dumps(state,indent=2))
with (ROOT/'outputs/AOT-CHECKPOINT-2026-11-28.txt').open('a',encoding='utf-8') as f:
    f.write('\n'+revision+' continuation: native factory precomputes original DFU graph; host initialization heap delta47781KiB, real1.16.5 legacy/current contracts PASS. Native savings pending. Background controller'+str(runner['pid'])+' with checkpoint and automatic native contracts/menu/default-world-save-reload. No AOT SD ZIP yet; R4 menu worked but normal world hit actual heap/RAM blockers. See work/aot-build/STATUS.json.\n')
print(revision.upper()+'_CONTINUATION_CHECKPOINT_WRITTEN',build.get('phase'),build.get('compiler_phase'))
