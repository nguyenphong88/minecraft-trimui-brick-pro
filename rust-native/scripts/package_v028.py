from pathlib import Path
import json,hashlib,gzip,sys,os,shutil,zipfile,platform,re,stat
R=Path(__file__).resolve().parents[1]
os.chdir(R)
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8'))
def write(p,data):Path(p).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
app=Path('package-v028/Apps/BrickRust')
elf=sha('build/brickrust')
assert elf==read('reports/build.json')['elf_sha256']==sha(app/'bin/brickrust')
assert sha(app/'bin/brickrust-supervisor')==sha('build/brickrust-supervisor')
assert sha('outputs/BrickRust-TG4040-0.27.0-ALPHA.zip')=='4f56da5374eb57f8d853594fca858503a04213dbc5e4eb2fab9d79a25c995f9d'
previous=read('reports/v027-final-audit.json')
assert previous['native_elf_sha256']==sha('package-v027/Apps/BrickRust/bin/brickrust')
groups={}
frames={}
for name in ['core','launcher','quarry','foliage','async-save','legacy-modules','realms','village','save-mainloop','gear','districts','artcheck']:
 folder=Path('private/bedrock-v028')/(name+'-arm64')
 report=folder/'result.json' if folder.is_dir() else Path('reports')/('v028-'+name+'-arm64.json')
 j=read(report)
 assert j['pass'] and j['native_elf_sha256']==elf and all(j.get('checks',{}).values()),name
 assert j['oom_kill_samples']==['0','0'],name
 log=folder/'serial.log' if folder.is_dir() else report.with_suffix('.log')
 serial=log.read_text(errors='replace')
 assert not any(n in serial for n in ["panicked at","BRICKRUST_ERROR","Out of memory:","ORPHAN_FAIL"]),name
 if name=='legacy-modules':assert len(set(re.findall(r'MODULE_([a-z0-9_]+)_EXIT=0',serial)))==27
 for scene,digest in j.get('frames_sha256',{}).items():
  assert sha(folder/(scene+'.png'))==digest
  frames[name+'/'+scene]=digest
 groups[name]=dict(report=report.as_posix(),sha256=sha(report),log_sha256=sha(log),frames=len(j.get('frames_sha256',{})),checks=j.get('checks',{}),oom_kill=j['oom_kill_samples'])
assert len(groups)==12 and len(frames)==19,(len(groups),len(frames))
expected={'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'mnt/SDCARD/Apps/BrickRust/launch.sh':sha(app/'launch.sh'),'mnt/SDCARD/Apps/BrickRust/input.default.cfg':sha(app/'input.default.cfg'),'tmp/pack.brpack':sha('private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha('private/bedrock-v024/expansion/expansion.brtex')}
archives={}
for name in groups:
 p=Path('build/v028-'+name+('-integration.cpio.gz' if name=='containers' else '.cpio.gz' if groups[name]['frames'] else '-test.cpio.gz'))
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
 if 'launcher' in p.name:assert len(verified)==3
 archives[p.name]={'sha256':sha(p),'verified':verified}
assert len(archives)==12
write('reports/v028-fixture-inputs.json',archives)
metadata=dict(version='0.28.0-ALPHA',native_elf_sha256=elf,save_version=23,world=[384,48,384],dimensions=['Surface','Ember','Frost'],districts=['Willow Vale','Red Mesa','Pine Coast'],district_actor_capacity=24,village_population=8,professions=5,catalogue_items=163,added_blocks=18,added_items_including_blocks=24,additional_recipes=21,physical_TG4040='NOT TESTED',full_Bedrock_parity=False,art='Original built-in art. Local optional sidecars not included.')
write(app/'build-info.json',metadata)
files={f.relative_to('package-v028').as_posix():sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all('/data/' not in n and '/logs/' not in n and not n.endswith(('.cfg.bak','input.cfg','.brskin','.brpack','.brtex','.bin','.log')) for n in files)
assert all(n.split('BrickRust/')[1] in ['config.json','icon.png','input.default.cfg','launch.sh','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor'] or '/licenses/' in n for n in files)
assert b'\r' not in (app/'launch.sh').read_bytes()
guide=Path('package-v028/HUONG-DAN-0.28.txt')
assert guide.is_file()

assert 'v22-backup' in guide.read_text(encoding='utf8')
files[guide.name]=sha(guide)
dst=Path('outputs/BrickRust-TG4040-0.28.0-ALPHA.zip')
assert not dst.exists()
tmp=dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=8)as z:
 for n,d in files.items():
  i=zipfile.ZipInfo(n);i.create_system=3;i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=(stat.S_IFREG|(0o755 if '/bin/' in n or n.endswith('.sh')else 0o644))<<16
  z.writestr(i,(Path('package-v028')/n).read_bytes())
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()==None and len(z.namelist())==len(files)
 assert {n:hashlib.sha256(z.read(n)).hexdigest()for n in z.namelist()}==files
tmp.rename(dst)
audit=dict(metadata,passed=True,archive=str(dst.resolve()),validation_notes=['Initial visual fixture selected the districts scene factory instead of water and actors. Repeated with explicit scene checks in artcheck.','Updated source water scheduling to skip stable nodes. Pine Coast initial save reduced to 7082568 bytes on the controlled seed.','Distinct registered recipes on final ELF. Source 0.27 world used for save migration was a synthetic fixture only.','Gameplay and captures tested on ARM64. Real 0.28 device not tested.'],archive_sha256=sha(dst),size=dst.stat().st_size,files=files,groups=groups,frames=frames,host=platform.platform(),host_build='26300.10251',model='Trimui Brick Pro TG4040',firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',limitations=['No hardware FPS, PowerVR or controller acceptance','Simulation clock applies to ecology, water, drops, hunger, actors and daylight. Camera and movement remain per-frame.','Districts load separately via Worlds or the travel map. Existing waystones target Surface, Ember or Frost. No seamless border. Additional population uses existing species. Snow does not accumulate. No damaging lightning. Inactive realms pause.','Compatibility regressions also exercised existing local texture packs. No optional sidecars shipped. No automatic restoration of missing personal content. Projectiles and current guard state reset on load.'],sd_writes=False)
write('reports/v028-final-audit.json',audit)
write('reports/v028-source-snapshot.json',{p.as_posix():sha(p)for p in [*sorted(Path('src').glob('*.*')),Path('Cargo.toml'),Path('Cargo.lock')]})
checkpoint=dict(metadata,status='READY_FOR_DEVICE_TEST',report='reports/v028-final-audit.json',archive=audit['archive'],sha256=audit['archive_sha256'],checks=len(groups),captured_frames=len(frames),sd_writes=False)
write('CHECKPOINT-v028-READY.json',checkpoint)
write('CHECKPOINT.json',checkpoint)
write('planning/V028-BROAD-BUNDLE.json',dict(checkpoint,features=['three persistent 384 x 384 districts per world','eight homes, supply chests, forty crop plants','five professions, baker and mason added','up to 24 actors in each district','24 catalogue entries including 18 blocks. 21 recipes and a travel map.'],physical_performance='NOT TESTED'))
Path('LATEST-BUILD.txt').write_text('BrickRust 0.28.0 ALPHA - TG4040 Stock OS - ready for hardware testing\n'+audit['archive']+'\nSHA256 '+audit['archive_sha256']+'\nSave 23. Back up data first. 12 ARM64 groups, 19 frames. Physical NOT TESTED.\n',encoding='utf-8')
Path('NEXT-TASK.txt').write_text('0.28 ready. Read CHECKPOINT-v028-READY.json. Await feedback and logs from actual TG4040. Review FPS and controls. Preserve all old releases and saves.\n',encoding='utf-8')
print(json.dumps(checkpoint))
