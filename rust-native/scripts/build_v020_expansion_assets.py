"""Private source texture importer for 0.18 expansion. Original installation is read-only."""
from pathlib import Path
import sys,json,hashlib,io,struct,re
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
root=Path('D:/XboxGames/Minecraft for Windows/Content/data/resource_packs');O=R/'private/bedrock-v020/expansion';O.mkdir(parents=True,exist_ok=True)
def version(p):return ()if p.name=='vanilla'else tuple(map(int,p.name.removeprefix('vanilla_').split('.')))
blocks=[['smithing_table_side','smithing_table_top','smithing_table_bottom'],['fletcher_table_side1','fletcher_table_top','planks_oak'],['loom_front','loom_top','loom_bottom'],['bookshelf','planks_oak','planks_oak'],*[[n]*3 for n in ['glass','stonebrick','iron_block','gold_block','coal_block','obsidian','hardened_clay','wool_colored_red','wool_colored_blue']]]
items=['paper','book_normal','wheat','bread','string','leather','flint','clay_ball','brick','beef_raw','porkchop_cooked','carrot','potato','beetroot','seeds_pumpkin','melon','dye_powder_red','dye_powder_blue_new','dye_powder_white_new','dye_powder_black_new','potion_bottle_empty','gold_ingot','diamond','iron_nugget']
blocks.append(['dirt','farmland_dry','dirt']);items+=['seeds_wheat','potato_baked','wood_hoe','dye_powder_white']
crops=['wheat_stage_'+str(i)for i in range(8)]+['carrots_stage_'+str(i)for i in range(4)]+['potatoes_stage_'+str(i)for i in range(4)]
prof=['toolsmith','fletcher','shepherd'];wanted={'blocks':set(sum(blocks,[])+crops+['farmland_wet','tallgrass','flower_rose','sapling_oak']),'items':set(items),'professions':set(prof)};entries={};sources={}
for pack in sorted((p for p in root.glob('vanilla*')if re.fullmatch(r'vanilla(?:_[0-9.]+)?',p.name)),key=version):
 for category,rel in [('blocks','textures/blocks.brarchive'),('items','textures/items.brarchive'),('professions','textures/entity/villager2/professions.brarchive')]:
  p=pack/'__brarchive'/rel
  if not p.exists():continue
  raw=p.read_bytes();archive=read_archive(p);used=False
  for n,b in archive.items():
   if Path(n).stem in wanted[category]and Path(n).suffix in ['.png','.tga']:
    entries[(category,Path(n).stem)]=(b,str(p)+'::'+n);used=True
  if used:sources[str(p)]=hashlib.sha256(raw).hexdigest()
base=Image.new('RGBA',(256,128));pins={}
def image(cat,name):
 b,origin=entries[cat,name];im=Image.open(io.BytesIO(b)).convert('RGBA');pins[cat+'/'+name]={'source':origin,'sha256':hashlib.sha256(b).hexdigest(),'size':im.size};return im
for bi,names in enumerate(blocks):
 for face,name in enumerate(names):
  im=image('blocks',name).crop((0,0,16,16));slot=bi*3+face;base.paste(im,((slot%16)*16,(slot//16)*16))
for i,name in enumerate(items):
 im=image('items',name).crop((0,0,16,16));slot=64+i;base.paste(im,((slot%16)*16,(slot//16)*16))
for i,name in enumerate(crops):
 im=image('blocks',name);assert im.size==(16,16),(name,im.size);slot=104+i;base.paste(im,((slot%16)*16,(slot//16)*16))
for slot,name in [(43,'tallgrass'),(44,'flower_rose'),(45,'sapling_oak')]:
 im=image('blocks',name).crop((0,0,16,16))
 if name=='tallgrass':
  im.putdata([(int(r*.48),int(g*.72),int(b*.28),a)for r,g,b,a in im.getdata()])
 base.paste(im,((slot%16)*16,(slot//16)*16))
im=image('blocks','farmland_wet');base.paste(im,(42%16*16,42//16*16))
heights=[]
for name in crops:
 im=image('blocks',name);box=im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox();heights.append((16-box[1])/16 if box else 0.125)
expanded=[heights[:8],[heights[8+(3 if i==7 else min(2,i//2))]for i in range(8)],[heights[12+(3 if i==7 else min(2,i//2))]for i in range(8)]]
(R/'src/farm_texture_data.rs').write_text('pub const HEIGHTS:[[f32;8];3]='+repr(expanded).replace('], [','],[')+';\n',encoding='utf-8')
pack=(R/'private/bedrock-v012/pack/bedrock.brpack').read_bytes();a=20+256*128*4;atlas=Image.frombytes('RGBA',(512,512),pack[a:a+512*512*4]);villager=atlas.crop((256,0,320,64));skins=[]
for name in prof:
 im=image('professions',name);assert im.size==(64,64);skins.append(Image.alpha_composite(villager,im).tobytes())
payload=base.tobytes()+b''.join(skins);h=0xcbf29ce484222325
for v in payload:h=((h^v)*0x100000001b3)&0xffffffffffffffff
out=O/'expansion.brtex';out.write_bytes(b'BRKEXP01'+struct.pack('<Q',h)+payload);base.save(O/'atlas-bottom.png');assert all(hashlib.sha256(Path(p).read_bytes()).hexdigest()==h for p,h in sources.items())
report={'pass':True,'private_only':True,'output':str(out),'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'bytes':out.stat().st_size,'blocks':14,'items':28,'crop_tiles':16,'professions':3,'sources_sha256':sources,'entry_pins':pins,'originals_unchanged':True,'active_pack_order':'Candidate numeric layers; not observed runtime stack','scope':'3face block mapping and static profession layer subset, not complete original render controllers','user_world_accounts':'NOT READ'};(R/'reports/v020-expansion-textures.json').write_text(json.dumps(report,indent=2),encoding='utf-8');print('EXPANSION_TEXTURES_PASS',len(pins),'entries',out.stat().st_size,'bytes')
