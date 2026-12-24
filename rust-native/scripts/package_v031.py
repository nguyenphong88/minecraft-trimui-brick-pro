from pathlib import Path
import json,hashlib,gzip,sys,os,shutil,zipfile,platform,re,stat
R=Path(__file__).resolve().parents[1]
os.chdir(R)
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8'))
def write(p,data):Path(p).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
app=Path('package-v031/Apps/BrickRust')
elf=sha('build/brickrust')
assert elf==read('reports/build.json')['elf_sha256']==sha(app/'bin/brickrust')
assert sha(app/'bin/brickrust-supervisor')==sha('build/brickrust-supervisor')
assert sha('outputs/BrickRust-TG4040-0.30.0-ALPHA.zip')=='68a76692cd02ce94de6f9a17042fa531fb3519e2a6a055934c5c98952f3ceacd'
previous=read('reports/v030-final-audit.json')
assert previous['native_elf_sha256']==sha('package-v030/Apps/BrickRust/bin/brickrust')
groups={}
notices={}
frames={}
for name in ['core','launcher','quarry','foliage','async-save','legacy-modules','realms','village','save-mainloop','gear','wilds','workshop','shopui','meadow','homestead']:
 folder=Path('private/bedrock-v031')/(name+'-arm64')
 report=folder/'result.json' if folder.is_dir() else Path('reports')/('v031-'+name+'-arm64.json')
 j=read(report)
 assert j['pass'] and j['native_elf_sha256']==elf and all(j.get('checks',{}).values()),name
 assert j['oom_kill_samples']==['0','0'],name
 log=folder/'serial.log' if folder.is_dir() else report.with_suffix('.log')
 serial=log.read_text(errors='replace')
 assert not re.search(r'^(?:RUN_|MODULE_)[a-zA-Z0-9_]+_EXIT=[1-9]',serial,re.M),name
 assert not any(n in serial for n in ["panicked at","BRICKRUST_ERROR","Out of memory:","ORPHAN_FAIL"]),name
 notices[name]=[l.strip() for l in serial.splitlines() if l.startswith("gzip: ")]
 assert not notices[name],name
 if name=='shopui':
  assert all('WORKSHOP_CAPTURE '+n in serial for n in ['keyboard','ready','batch','search','sort','deposit','copy'])
 if name=='meadow':
  assert 'RUN_travel_EXIT=0' in serial and 'RUN_reopen_EXIT=0' in serial
  assert serial.count('LOAD_EXISTING_WORLD /tmp/travel/world-1-district-5.bin')==1
 if name=='legacy-modules':assert len(set(re.findall(r'MODULE_([a-z0-9_]+)_EXIT=0',serial)))==27
 for scene,digest in j.get('frames_sha256',{}).items():
  assert sha(folder/(scene+'.png'))==digest
  frames[name+'/'+scene]=digest
 groups[name]=dict(report=report.as_posix(),sha256=sha(report),log_sha256=sha(log),frames=len(j.get('frames_sha256',{})),checks=j.get('checks',{}),oom_kill=j['oom_kill_samples'])
assert len(groups)==15 and len(frames)==17,(len(groups),len(frames))
expected={'seed/actual-v24.bin':sha('private/bedrock-v030/upgrade-arm64/reopen-world.bin'),'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'mnt/SDCARD/Apps/BrickRust/launch.sh':sha(app/'launch.sh'),'mnt/SDCARD/Apps/BrickRust/input.default.cfg':sha(app/'input.default.cfg'),'tmp/pack.brpack':sha('private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha('private/bedrock-v024/expansion/expansion.brtex')}
sd=read('reports/v030-sd-verified.json')
for name,digest in sd['preserved'].items():
 if name.endswith(('.brskin','.brtex','.brpack')):expected['tmp/travel/'+name[5:]]=digest
assert sum(k.startswith('tmp/travel/') for k in expected)==4
archives={}
for name in groups:
 p=Path('build/v031-'+name+('-integration.cpio.gz' if name=='containers' else '.cpio.gz' if groups[name]['frames'] else '-test.cpio.gz'))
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
 if 'meadow' in p.name:assert sum(k.startswith('tmp/travel/') for k in verified)==4
 if 'launcher' in p.name:assert len(verified)==3
 archives[p.name]={'sha256':sha(p),'verified':verified}
assert len(archives)==15
write('reports/v031-fixture-inputs.json',archives)
from collections import Counter
travel_checks={}
for n in ['travel','reopen']:
 data=(Path('private/bedrock-v031/meadow-arm64')/(n+'-world.bin')).read_bytes()
 assert int.from_bytes(data[8:12],'little')==25 and int.from_bytes(data[12:20],'little')==7004040
 base=53+384*384*48
 terrain=data[53:base]
 actor_offset=base+64
 population=Counter(data[actor_offset+1+i*40] for i in range(data[actor_offset]))
 assert population=={2:2,4:2,5:2,6:2,7:2,9:2}
 def cell(x,y,z):return terrain[x+384*(z+384*y)]
 assert cell(94,14,104)==16 and cell(92,14,104)==17 and cell(95,14,104)==105
 blocks=Counter(terrain)
 assert all(blocks[i]>0 for i in range(105,111)) and max(blocks)<=110
 assert blocks[60]==blocks[61]==96
 from v031_save import parse
 state=parse(data)
 assert set(c['kind'] for c in state['crops'])==set(range(7))
 travel_checks[n]=dict(population=population,fields=96,blocks={i:blocks[i] for i in range(105,111)},terrain_sha256=hashlib.sha256(terrain).hexdigest(),bag_sha256=state['bag_sha256'])
assert travel_checks['travel']==travel_checks['reopen']
metadata=dict(version='0.31.0-ALPHA',native_elf_sha256=elf,save_version=25,world=[384,48,384],dimensions=['Surface','Ember','Frost'],districts=['Willow Vale','Red Mesa','Pine Coast','River Wilds','Sunmeadow'],meadow_population=12,fields=96,district_actor_capacity=24,village_population=8,river_population=3,river_hares=5,cave_beetles=6,professions=6,catalogue_items=198,added_blocks=6,added_items_including_blocks=21,additional_recipes=17,controller_search=True,crafting_batch_limit=16,chest_sort_and_deposit=[27,54],physical_TG4040='NOT TESTED',full_Bedrock_parity=False,art='Original built-in art. Local optional sidecars not included.')
write(app/'build-info.json',metadata)
files={f.relative_to('package-v031').as_posix():sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all('/data/' not in n and '/logs/' not in n and not n.endswith(('.cfg.bak','input.cfg','.brskin','.brpack','.brtex','.bin','.log')) for n in files)
assert all(n.split('BrickRust/')[1] in ['config.json','icon.png','input.default.cfg','launch.sh','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor'] or '/licenses/' in n for n in files)
assert b'\r' not in (app/'launch.sh').read_bytes()
guide=Path('package-v031/HUONG-DAN-0.31.txt')
assert guide.is_file()

assert 'v24-backup' in guide.read_text(encoding='utf8')
files[guide.name]=sha(guide)
dst=Path('outputs/BrickRust-TG4040-0.31.0-ALPHA.zip')
assert not dst.exists()
tmp=dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=8)as z:
 for n,d in files.items():
  i=zipfile.ZipInfo(n);i.create_system=3;i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=(stat.S_IFREG|(0o755 if '/bin/' in n or n.endswith('.sh')else 0o644))<<16
  z.writestr(i,(Path('package-v031')/n).read_bytes())
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()==None and len(z.namelist())==len(files)
 assert {n:hashlib.sha256(z.read(n)).hexdigest()for n in z.namelist()}==files
tmp.rename(dst)
audit=dict(metadata,passed=True,meadow_checks=travel_checks,legacy_capture_notices=notices,archive=str(dst.resolve()),validation_notes=['A generated 0.30 save was upgraded with byte-identical v24 backup. Travel from River Wilds, breed, pick, return and reopen passed. Separate main loop travel to Sunmeadow and relaunch maintained bag and terrain.', 'Creative search, keyboard input, filters, copying, crafting capacity, chest transfer and consolidation were exercised with synthetic inputs.','Actual SD timing, physical input, hardware rendering, frame pacing and audio output NOT TESTED.'],archive_sha256=sha(dst),size=dst.stat().st_size,files=files,groups=groups,frames=frames,host=platform.platform(),host_build='26300.10251',model='Trimui Brick Pro TG4040',firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',limitations=['Timers run in the active region only. Population is capped at 24. Eggs require interaction. No hardware FPS, PowerVR or controller acceptance','Simulation clock applies to ecology, water, drops, hunger, actors and daylight. Camera and movement remain per-frame.','Districts load separately via Worlds or the travel map. No seamless border. Fixed river bridge, settlement and gallery layout. Cave lens reports the main entrance only. Snow does not accumulate. No damaging lightning. Inactive realms pause.','Compatibility regressions also exercised existing local texture packs. No optional sidecars shipped. No automatic restoration of missing personal content. Projectiles and current guard state reset on load.'],sd_writes=False)
audit['preview_sha256']=sha('outputs/BrickRust-0.31-test.html')
audit['game_process_high_water_kib']={}
for n,group in groups.items():
 log=Path(group['report']).with_suffix('.log')
 if log.stem=='result':log=log.with_name('serial.log')
 samples=re.findall(r'GAME_FIXTURE_EXIT=0 HWM_KIB=([0-9]+)',log.read_text(errors='replace'))
 if samples:audit['game_process_high_water_kib'][n]=max(map(int,samples))
audit['prior_SD_install']='reports/v030-sd-verified.json'
write('reports/v031-final-audit.json',audit)
write('reports/v031-source-snapshot.json',{p.as_posix():sha(p)for p in [*sorted(Path('src').glob('*.*')),Path('Cargo.toml'),Path('Cargo.lock')]})
checkpoint=dict(metadata,status='READY_FOR_DEVICE_TEST',report='reports/v031-final-audit.json',archive=audit['archive'],sha256=audit['archive_sha256'],checks=len(groups),captured_frames=len(frames),sd_writes=False)
write('CHECKPOINT-v031-READY.json',checkpoint)
write('CHECKPOINT.json',checkpoint)
write('planning/V031-BROAD-BUNDLE.json',dict(checkpoint,features=['Sunmeadow, two traders, 96 crops, starter supplies, five animal pairs','Breeding, growth, following, shears, milk and eggs','Four new crops, regrowing fruit, compost, cooking, hunger treatment','21 item IDs including six blocks, 17 recipes and two furnace conversions'],physical_performance='NOT TESTED'))
Path('LATEST-BUILD.txt').write_text('BrickRust 0.31.0 ALPHA - TG4040 Stock OS - ready for hardware testing\n'+audit['archive']+'\nSHA256 '+audit['archive_sha256']+'\nSave 25. Back up data first. 15 ARM64 groups, 17 frames. Physical NOT TESTED.\n',encoding='utf-8')
Path('NEXT-TASK.txt').write_text('0.31 ready on E. SD card last verified with 0.30. Read CHECKPOINT-v031-READY.json. Obtain 0.31 device feedback: FPS in Sunmeadow, targeting, herd AI, travel, save/reload and audio. Keep saves and art. Next roadmap: farm trading, gated pens, orchard growth and livestock population control.\n',encoding='utf8')
print(json.dumps(checkpoint))
