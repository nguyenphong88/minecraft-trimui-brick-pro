from pathlib import Path
import json,hashlib,gzip,sys,os,shutil,zipfile,platform,re,stat
R=Path(__file__).resolve().parents[1]
os.chdir(R)
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8'))
def write(p,data):Path(p).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
app=Path('package-v034/Apps/BrickRust')
elf=sha('build/brickrust')
assert elf==read('reports/build.json')['elf_sha256']==sha(app/'bin/brickrust')
assert sha(app/'bin/brickrust-supervisor')==sha('build/brickrust-supervisor')
assert sha('outputs/BrickRust-TG4040-0.33.0-ALPHA.zip')=='7c41ea0de6a1f990c878b65afece008462bbefd9305ab15d1c2d2c9827ba7472'
previous=read('reports/v033-final-audit.json')
assert previous['native_elf_sha256']==sha('package-v033/Apps/BrickRust/bin/brickrust')
groups={}
notices={}
frames={}
for name in ['core','launcher','quarry','foliage','async-save','legacy-modules','realms','village','save-mainloop','gear','wilds','workshop','shopui','roads','lobby','homestead','crossroads']:
 folder=Path('private/bedrock-v034')/(name+'-arm64')
 report=folder/'result.json' if folder.is_dir() else Path('reports')/('v034-'+name+'-arm64.json')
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
snap_path=Path('private/bedrock-v034/upgrade-sd-arm64/result.json')
snap=read(snap_path)
snap_log=snap_path.with_name('serial.log')
assert snap['native_elf_sha256']==elf and snap['passed'] and all(snap['checks'].values())
assert snap_log.read_text(errors='replace').count('LOBBY_PLAY slot=18 creative=false seed=6004040')==2
assert len(groups)==17 and len(frames)==32,(len(groups),len(frames))
expected={'seed/actual-v27.bin':sha('private/bedrock-v033/roads-arm64/reopen-world.bin'),'seed/actual-v26.bin':sha('private/bedrock-v032/roads-arm64/reopen-world.bin'),'tmp/mods/Trail.brmod':sha(app/'mods/Trail.brmod'),'tmp/stag/mods/active.brmod':sha('package-v034/Snow-Stag.brmod'),'seed/actual-v25.bin':sha('private/bedrock-v031/meadow-arm64/reopen-world.bin'),'seed/actual-v24.bin':sha('private/bedrock-v030/upgrade-arm64/reopen-world.bin'),'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'mnt/SDCARD/Apps/BrickRust/launch.sh':sha(app/'launch.sh'),'mnt/SDCARD/Apps/BrickRust/input.default.cfg':sha(app/'input.default.cfg'),'tmp/pack.brpack':sha('private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha('private/bedrock-v024/expansion/expansion.brtex')}
sd=read('reports/v033-sd-verified.json')
for name,digest in sd['preserved'].items():
 if name.endswith(('.brskin','.brtex','.brpack')):expected['tmp/travel/'+name[5:]]=digest
assert sum(k.startswith('tmp/travel/') for k in expected)==4
for k,digest in sd['preserved'].items():
 if k.endswith(('.brskin','.brtex','.brpack')):
  for part in ['start','skins']:expected['tmp/'+part+'/'+k[5:]]=digest
archives={}
for name in groups:
 p=Path('build/v034-'+name+('-integration.cpio.gz' if name=='containers' else '.cpio.gz' if groups[name]['frames'] else '-test.cpio.gz'))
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
 if p.name=='v034-lobby.cpio.gz':assert sum(k.startswith(('tmp/start/','tmp/skins/')) for k in verified)==8
 if p.name=='v034-roads.cpio.gz':assert sum(k.startswith('tmp/travel/') for k in verified)==4 and 'tmp/mods/Trail.brmod' in verified and 'tmp/stag/mods/active.brmod' in verified
 if 'launcher' in p.name:assert len(verified)==3
 archives[p.name]={'sha256':sha(p),'verified':verified}
assert len(archives)==17
write('reports/v034-fixture-inputs.json',archives)
from collections import Counter
travel_checks={}
for n in ['travel','reopen']:
 data=(Path('private/bedrock-v034/roads-arm64')/(n+'-world.bin')).read_bytes()
 assert int.from_bytes(data[8:12],'little')==28 and int.from_bytes(data[12:20],'little')==8004040
 base=53+512*512*48
 terrain=data[53:base]
 actor_offset=base+64
 population=Counter(data[actor_offset+1+i*40] for i in range(data[actor_offset]))
 assert population=={2:7,4:2,5:2,6:2,7:4,8:1,9:2,10:4,3:1},population
 def cell(x,y,z):return terrain[x+512*(z+512*y)]
 assert cell(203,14,205)==16 and all(cell(206+7*i,14,203)==111+i for i in range(4)) and cell(286,14,184)==16 and cell(284,14,184)==17 and cell(287,14,184)==105 and cell(190,14,205)==16 and cell(127,12,96)==23 and cell(173,14,82)==16
 assert all(cell(x+4,14,z+2)==16 for x,z in [(432,96),(432,208),(432,432),(288,432),(96,432)])
 blocks=Counter(terrain)
 assert all(blocks[i]>0 for i in range(105,115)) and max(blocks)<=114
 assert blocks[60]==blocks[61]==96
 from v034_save import parse
 state=parse(data)
 assert set(c['kind'] for c in state['crops'])==set(range(7))
 travel_checks[n]=dict(population=population,fields=96,blocks={i:blocks[i] for i in range(105,115)},terrain_sha256=hashlib.sha256(terrain).hexdigest(),bag_sha256=state['bag_sha256'])
assert travel_checks['travel']==travel_checks['reopen']
metadata=dict(version='0.34.0-ALPHA',native_elf_sha256=elf,save_version=28,controller='Six-axis Xbox profile and Classic fallback',skin_menu=['Alex','Steve'],title_menu=True,world_slots=3,creation_choices=['Generate','Flat Grass','Crossroads','Willow Vale','River Wilds','Sunmeadow'],fast_travel_stops=11,structure_plans=4,autosave_page_bytes=1024,world_mod_profiles=3,world=[512,48,512],dimensions=['Surface','Ember','Frost'],districts=['Willow Vale','Red Mesa','Pine Coast','River Wilds','Sunmeadow','Crossroads'],crossroads_population=25,connected_regions=11,brmod_version=1,fields=96,district_actor_capacity=32,village_population=8,river_population=3,river_hares=5,cave_beetles=6,professions=6,catalogue_items=206,mod_blocks=4,mod_items_including_blocks=8,mod_recipes=8,controller_search=True,crafting_batch_limit=16,chest_sort_and_deposit=[27,54],physical_TG4040='NOT TESTED',full_Bedrock_parity=False,art='Original built-in art. Local optional sidecars not included.')
write(app/'build-info.json',metadata)
files={f.relative_to('package-v034').as_posix():sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all('/data/' not in n and '/logs/' not in n and not n.endswith(('.cfg.bak','input.cfg','.brskin','.brpack','.brtex','.bin','.log')) for n in files)
assert all(n.split('BrickRust/')[1] in ['mods/Trail.brmod','config.json','icon.png','input.default.cfg','launch.sh','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor'] or '/licenses/' in n for n in files)
assert b'\r' not in (app/'launch.sh').read_bytes()
guide=Path('package-v034/HUONG-DAN-0.34.txt')
assert guide.is_file()

assert 'v27-backup' in guide.read_text(encoding='utf8')
files[guide.name]=sha(guide)
for n in ['BrickRust-0.34-test.html','Snow-Stag.brmod']:
 src=Path('package-v034')/n
 files[n]=sha(src)
assert files['BrickRust-0.34-test.html']==sha('outputs/BrickRust-0.34-test.html')
assert files['Snow-Stag.brmod']==sha('package-v034/Snow-Stag.brmod')

dst=Path('outputs/BrickRust-TG4040-0.34.0-ALPHA.zip')
assert not dst.exists()
tmp=dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=8)as z:
 for n,d in files.items():
  i=zipfile.ZipInfo(n);i.create_system=3;i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=(stat.S_IFREG|(0o755 if '/bin/' in n or n.endswith('.sh')else 0o644))<<16
  z.writestr(i,(Path('package-v034')/n).read_bytes())
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()==None and len(z.namelist())==len(files)
 assert {n:hashlib.sha256(z.read(n)).hexdigest()for n in z.namelist()}==files
audit=dict(metadata,passed=True,crossroads_checks=travel_checks,legacy_capture_notices=notices,archive=str(dst.resolve()),validation_notes=['0.34 menu, skin selection, six templates and overwrite guard. 0.33 to 0.34 upgrade verifies 7077888 voxels and page replay. 0.32 Crossroads and 0.31 farm upgraded with byte-identical v26/v25 backups. Four construction plans, rollback, three world profiles, 32 actors saved and reopened, page replay and corrupt journal rejection. 4293 probes on the extended roads. Crossroads home, Ember and Frost round trips, custom herd, containers and placed mod block survived reopen. Separate main loop travel and relaunch conserved bag and terrain.', 'Creative search, keyboard input, filters, copying, crafting capacity, chest transfer and consolidation were exercised with synthetic inputs.','Actual SD timing, physical input, hardware rendering, frame pacing and audio output NOT TESTED.'],archive_sha256=sha(tmp),size=tmp.stat().st_size,files=files,groups=groups,frames=frames,host=platform.platform(),host_build='26300.10251',model='Trimui Brick Pro TG4040',firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',limitations=['Before the controller/skin change, a 384 MiB VM hit the low-memory guard with multiple worlds stored in RAM. It passed with 640 MiB and 352 MiB tmpfs. The final ELF was tested on the latter profile with unchanged guard. The separate core suite on the final ELF hit the memory guard at 256 MiB with tmpfs and oom_kill 0. Core was repeated at 384 MiB, unchanged guard. Initial log work/v034-first-pass/256MiB-pad-v034-core-arm64.log. No physical RAM guarantee.','Timers run in the active world only. Population is capped at 32. Eggs require interaction. No hardware FPS, PowerVR or controller acceptance','Simulation clock applies to ecology, water, drops, hunger, actors and daylight. Camera and movement remain per-frame.','Crossroads joins eleven re-generated sites on a finite map, not user terrain. Original saves remain separate. Mesh streaming, resident voxel grid, one active pack per world with eight stable slots. Fixed river bridge, settlement and gallery layout. Cave lens reports the main entrance only. Snow does not accumulate. No damaging lightning. Inactive realms pause.','Compatibility regressions also exercised existing local texture packs. No optional sidecars shipped. No automatic restoration of missing personal content. Projectiles and current guard state reset on load.'],sd_writes=False)
audit['supplemental_sd_snapshot_test']={'source':'Private verified 0.32 snapshot on E, no card writes','report':str(snap_path),'checks':snap['checks'],'frames':len(snap['frames']),'log_sha256':sha(snap_log),'first_run':'Pre-filter candidate used initramfs for saves, hit ENOSPC on second write. Tested again on dedicated 198 MiB tmpfs. Final ELF uses same tmpfs test.'}
audit['validation_notes'].insert(0,'Physical Xbox controls NOT TESTED. SDL virtual axis tests, 64 input combinations, per-scene title and controller checks. Stock log reports Xbox 360, 6 axes, 16 buttons and 1 hat with axes 2 and 5 at rest. L3/R3 indices and trigger travel require hardware confirmation.')
audit['validation_notes'].append('The earlier candidate hit a fixture time limit. The final candidate ran after the redundant generation pass was removed and fixture timeouts were increased. These times do not measure device startup.')
audit['preview_sha256']=sha('outputs/BrickRust-0.34-test.html')
audit['game_process_high_water_kib']={}
for n,group in groups.items():
 log=Path(group['report']).with_suffix('.log')
 if log.stem=='result':log=log.with_name('serial.log')
 samples=re.findall(r'GAME_FIXTURE_EXIT=0 HWM_KIB=([0-9]+)',log.read_text(errors='replace'))
 if samples:audit['game_process_high_water_kib'][n]=max(map(int,samples))
crosslog=Path('reports/v034-crossroads-arm64.log').read_text(errors='replace')
assert 'V033_V26_BACKUP_CONTENT_PASS' in crosslog and 'V033_PACK_SLOT_BOOK_FALLBACK_PASS' in crosslog
assert 'V034_384_TO_512_PAGES_BACKUP_7077888_PASS' in crosslog and 'V034_11_STOPS_5_CACHES_BLOCKED_FAR511_PAGE_REOPEN_PASS' in crosslog
audit['journal_trials']=[list(map(int,pair)) for pair in re.findall(r'PAGE_COMMIT bytes=(\d+) full=(\d+)',crosslog)]
assert len(audit['journal_trials'])>=3
audit['prior_SD_install']='reports/v033-sd-verified.json'
tmp.rename(dst)
write('reports/v034-final-audit.json',audit)
write('reports/v034-source-snapshot.json',{p.as_posix():sha(p)for p in [*sorted(Path('src').glob('*.*')),Path('Cargo.toml'),Path('Cargo.lock')]})
checkpoint=dict(metadata,status='READY_FOR_DEVICE_TEST',report='reports/v034-final-audit.json',archive=audit['archive'],sha256=audit['archive_sha256'],checks=len(groups),captured_frames=len(frames),sd_writes=False)
write('CHECKPOINT-v034-READY.json',checkpoint)
write('CHECKPOINT.json',checkpoint)
write('planning/V034-BROAD-BUNDLE.json',dict(checkpoint,features=['Xbox controls plus Classic fallback, two local skins only','Main menu, six creation choices, skin preview, occupied-world protection','512 x 512, 11 stations, five new cache chests, waypoint and fast travel','v27 backups, incremental autosave and complete exit commit'],physical_performance='NOT TESTED'))
Path('LATEST-BUILD.txt').write_text('BrickRust 0.34.0 ALPHA - TG4040 Stock OS - ready for hardware testing\n'+audit['archive']+'\nSHA256 '+audit['archive_sha256']+'\nSave 28. Back up data first. 17 ARM64 groups, 32 frames plus separate private upgrade test with 2 frames. Physical NOT TESTED.\n',encoding='utf-8')
Path('NEXT-TASK.txt').write_text('0.34 ready on E. SD last verified at 0.33. Check reports/v034-final-audit.json. Test title loop, skin, presets, last region, road FPS, travel and save/reopen. Keep personal data. Next up: test scalable terrain paging, terrain seam migration, render/SD profiling and protected build zones.\n',encoding='utf8')
print(json.dumps(checkpoint))
