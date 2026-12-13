from pathlib import Path
import json,hashlib
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1];REF=R/'private/bedrock-fidelity-2026-12-05';OUT=REF/'review-final';OUT.mkdir(exist_ok=True)
elf=json.loads((R/'reports/build.json').read_text())['elf_sha256']
groups=[('held',REF/'arm64-held-light-v09',None),('reference',REF/'arm64-v09',None),('gameplay',REF/'arm64-play-v09',['first','reload']),('objects',R/'reports/objects-v08',None),('appearance',R/'reports/appearance-arm64',None),('ui',R/'reports/ui-arm64',None),('feedback',R/'reports/feedback-arm64',None)]
frames={};sheets=[]
for label,folder,names in groups:
 j=json.loads((folder/'result.json').read_text());assert j['native_elf_sha256']==elf and j.get('pass',j.get('loader_render_smoke_pass',False)),label
 names=names or j['frames']
 for offset in range(0,len(names),6):
  ns=names[offset:offset+6];im=Image.new('RGB',(1024,408*((len(ns)+1)//2)),(20,20,20));draw=ImageDraw.Draw(im)
  for i,n in enumerate(ns):
   p=folder/(n+'.png');frames[p.relative_to(R).as_posix()]=hashlib.sha256(p.read_bytes()).hexdigest();pic=Image.open(p).convert('RGB').resize((512,384),Image.Resampling.NEAREST);x=i%2*512;y=i//2*408;im.paste(pic,(x,y+22));draw.text((x+5,y+3),label+'/'+n,fill='white')
  target=OUT/(label+'-'+str(offset//6)+'.png');im.save(target);sheets.append(str(target))
j={'native_elf_sha256':elf,'all_frames_viewed':False,'frame_count':len(frames),'frame_sha256':frames,'contact_sheets':sheets,'physical':'NOT TESTED','graphics':'ARM64fixture/Mesa software; privateassets stayprivate'};(R/'reports/visual-review-v09.json').write_text(json.dumps(j,indent=2),encoding='utf-8');print(json.dumps({'frames':len(frames),'sheets':sheets},indent=2))
