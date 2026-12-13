from pathlib import Path
import json,shutil
R=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');o=R/'private/bedrock-v024/expansion';o.mkdir(parents=True,exist_ok=True);shutil.copy2(R/'private/bedrock-v023/expansion/expansion.brtex',o/'expansion.brtex')
for name in ['slice','modules','mainloop','tools','production','containers','stress','wide','performance','launcher']:
 s=(R/f'scripts/test_v023_{name}.py').read_text().replace('v023','v024');s=s.replace('--fixture-v024-tools','--fixture-v023-tools').replace('--self-test-phase v024','--self-test-phase v023');s=s.replace("struct.unpack_from('<I',b,8)[0]==18","struct.unpack_from('<I',b,8)[0]==19")
 if name=='performance':s=s.replace('--fixture-v015-freeze-actors','--fixture-v015-freeze-actors --fixture-v024-freeze-foliage')
 (R/f'scripts/test_v024_{name}.py').write_text(s)
(R/'scripts/v024_save.py').write_text((R/'scripts/v023_save.py').read_text().replace('[0]==18','[0]==19'))
# Existing async gates already target0.24; update format/header imports only.
for name in ['async_save','save_mainloop']:
 p=R/f'scripts/test_v024_{name}.py';s=p.read_text().replace('ACTUAL17_BACKUP18_EXIT','ACTUAL17_BACKUP19_EXIT').replace('from v023_save import','from v024_save import');p.write_text(s)
# Dedicated leaf/migration gate, fresh process384MiB; real released18 synthetic fixture only.
s=(R/'scripts/test_v024_async_save.py').read_text().replace('v024-async-save','v024-foliage').replace('--self-test-phase v024-io','--self-test-phase v024-leaf');s=s.replace('/bin/busybox cp /seed/actual-v17.bin /tmp/contracts/','/bin/busybox cp /seed/actual-v18.bin /tmp/contracts/');s=s.replace("c.put('TRAILER!!!',0)","c.add('seed/actual-v18.bin',R/'private/bedrock-v023/mainloop-arm64/reload-world.bin');c.put('TRAILER!!!',0)");s=s.replace("'worker_contract':'V024_ASYNC_SAVE_BOUND1_NONBLOCKING_POLL_SNAPSHOT_DIRTY_EDIT_ORDER_ERROR_ACTUAL17_BACKUP19_EXIT_DRAIN_PASS'in s","'leaf_contract':'V024_LEAF_DISTANCE4_GRADUAL_BUDGET2_PLACED62_SAVE19_MINEITEM6_ACTUAL18_BYTEBACKUP_PASS'in s");s=s.replace("'background_writer':'SAVE_PROFILE thread=brickrust-save'in s,",'');(R/'scripts/test_v024_foliage.py').write_text(s)
#8environment captures extend the provenGLES harness, each world isolated under/tmp.
s=(R/'scripts/test_v024_tools.py').read_text();s=s.replace("O=R/'private/bedrock-v024/tools-arm64'","O=R/'private/bedrock-v024/environment-arm64'").replace("archive=R/'build/v024-tools.cpio.gz'","archive=R/'build/v024-environment.cpio.gz'");a=s.index('runs=');b=s.index("shell='''",a);runs={n:'--fixture-v024-env '+n+' --fixture-small --frames '+('16'if n=='leafdecay'else'12'if n in ['grass','reachnear','reachfar']else'2')for n in ['waterabove','waterbelow','waterup','leafbefore','leafdecay','grass','reachnear','reachfar']};s=s[:a]+'runs='+repr(runs)+'\n'+s[b:]
a=s.index("checks={'core'");s=s[:a]+'''def block(n,x,y,z):return section(n+'_SAVE')[53+(y*384+z)*384+x]
checks={'core':'CORE_EXIT=0'in s,'all_exit0':all('RUN_'+n+'_EXIT=0'in s for n in runs),'noOOM':re.findall(r'^oom_kill ([0-9]+)',s,re.M)==['0','0'],'no_orphan':'NO_ORPHAN_PASS'in s and 'ORPHAN_FAIL'not in s,'sameELF':file_hash(R/'build/brickrust')==elf,'no_runtime_error':'panicked'not in s and 'BRICKRUST_ERROR'not in s,'underwater_fog_enabled':s.count('WATER_VIEW underwater=true')>=2,'surface_fog_cleared':'V024_ENV_CAMERA underwater=false'in s,'water_below_up_above_distinct':len({images[n]for n in ['waterabove','waterbelow','waterup']})==3,'natural_leaves_gradually_decay':sum(block('leafbefore',x,y,z)==6 for y in [13,14]for x in [59,60,61]for z in [60,61,62])>sum(block('leafdecay',x,y,z)==6 for y in [13,14]for x in [59,60,61]for z in [60,61,62]),'placed_leaf_survives':block('leafdecay',64,14,61)==62,'grass_no_fake_air_item':'MINING_RESULT drop_id=0 text=BLOCK CLEARED - NO ITEM DROP'in s and 'CLEARED AIR'not in s,'reach_near4_5_mined':block('reachnear',60,11,60)==0,'reach_far5_5_rejected':block('reachfar',60,11,59)==3}
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'states':state,'native_elf_sha256':elf,'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill ([0-9]+)',s,re.M),'run':run,'vm_mib':768,'graphics':'Mesa softpipeGLES2 fixture,notStockPowerVR','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items()if k!='states'},indent=2));assert result['pass']
''';(R/'scripts/test_v024_environment.py').write_text(s)
# Candidate asset and source reports inherit unchanged pixels, not new extraction.
for name in ['expansion-textures','tools-reference','tools-contract','production-contract','source-analysis']:
 src=R/f'reports/v023-{name}.json';j=json.loads(src.read_text());
 if name=='expansion-textures':j['output']=str(o/'expansion.brtex');j['inherited_v023_unchanged']=True
 (R/f'reports/v024-{name}.json').write_text(json.dumps(j,indent=2))
for name in ['verify_v024_source_integrity.py','verify_v024_fixture_inputs.py']:
 source=R/'scripts'/name.replace('v024','v023');s=source.read_text().replace('v023','v024');s=s.replace('len(archives)==10','len(archives)==14');(R/'scripts'/name).write_text(s)
# Add explicit environmental freeze to the stationary cache benchmark; runtime game remains active.
p=R/'src/main.rs';s=p.read_text();old='''                for chunk in w.tick_foliage(dt) {
                    renderer.edited(&w, chunk[0] * 16 + 8, chunk[1] * 16 + 8);
                }''';assert old in s;s=s.replace(old,'''                if !args.iter().any(|s|s=="--fixture-v024-freeze-foliage") {for chunk in w.tick_foliage(dt){renderer.edited(&w,chunk[0]*16+8,chunk[1]*16+8);}}
''',1);p.write_text(s)
plan={'version':'0.24.0-ALPHA','status':'INTEGRATED_QA_PENDING','save_version':19,'scope':['Bound1snapshot1backgroundautosavewriter+flushordering+newdiagnostics','Bedrockcontrollerblockrange5','Waterbackfaces+sourcepinnedplainsfog/transition','Naturalleafsupportdistance4+budget2/tick+queue4096+reconciliation','Placedleafblockstate62preservedinsave19','Grassnoitemdropmessage;Glowstonelabel'],'limits':['Naturaldecaytiming andsaplinglootsubsetare native,notfullBedrockRNG/loot','Save18andolderdidnotrecordplacedleafbit: legacyid6treatednatural;newplaced62preserved','NoactualLAVAimplemented:10isGlowstone','Fogplainsprofileonly;noallbiome/NightVision/Conduit','Physical0.24NOTTESTED'],'runtime_gates_planned':14,'no_SD_writes':True};(R/'planning/V024-BROAD-BUNDLE.json').write_text(json.dumps(plan,indent=2));print('V024_MATRIX14_PREPARED')
