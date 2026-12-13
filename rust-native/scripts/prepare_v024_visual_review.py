from pathlib import Path
import json,hashlib
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1];out=R/'private/bedrock-v024/visual-review';out.mkdir(exist_ok=True)
groups={'environment':['waterabove','waterbelow','waterup','watergap','leafbefore','leafdecay','grass','reachnear','reachfar'],'save-mainloop':['plain','craft'],'tools':['tool110-first','tool112-first','tool110-front'],'mainloop':['sleep','wake'],'production':['catalog','craftarrows']};files={};frames=[]
for group,names in groups.items():
 gate=R/f'private/bedrock-v024/{group}-arm64/result.json'
 if not gate.exists():continue
 g=json.loads(gate.read_text())
 if not g.get('pass')or g['native_elf_sha256']!=hashlib.sha256((R/'build/brickrust').read_bytes()).hexdigest():continue
 for n in names:
  p=R/f'private/bedrock-v024/{group}-arm64/{n}.png'
  if p.exists():frames.append((group+'/'+n,p));files[p.relative_to(R).as_posix()]=hashlib.sha256(p.read_bytes()).hexdigest()
width=4*256;height=((len(frames)+3)//4)*216;sheet=Image.new('RGB',(width,height),'#202020');d=ImageDraw.Draw(sheet)
for i,(name,p)in enumerate(frames):x=(i%4)*256;y=(i//4)*216;sheet.paste(Image.open(p).convert('RGB'),(x,y+24));d.text((x+4,y+4),name,fill='white')
sheet.save(out/'contact.png');(out/'inputs.json').write_text(json.dumps({'native_elf_sha256':hashlib.sha256((R/'build/brickrust').read_bytes()).hexdigest(),'files_sha256':files,'count':len(frames)},indent=2));print('VISUAL_CONTACT_FRAMES',len(frames))
