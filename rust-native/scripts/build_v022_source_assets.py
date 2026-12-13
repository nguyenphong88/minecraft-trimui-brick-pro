from pathlib import Path
import sys,json,hashlib,struct,re,io
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
base=R/'private/bedrock-v020/expansion/expansion.brtex';old=base.read_bytes();assert hashlib.sha256(old).hexdigest()=='bdc57edf9a27b4405d72547dcbf80b6f9af3510ac438af5bcc6c81d998734e0e'
payload=bytearray(old[16:]);out=R/'private/bedrock-v022/expansion';out.mkdir(parents=True,exist_ok=True);sources={};pins={};entries={};food_entries={};recipes={};loot={}
root=Path('D:/XboxGames/Minecraft for Windows/Content/data')
def version(p):return ()if p.name=='vanilla'else tuple(map(int,p.name[8:].split('.')))
textures=['charcoal','chicken_raw','chicken_cooked','mutton_raw','mutton_cooked','beef_cooked','rotten_flesh','feather']
foodnames=['chicken.json','cooked_chicken.json','muttonRaw.json','muttonCooked.json','cooked_beef.json','rotten_flesh.json']
recipe_names=['torch_charcoal.json','iron_ingot_from_nuggets.json','iron_nugget.json','white_dye_from_bone_meal.json','arrow.json','red_dye_from_poppy.json','red_dye_from_beetroot.json']
for folder in ['resource_packs','behavior_packs']:
 for pack in sorted([p for p in(root/folder).glob('vanilla*')if re.fullmatch(r'vanilla(?:_[0-9.]+)?',p.name)],key=version):
  for arc,collection,wanted in [('textures/items.brarchive',entries,set(textures)),('items.brarchive',food_entries,set(foodnames)),('recipes.brarchive',recipes,set(recipe_names)),('loot_tables/entities.brarchive',loot,{'sheep.json','chicken.json','zombie.json'})]:
   if folder=='resource_packs'and arc!='textures/items.brarchive' or folder=='behavior_packs'and arc=='textures/items.brarchive':continue
   a=pack/'__brarchive'/arc
   if not a.exists():continue
   used=False
   for n,b in read_archive(a).items():
    key=Path(n).stem if arc=='textures/items.brarchive'else Path(n).name
    if key in wanted:collection[key]=(b,str(a)+'::'+n);used=True
   if used:sources[str(a)]=hashlib.sha256(a.read_bytes()).hexdigest()
for i,name in enumerate(textures):
 b,origin=entries[name];im=Image.open(io.BytesIO(b)).convert('RGBA');assert im.size==(16,16),(name,im.size);slot=92+i
 for y in range(16):
  off=(y+slot//16*16)*256*4+(slot%16*16)*4;payload[off:off+64]=im.tobytes()[y*64:y*64+64]
 pins['texture/'+name]={'source':origin,'sha256':hashlib.sha256(b).hexdigest()}
food=[]
for id,name in zip([93,94,95,96,97,98],foodnames):
 b,origin=food_entries[name];j=json.loads(b);c=j['minecraft:item']['components'];f=c['minecraft:food'];nutrition=f['nutrition'];sat=round(2*nutrition*{'poor':.1,'low':.3,'normal':.6,'good':.8}[f['saturation_modifier']],3);effects=f.get('effects',[]);chance=round(effects[0]['chance']*100)if effects else 0;duration=float(effects[0]['duration'])if effects else 0.;food.append((id,nutrition,sat,chance,duration));pins['food/'+name]={'source':origin,'sha256':hashlib.sha256(b).hexdigest(),'identifier':j['minecraft:item']['description']['identifier'],'use_duration':c['minecraft:use_duration'],'nutrition':nutrition,'saturation_boost':sat,'hunger_chance_percent':chance,'hunger_seconds':duration}
for category,collection in [('recipe',recipes),('loot',loot)]:
 for n,(b,origin)in collection.items():pins[category+'/'+n]={'source':origin,'sha256':hashlib.sha256(b).hexdigest()}
assert len(recipes)==7 and len(loot)==3
# Verify all unmodified pixels, including profession skins, byte-exact against0.20.
for i in range(len(payload)//4):
 y=i//256;x=i%256;changed=y<128 and 92<=(y//16)*16+x//16<=99
 if not changed:assert payload[i*4:i*4+4]==old[16+i*4:20+i*4]
h=0xcbf29ce484222325
for v in payload:h=((h^v)*0x100000001b3)&0xffffffffffffffff
p=out/'expansion.brtex';p.write_bytes(b'BRKEXP01'+struct.pack('<Q',h)+payload);Image.frombytes('RGBA',(256,128),bytes(payload[:256*128*4])).save(out/'atlas-bottom.png')
code='pub const FOOD:[(u16,u8,f32,u8,f32);6]=['+','.join(f'({id},{n},{sat:.3f},{c},{d:.1f})'for id,n,sat,c,d in food)+'];\n';(R/'src/production_food_data.rs').write_text(code)
assert all(hashlib.sha256(Path(p).read_bytes()).hexdigest()==h for p,h in sources.items())
report={'pass':True,'private_only':True,'output':str(p),'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'bytes':p.stat().st_size,'blocks':14,'items':36,'professions':3,'crop_tiles':16,'sources_sha256':sources,'entry_pins':pins,'originals_unchanged':True,'inherited_asset_sha256':hashlib.sha256(old).hexdigest(),'unchanged_pixels_outside8slots':True,'source_stack':'Numericvanillalayers candidate,not runtimeobserved','external_reference':['https://minecraft.wiki/w/Fuel','https://minecraft.wiki/w/Hunger_(effect)'],'native_limits':['NativeRNGnotBedrocksequence','Noenchanting/onfire/equipmentloot','NofurnaceXP','Fuelcookdecaynative reset behavior remains partial']};(R/'reports/v022-expansion-textures.json').write_text(json.dumps(report,indent=2));(R/'reports/v022-production-reference.json').write_text(json.dumps({'food':food,'entry_pins':pins,'sources_sha256':sources,'originals_unchanged':True,'runtime_oracle':'NOT TESTED'},indent=2));print('V022_SOURCE_ASSETS_PASS',len(pins),'pins')
