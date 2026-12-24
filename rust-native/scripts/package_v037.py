from pathlib import Path
import json,hashlib,gzip,sys,os,shutil,zipfile,platform,re,stat
R=Path(__file__).resolve().parents[1]
os.chdir(R)
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8'))
def write(p,data):Path(p).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
app=Path('package-v037/Apps/BrickRust')
elf=sha('build/brickrust')
assert elf==read('reports/build.json')['elf_sha256']==sha(app/'bin/brickrust')
assert sha(app/'bin/brickrust-supervisor')==sha('build/brickrust-supervisor')
assert sha('outputs/BrickRust-TG4040-0.36.0-ALPHA.zip')=='6a00033ff87f98b44644477dc1b7b363cf087617f42265c7fe5417bf0b06038d'
previous=read('reports/v036-final-audit.json')
assert previous['native_elf_sha256']==sha('package-v036/Apps/BrickRust/bin/brickrust')
groups={}
notices={}
frames={}
for name in ['core', 'launcher', 'async-save', 'legacy-modules', 'realms', 'save-mainloop', 'gear', 'lobby', 'crossroads', 'gates', 'gateview']:
 folder=Path('private/bedrock-v037')/(name+'-arm64')
 report=folder/'result.json' if folder.is_dir() else Path('reports')/('v037-'+name+'-arm64.json')
 j=read(report)
 assert j['pass'] and j['native_elf_sha256']==elf and all(j.get('checks',{}).values()),name
 assert j['oom_kill_samples']==['0','0'],name
 log=folder/'serial.log' if folder.is_dir() else report.with_suffix('.log')
 serial=log.read_text(errors='replace')
 assert not re.search(r'^(?:RUN_|MODULE_)[a-zA-Z0-9_]+_EXIT=[1-9]',serial,re.M),name
 assert not any(n in serial for n in ["panicked at","BRICKRUST_ERROR","Out of memory:","ORPHAN_FAIL"]),name
 assert 'GAME_FIXTURE_LOW_MEMORY_STOP' not in serial and 'No space left on device' not in serial,name
 notices[name]=[l.strip() for l in serial.splitlines() if l.startswith("gzip: ")]
 assert not notices[name],name
 if name=='lobby':
  assert 'V034_XBOX_TRIGGERS_64_CHORDS_NEUTRAL_MENU_GUARD_PASS' in serial and 'INPUT_EXIT=0' in serial
  assert j['checks']['two_skins'] and 'SKIN_CURRENT BedrockAlex' in serial
 if name=='legacy-modules':assert 'V034_SKIN_TWO_ONLY_STALE_SELECTION_NO_FALLBACK_WRITE_PASS' in serial
 if name=='shopui':
  assert all('WORKSHOP_CAPTURE '+n in serial for n in ['keyboard','ready','batch','search','sort','deposit','copy'])
 if name=='roads':
  assert 'RUN_travel_EXIT=0' in serial and 'RUN_reopen_EXIT=0' in serial
  assert serial.count('LOAD_EXISTING_WORLD /tmp/travel/world-1-crossroads.bin')==1
 if name=='legacy-modules':assert len(set(re.findall(r'MODULE_([a-z0-9_]+)_EXIT=0',serial)))==27
 for scene,digest in j.get('frames_sha256',{}).items():
  assert sha(folder/(scene+'.png'))==digest
  frames[name+'/'+scene]=digest
 groups[name]=dict(report=report.as_posix(),sha256=sha(report),log_sha256=sha(log),frames=len(j.get('frames_sha256',{})),checks=j.get('checks',{}),oom_kill=j['oom_kill_samples'])
assert len(groups)==11 and len(frames)==14,(len(groups),len(frames))
expected={'seed/actual-v27.bin':sha('private/bedrock-v033/roads-arm64/reopen-world.bin'),'seed/actual-v26.bin':sha('private/bedrock-v032/roads-arm64/reopen-world.bin'),'tmp/mods/Trail.brmod':sha(app/'mods/Trail.brmod'),'tmp/stag/mods/active.brmod':sha('package-v037/Snow-Stag.brmod'),'seed/actual-v25.bin':sha('private/bedrock-v031/meadow-arm64/reopen-world.bin'),'seed/actual-v24.bin':sha('private/bedrock-v030/upgrade-arm64/reopen-world.bin'),'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'mnt/SDCARD/Apps/BrickRust/launch.sh':sha(app/'launch.sh'),'mnt/SDCARD/Apps/BrickRust/input.default.cfg':sha(app/'input.default.cfg'),'tmp/pack.brpack':sha('private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha('private/bedrock-v024/expansion/expansion.brtex')}
sd=read('reports/v036-sd-verified.json')
for name,digest in sd['preserved'].items():
 if name.endswith(('.brskin','.brtex','.brpack')):expected['tmp/travel/'+name[5:]]=digest
assert sum(k.startswith('tmp/travel/') for k in expected)==4
for k,digest in sd['preserved'].items():
 if k.endswith(('.brskin','.brtex','.brpack')):
  for part in ['start','skins']:expected['tmp/'+part+'/'+k[5:]]=digest
archives={}
for name in groups:
 p=Path('build/v037-'+name+('-integration.cpio.gz' if name=='containers' else '.cpio.gz' if groups[name]['frames'] else '-test.cpio.gz'))
 assert p.is_file(),p
 verified={}
 with gzip.open(p,'rb') as f:
  while True:
   h=f.read(110);assert len(h)==110 and h[:6]==b'070701',p
   fields=[int(h[6+i*8:14+i*8],16)for i in range(13)]
   size=fields[6];n=fields[11];name=f.read(n).rstrip(b'\0').decode()
   f.read((-110-n)%4)
   if name=='TRAILER!!!':break
   digest=hashlib.sha256();remaining=size
   while remaining:
    b=f.read(min(remaining,1024*1024));assert b;remaining-=len(b)
    if name in expected:digest.update(b)
   f.read((-size)%4)
   if name in expected:
    assert digest.hexdigest()==expected[name],(p,name)
    verified[name]=digest.hexdigest()
 assert elf in verified.values(),p
 if 'homestead' in p.name:assert 'seed/actual-v24.bin' in verified
 if 'crossroads' in p.name:assert 'seed/actual-v27.bin' in verified and 'seed/actual-v25.bin' in verified and 'seed/actual-v26.bin' in verified
 if p.name=='v037-lobby.cpio.gz':assert sum(k.startswith(('tmp/start/','tmp/skins/')) for k in verified)==8
 if p.name=='v037-roads.cpio.gz':assert sum(k.startswith('tmp/travel/') for k in verified)==4 and 'tmp/mods/Trail.brmod' in verified and 'tmp/stag/mods/active.brmod' in verified
 if 'launcher' in p.name:assert len(verified)==3
 archives[p.name]={'sha256':sha(p),'verified':verified}
assert len(archives)==11
write('reports/v037-fixture-inputs.json',archives)
metadata=dict(version='0.37.0-ALPHA',native_elf_sha256=elf,save_version=31,spawn_eggs=["pig","sheep","chicken","cow"],name_tag=True,nether_scale=8,nether_anchor=256,max_portal_pairs=128,end_boss="Emberwing",boss_hp=126,boss_xp=120,controller='Six-axis Xbox profile and Classic fallback',skin_menu=['Alex','Steve'],title_menu=True,world_slots=3,creation_choices=['Generate','Flat Grass','Village','Market','River Wilds','Sunmeadow','Gate Camp'],fast_travel_stops=11,structure_plans=4,autosave_page_bytes=1024,world_mod_profiles=3,world=[512,48,512],dimensions=['Overworld','Nether','The End','The Sift'],districts=['Ember','Frost','Willow Vale','Red Mesa','Pine Coast','River Wilds','Sunmeadow','Crossroads'],crossroads_population=25,connected_regions=11,brmod_version=1,fields=96,district_actor_capacity=32,village_population=8,river_population=3,river_hares=5,cave_beetles=6,professions=6,catalogue_items=214,mod_blocks=4,mod_items_including_blocks=8,mod_recipes=8,controller_search=True,crafting_batch_limit=16,chest_sort_and_deposit=[27,54],physical_TG4040='NOT TESTED',full_Bedrock_parity=False,art='Original built-in art. Local optional sidecars not included.')
write(app/'build-info.json',metadata)
files={f.relative_to('package-v037').as_posix():sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all('/data/' not in n and '/logs/' not in n and not n.endswith(('.cfg.bak','input.cfg','.brskin','.brpack','.brtex','.bin','.log')) for n in files)
assert all(n.split('BrickRust/')[1] in ['mods/Trail.brmod','config.json','icon.png','input.default.cfg','launch.sh','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor'] or '/licenses/' in n for n in files)
assert b'\r' not in (app/'launch.sh').read_bytes()
guide=Path('package-v037/HUONG-DAN-0.37.txt')
assert guide.is_file()

assert 'v30-backup' in guide.read_text(encoding='utf8')
files[guide.name]=sha(guide)
for n in ['BrickRust-0.37-test.html','Snow-Stag.brmod']:
 src=Path('package-v037')/n
 files[n]=sha(src)
assert files['BrickRust-0.37-test.html']==sha('outputs/BrickRust-0.37-test.html')
assert files['Snow-Stag.brmod']==sha('package-v037/Snow-Stag.brmod')

dst=Path('outputs/BrickRust-TG4040-0.37.0-ALPHA.zip')
assert not dst.exists()
tmp=dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=8)as z:
 for n,d in files.items():
  i=zipfile.ZipInfo(n);i.create_system=3;i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=(stat.S_IFREG|(0o755 if '/bin/' in n or n.endswith('.sh')else 0o644))<<16
  z.writestr(i,(Path('package-v037')/n).read_bytes())
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()==None and len(z.namelist())==len(files)
 assert {n:hashlib.sha256(z.read(n)).hexdigest()for n in z.namelist()}==files
audit=dict(metadata,passed=True,legacy_capture_notices=notices,archive=str(dst.resolve()),validation_notes=['Gates on both axes, obstruction and timing, 12 eyes, resonance sequence, separate saves, inventory and return. Gallery uses the built-in art for six UI and animal scenes.','Virtual controller tests and 64 combinations. Actual controller, rendering and audio NOT TESTED.'],archive_sha256=sha(tmp),size=tmp.stat().st_size,files=files,groups=groups,frames=frames,host=platform.platform(),host_build='26300.10251',model='Trimui Brick Pro TG4040',firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',limitations=['Finite 512 x 512 x 48 maps. 8 to 1 horizontal scaling is centered at 256 with safe offsets. No credits or boss resummoning. The Sift biome and chime activation are original prototypes.','No measurements of device FPS or memory. Inactive maps pause. Personal art files excluded.'],sd_writes=False)
glog=Path('reports/v037-gates-arm64.log').read_text(errors='replace')
assert all(x in glog for x in ['V037_NAV_46_51_HOTBAR_CHEST_PASS','V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS','V037_GREENWAY_FOUR_STARTS_202_TOGGLES_NO_SYNC_GATED_REOPEN_PASS'])
assert 'V035_FOUR_GRIDS_INVENTORY_REOPEN_ISOLATION_PASS' in glog and glog.count('GATES_SAVE_REOPEN_RETURN ')==3
for tag,key in [('upgrade30','upgrade30')]:
 report=Path('private/bedrock-v037')/(tag+'-arm64')/'result.json'
 u=read(report)
 assert u['native_elf_sha256']==elf and u['passed'] and all(u['checks'].values()) and len(u['frames'])==2
 for keyframe,hashval in u['frames'].items():assert sha(report.with_name(keyframe+'.png'))==hashval
 log=report.with_name('serial.log')
 assert not any(n in log.read_text(errors='replace') for n in ['Out of memory:', 'GAME_FIXTURE_LOW_MEMORY_STOP','No space left on device','panicked at','BRICKRUST_ERROR'])
 audit[key]=dict(report=report.as_posix(),checks=u['checks'],frames=len(u['frames']),log_sha256=sha(log),report_sha256=sha(report))
assert 'V036_ARROW_CREST_MELEE_2_PHASES_DODGE_SAVE_DEFEAT_ONCE_PASS' in glog
assert 'V036_PAIR_8X_NEGATIVE_ROUNDTRIP_COLLISION_RELOAD_NO_OVERWRITE_PASS' in glog
assert glog.count('PAIR_8X ')>=6 and glog.count('EMBERWING_DOWN xp=120')==1
personal=Path('private/bedrock-v037/personal-arm64/result.json')
p=read(personal);log=personal.with_name('serial.log')
assert p['pass'] and all(p['checks'].values()) and p['native_elf_sha256']==elf and p['oom_kill_samples']==['0','0']
assert len(p['frames_sha256'])==6
for scene,digest in p['frames_sha256'].items():assert sha(personal.with_name(scene+'.png'))==digest
assert log.read_text(errors='replace').count("BRICKRUST_ART profile=local skins=2 expansion=true")==6
audit['private_preview']={'report':str(personal),'frames':6,'log_sha256':sha(log)}
audit["validation_notes"].append("Private art preview, v30 to v31 backup, shared Overworld, 202 door toggles, inventory navigation, spawn and naming tests. Physical NOT TESTED.")
audit['preview_sha256']=sha('outputs/BrickRust-0.37-test.html')
audit['game_process_high_water_kib']={}
for n,group in groups.items():
 log=Path(group['report']).with_suffix('.log')
 if log.stem=='result':log=log.with_name('serial.log')
 samples=re.findall(r'GAME_FIXTURE_EXIT=0 HWM_KIB=([0-9]+)',log.read_text(errors='replace'))
 if samples:audit['game_process_high_water_kib'][n]=max(map(int,samples))
crosslog=Path('reports/v037-crossroads-arm64.log').read_text(errors='replace')
assert 'V033_V26_BACKUP_CONTENT_PASS' in crosslog and 'V033_PACK_SLOT_BOOK_FALLBACK_PASS' in crosslog
assert 'V034_384_TO_512_PAGES_BACKUP_7077888_PASS' in crosslog and 'V034_11_STOPS_5_CACHES_BLOCKED_FAR511_PAGE_REOPEN_PASS' in crosslog
audit['journal_trials']=[list(map(int,pair)) for pair in re.findall(r'PAGE_COMMIT bytes=(\d+) full=(\d+)',crosslog)]
assert len(audit['journal_trials'])>=3
audit['prior_SD_install']='reports/v036-sd-verified.json'
tmp.rename(dst)
write('reports/v037-final-audit.json',audit)
write('reports/v037-source-snapshot.json',{p.as_posix():sha(p)for p in [*sorted(Path('src').glob('*.*')),Path('Cargo.toml'),Path('Cargo.lock')]})
checkpoint=dict(metadata,status='READY_FOR_DEVICE_TEST',report='reports/v037-final-audit.json',archive=audit['archive'],sha256=audit['archive_sha256'],checks=len(groups),captured_frames=len(frames),sd_writes=False)
write('CHECKPOINT-v037-READY.json',checkpoint)
write('CHECKPOINT.json',checkpoint)
write('planning/V037-BROAD-BUNDLE.json',dict(checkpoint,features=['Unified village, animated wool, four eggs, tag, inventory preview, deferred door writes','Xbox controls plus Classic fallback, two local skins only','Main menu, seven creation choices, skin preview, occupied-world protection','512 x 512, 11 stations, five new cache chests, waypoint and fast travel','four separate dimensions, Gate Camp, v30 backups, Emberwing and Nether 8:1, incremental autosave and complete exit commit'],physical_performance='NOT TESTED'))
Path('LATEST-BUILD.txt').write_text('BrickRust 0.37.0 ALPHA - TG4040 Stock OS - ready for hardware testing\n'+audit['archive']+'\nSHA256 '+audit['archive_sha256']+'\nSave 31. Back up data first. 11 ARM64 groups plus skin and upgrade tests. 22 frames total. Physical NOT TESTED.\n',encoding='utf-8')
Path('NEXT-TASK.txt').write_text('0.37 ready on E. Check SD report. Test door frame time, inventory layout and pet persistence. See reports/v037-final-audit.json. Keep all personal data.\n',encoding='utf8')
print(json.dumps(checkpoint))
