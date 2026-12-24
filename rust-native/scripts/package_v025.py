from pathlib import Path
import json,hashlib,gzip,sys,os,shutil,zipfile,platform,re,stat
R=Path(__file__).resolve().parents[1]
os.chdir(R)
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8'))
def write(p,data):Path(p).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
app=Path('package-v025/Apps/BrickRust')
elf=sha('build/brickrust')
assert elf==read('reports/build.json')['elf_sha256']==sha(app/'bin/brickrust')
assert sha(app/'bin/brickrust-supervisor')==sha('build/brickrust-supervisor')
assert sha('private/BrickRust-TG4040-0.24.0-ALPHA-OWNER-ONLY.zip')=='148238d2dbee75e00bd141d6807c43b5f487e0778894358ae8a5a6676bdfcff2'
previous=read('reports/v024-final-audit.json')
assert previous['native_elf_sha256']==sha('package-v024/Apps/BrickRust/bin/brickrust')
groups={}
frames={}
for name in ['core','launcher','quarry','foliage','async-save','legacy-modules','field','session','save-mainloop','stress','environment','containers','mainloop']:
 folder=Path('private/bedrock-v025')/(name+'-arm64')
 report=folder/'result.json' if folder.is_dir() else Path('reports')/('v025-'+name+'-arm64.json')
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
assert len(groups)==13 and len(frames)==42,(len(groups),len(frames))
expected={'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'mnt/SDCARD/Apps/BrickRust/launch.sh':sha(app/'launch.sh'),'mnt/SDCARD/Apps/BrickRust/input.default.cfg':sha(app/'input.default.cfg'),'tmp/pack.brpack':sha('private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha('private/bedrock-v024/expansion/expansion.brtex')}
archives={}
for p in sorted(Path('build').glob('v025-*.cpio.gz')):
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
assert len(archives)==13
write('reports/v025-fixture-inputs.json',archives)
metadata=dict(version='0.25.0-ALPHA',native_elf_sha256=elf,save_version=20,world=[384,48,384],physical_TG4040='NOT TESTED',full_Bedrock_parity=False,art='Original built-in art. Local optional sidecars not included.')
write(app/'build-info.json',metadata)
files={f.relative_to('package-v025').as_posix():sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all('/data/' not in n and '/logs/' not in n and not n.endswith(('.cfg.bak','input.cfg','.brskin','.brpack','.brtex','.bin','.log')) for n in files)
assert all(n.split('BrickRust/')[1] in ['config.json','icon.png','input.default.cfg','launch.sh','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor'] or '/licenses/' in n for n in files)
assert b'\r' not in (app/'launch.sh').read_bytes()
guide=Path('package-v025/HUONG-DAN-0.25.txt')
assert guide.is_file()

import struct
def points(file,num):
 b=Path(file).read_bytes()
 seed=struct.unpack_from('<Q',b,12)[0]
 assert seed==4040+(num-1)*7919
 world=b[53:53+384*384*48]
 results=[]
 for block,label in [(13,'than'),(44,'sắt'),(63,'vàng'),(64,'kim cương')]:
  i=world.find(bytes([block]));options=[]
  while i>=0:
   x=i%384;z=(i//384)%384;y=i//(384*384)
   if 1<=y<=10:options.append(((x-48)**2+(z-60)**2,x,y,z))
   i=world.find(bytes([block]),i+1)
  _,x,y,z=min(options)
  results.append(f'{label} ({x}, {y}, {z})')
 return f'• World {num} mới, seed {seed}, theo X, Y, Z — '+', '.join(results)+'.'
coords='\n'.join([points('private/bedrock-v025/session-arm64/fresh-world.bin',1), points('private/bedrock-v025/mainloop-arm64/switch-world.bin',2)])
print(coords)
guide.write_text(guide.read_text(encoding='utf-8').replace('@COORDS@',coords),encoding='utf-8')

files[guide.name]=sha(guide)
dst=Path('outputs/BrickRust-TG4040-0.25.0-ALPHA.zip')
assert not dst.exists()
tmp=dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=8)as z:
 for n,d in files.items():
  i=zipfile.ZipInfo(n);i.create_system=3;i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=(stat.S_IFREG|(0o755 if '/bin/' in n or n.endswith('.sh')else 0o644))<<16
  z.writestr(i,(Path('package-v025')/n).read_bytes())
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()==None and len(z.namelist())==len(files)
 assert {n:hashlib.sha256(z.read(n)).hexdigest()for n in z.namelist()}==files
tmp.rename(dst)
audit=dict(metadata,passed=True,archive=str(dst.resolve()),archive_sha256=sha(dst),size=dst.stat().st_size,files=files,groups=groups,frames=frames,host=platform.platform(),host_build='26300.10251',model='Trimui Brick Pro TG4040',firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',limitations=['No hardware FPS, PowerVR or controller acceptance','Simulation clock applies to ecology, water, drops, hunger, actors and daylight. Camera and movement remain per-frame.','New mineral deposits in newly generated worlds only. Legacy wear caps retained.','Compatibility regressions also exercised existing local texture packs. No optional sidecars shipped.'],sd_writes=False)
write('reports/v025-final-audit.json',audit)
write('reports/v025-source-snapshot.json',{p.as_posix():sha(p)for p in [*sorted(Path('src').glob('*.*')),Path('Cargo.toml'),Path('Cargo.lock')]})
checkpoint=dict(metadata,status='READY_FOR_DEVICE_TEST',report='reports/v025-final-audit.json',archive=audit['archive'],sha256=audit['archive_sha256'],checks=len(groups),captured_frames=len(frames),sd_writes=False)
write('CHECKPOINT-v025-READY.json',checkpoint)
write('CHECKPOINT.json',checkpoint)
write('planning/V025-BROAD-BUNDLE.json',dict(checkpoint,features=['bounded fixed 20 Hz world ticks','gold and diamond veins in new terrain','raw gold smelting','shared tool tier checks, original wear retained','peel logs, make trails and till trails','grid repair and preview','restore staged drops and rollback on full item pool','native tool icons and third person avatar without optional packs'],physical_performance='NOT TESTED'))
Path('LATEST-BUILD.txt').write_text('BrickRust 0.25.0 ALPHA - TG4040 Stock OS - ready for hardware testing\n'+audit['archive']+'\nSHA256 '+audit['archive_sha256']+'\nSave 20. Back up data first. 13 ARM64 groups, 42 frames. Physical NOT TESTED.\n',encoding='utf-8')
Path('NEXT-TASK.txt').write_text('0.25 ready. Read CHECKPOINT-v025-READY.json. Await feedback and logs from actual TG4040. Review FPS and controls. Preserve all old releases and saves.\n',encoding='utf-8')
print(json.dumps(checkpoint))
