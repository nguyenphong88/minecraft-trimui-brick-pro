"""Run from rust-native after verifying a release. No resident watcher."""
from pathlib import Path
from datetime import datetime
import os,sys,stat,hashlib,shutil,json,zipfile,re,ctypes,string,platform,uuid
R=Path(__file__).resolve().parents[1]
def require(ok,msg):
 if not ok: raise RuntimeError(msg)
def read(p):return json.loads(p.read_bytes())
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def ordinary(p):
 require(not p.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT, 'Refuse reparse point '+str(p))
def inventory(root):
 out={}
 def scan(d):
  ordinary(d)
  for p in d.iterdir():
   ordinary(p)
   if p.is_dir():scan(p)
   else:
    require(p.is_file(),'Unexpected path '+str(p))
    out[p.relative_to(root).as_posix()]=sha(p)
 scan(root)
 return out
def digest(b):return hashlib.sha256(b).hexdigest()
def atom(p,b):
 t=p.with_name('.brstage-'+uuid.uuid4().hex)
 with t.open('xb') as f:
  f.write(b);f.flush();os.fsync(f.fileno())
 require(sha(t)==digest(b),'Stage check failed')
 os.replace(t,p)
def main():
 require(os.name=='nt' and R.drive.upper()=='E:','Run from Windows E: project')
 cp=read(R/'CHECKPOINT.json')
 tag='v0'+str(int(cp['version'].split('.')[1]))
 require(re.fullmatch(r'v0[0-9]+',tag) and cp['status']=='READY_FOR_DEVICE_TEST','Not a ready release')
 a=read(R/'reports'/(tag+'-final-audit.json'))
 merge=read(R/'reports'/(tag+'-merge-check.json'))
 arc=Path(a['archive']).resolve()
 require(arc.parent==R/'outputs' and a['passed'] and merge['pass_overlay'] and sha(arc)==merge['zip']==cp['sha256']==a['archive_sha256'],'Release verification failed')
 require(cp['version']==a['version'] and all(g['oom_kill']==['0','0'] for g in a['groups'].values()),'Unexpected build status')
 prefix='Apps/BrickRust/'
 with zipfile.ZipFile(arc) as z:
  require(z.testzip() is None and len(z.namelist())==len(a['files']) and set(z.namelist())==set(a['files']),'Archive mismatch')
  payload={k[len(prefix):]:z.read(k) for k in a['files'] if k.startswith(prefix)}
 target={k:digest(b) for k,b in payload.items()}
 for n,h in target.items():
  require(re.fullmatch(r'(?:bin/brickrust(?:-supervisor)?|config\.json|build-info\.json|input\.default\.cfg|launch\.sh|icon\.png|LICENSE|THIRD-PARTY\.txt|mods/Trail\.brmod|licenses/[A-Za-z0-9_./-]+)',n) and '..' not in n and h==a['files'][prefix+n],'Unexpected release path '+n)
 require(target['bin/brickrust']==a['native_elf_sha256'],'ELF mismatch')
 cards=[]
 for letter in string.ascii_uppercase:
  drive=letter+':\\'
  if ctypes.windll.kernel32.GetDriveTypeW(drive)!=2:continue
  app=Path(drive)/'Apps'/'BrickRust'
  if not (app/'config.json').is_file():continue
  ordinary(app.parent);ordinary(app)
  require(app.resolve()==app,'Redirected app path')
  for n in ['config.json','bin','bin/brickrust']:ordinary(app/n)
  cfg=read(app/'config.json')
  if cfg.get('package')=='local.brickrust.voxel.alpha' and cfg.get('launch')=='launch.sh':cards.append((app,cfg))
 if not cards:print('SKIP no mounted BrickRust card');return
 require(len(cards)==1,'Multiple cards, no writes')
 app,cfg=cards[0]
 old=cfg['label']
 match=re.fullmatch(r'BrickRust 0\.(\d+)',old)
 require(match and int(match[1])<=int(tag[2:]),'Refuse downgrade')
 before=inventory(app)
 changes=sorted([n for n in target if before.get(n)!=target[n]],key=lambda n:(n=='config.json',n))
 if not changes:print('Already installed and verified',cp['version'],app);return
 prior=read(R/'reports'/('v0'+match[1]+'-sd-verified.json'))['verified']
 require(prior['bin/brickrust']==before['bin/brickrust'],'Unknown installed ELF')
 for n in changes:
  require(n in before and n in prior and before[n]==prior[n],'Unexpected change to '+n)
 require(set(changes)==set(merge['changed']),'Card differs from verified update')
 require(shutil.disk_usage(app).free>sum(len(payload[k]) for k in changes)+8*1024**2,'Not enough free space')
 now=datetime.now().astimezone()
 backup=R/'private'/('sd-v0'+match[1]+'-before-'+tag[1:]+'-'+now.strftime('%Y%m%d-%H%M%S'))
 shutil.copytree(app,backup,copy_function=shutil.copyfile)
 require(inventory(backup)==before==inventory(app),'Backup failed or card changed')
 print('Verified backup',backup,len(before),flush=True)
 changed=[]
 try:
  for n in changes:
   require(sha(app/n)==before[n],'Source changed')
   atom(app/n,payload[n]);changed.append(n)
  after=inventory(app)
  require(after==dict(before,**target),'Readback mismatch')
 except Exception:
  for n in reversed(changed):
   if (app/n).is_file() and sha(app/n)==target[n]:atom(app/n,(backup/n).read_bytes())
  raise
 saved={k:v for k,v in before.items() if k not in target}
 report=dict(version=cp['version'],host=platform.platform(),model='Trimui Brick Pro TG4040',firmware='Stock OS, exact firmware NOT TESTED',boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',card=str(app),at=now.isoformat(),archive_sha256=cp['sha256'],verified=target,preserved=saved,previous_files=str(backup),changed=changes,hardware_run='NOT TESTED')
 report_path=R/'reports'/(tag+'-sd-verified.json')
 if report_path.exists():require(read(report_path)['archive_sha256']==cp['sha256'],'Prior report differs')
 atom(report_path,(json.dumps(report,indent=2)+'\n').encode())
 print('PASS',cfg['label'],'->',read(app/'config.json')['label'],app,'verified',len(target),'preserved',len(saved),'changed',changes)
 print('Protected:',sorted(saved))
if __name__=='__main__':main()
