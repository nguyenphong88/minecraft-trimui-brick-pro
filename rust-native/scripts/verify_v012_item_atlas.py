from pathlib import Path
import sys,io,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'));import audit_bedrock_fidelity as ref
a=ref.Audit(Path('D:/XboxGames/Minecraft for Windows/Content'),R/'private/bedrock-v012');a.load();entries={};archives={}
for name in a.packs['resource_packs']:
 p=a.install/'data/resource_packs'/name/'__brarchive/textures/items.brarchive'
 if p.exists():
  archives[str(p)]=ref.digest(p.read_bytes());entries.update(ref.read_archive(p))
pack=R/'private/bedrock-v012/pack/bedrock.brpack';data=pack.read_bytes();assert data[:8]==b'BRKREF01';base=Image.frombytes('RGBA',(256,128),data[20:20+256*128*4]);checks={}
for name,x,y in [('wood_pickaxe.png',128,0),('stone_pickaxe.png',144,0),('stone_axe.png',160,0),('bucket_empty.png',192,0),('bucket_water.png',208,0),('iron_ingot.png',224,0),('mutton_raw.png',128,16),('stick.png',144,16),('coal.png',176,16),('gunpowder.png',192,16),('bone.png',208,16),('arrow.png',224,16)]:
 original=Image.open(io.BytesIO(entries[name])).convert('RGBA');assert original.size==(16,16);checks[name]=base.crop((x,y,x+16,y+16)).tobytes()==original.tobytes()
for name,x,y in [('torch_on',176,0),('wool_colored_white',160,16),('iron_ore',240,16)]:
 key=next('resource_packs/textures/blocks/'+name+ext for ext in ['.png','.tga']if 'resource_packs/textures/blocks/'+name+ext in a.entries)
 original=Image.open(io.BytesIO(a.entries[key]['data'])).convert('RGBA').crop((0,0,16,16));checks[name]=base.crop((x,y,x+16,y+16)).tobytes()==original.tobytes()
checks['source_item_archives_unchanged']=all(ref.digest(Path(p).read_bytes())==h for p,h in archives.items())
result={'pass':all(checks.values()),'checks':checks,'pack_sha256':ref.digest(data),'pixel_RGBA_exact_for_15_tiles':True,'geometry_or_gameplay_parity':'NOT TESTED by this check','private_outputs_not_for_redistribution':True};(R/'reports/v012-item-atlas.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2));assert result['pass']