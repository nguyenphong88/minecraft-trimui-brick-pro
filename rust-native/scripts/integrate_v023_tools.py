from pathlib import Path
import json,re,sys,hashlib,struct,io
from PIL import Image
R=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
# 21 additions, leaving four legacy IDs and their historical wear limits intact.
assert not (R/'src/tools.rs').exists(), 'One-shot integration already applied; use preserved baseline for reconstruction'
spec=[('wooden','axe'),('wooden','sword'),('wooden','shovel'),('stone','sword'),('stone','shovel'),('stone','hoe')]+[(m,k)for m in ['iron','golden','diamond']for k in ['pickaxe','axe','sword','shovel','hoe']]
meta={'wooden':(60,2.,0,'P',8),'stone':(132,4.,1,'C',12),'iron':(251,6.,2,'I',37),'golden':(33,12.,0,'G',85),'diamond':(1562,8.,3,'g',86)}
root=Path('D:/XboxGames/Minecraft for Windows/Content/data');textures={};recipes={};pins={};sources={}
for folder,arc,col in [('resource_packs','textures/items.brarchive',textures),('behavior_packs','recipes.brarchive',recipes)]:
 for p in sorted([p for p in(root/folder).glob('vanilla*')if re.fullmatch(r'vanilla(?:_[0-9.]+)?',p.name)],key=lambda p:()if p.name=='vanilla'else tuple(map(int,p.name[8:].split('.')))):
  a=p/'__brarchive'/arc
  if not a.exists():continue
  used=False
  for n,b in read_archive(a).items():
   key=Path(n).stem
   # Vanilla image names use wood/gold while item identifiers use wooden/golden.
   for m,k in spec:
    texture=m.replace('wooden','wood').replace('golden','gold')+'_'+k
    expected=texture if folder=='resource_packs'else m+'_'+k
    if key==expected:col[m+'_'+k]=(b,str(a)+'::'+n);used=True
  if used:sources[str(a)]=hashlib.sha256(a.read_bytes()).hexdigest()
assert len(textures)==21,(len(textures),textures.keys());assert len(recipes)==21
base=R/'private/bedrock-v022/expansion/expansion.brtex';old=base.read_bytes();assert hashlib.sha256(old).hexdigest()=='d2d473b1ad9397109c7dc3f10f91285252950c5638eca84586693bed0f0a0e47';payload=bytearray(old[16:]);code=[];defs=[];native_recipes=[];patterns=[];mapping=[]
for i,(m,k)in enumerate(spec):
 id=104+i;slot=46+i if i<18 else 120+i-18;key=m+'_'+k;wear,speed,tier,symbol,mat=meta[m];kind={'pickaxe':'Pick','axe':'Axe','sword':'Sword','shovel':'Shovel','hoe':'Hoe'}[k];dmg=1 if k=='hoe'else ({'sword':5,'axe':4,'pickaxe':2,'shovel':3}[k]+tier if m!='golden'else {'sword':5,'axe':4,'pickaxe':2,'shovel':3}[k]);label=key.replace('_',' ').upper()
 code.append(f'Tool{{id:{id},name:"{label}",kind:Kind::{kind},speed:{speed:.1f},tier:{tier},damage:{dmg},slot:{slot}}}')
 defs.append(f'ItemDef{{id:ItemId({id}),key:"brickrust:{key}",stack_limit:1,max_wear:{wear}}}')
 nmat=3 if k in ['axe','pickaxe']else 1 if k=='shovel'else 2;nstick=1 if k=='sword'else 2
 native_recipes.append(f'Recipe{{name:"{label}",cost:&[({mat},{nmat}),(15,{nstick})],output:Output::Item({id},1),bench:true}}')
 b,origin=recipes[key];j=json.loads(b)['minecraft:recipe_shaped'];pat=[]
 for line in j['pattern']:
  pat.append(''.join('S'if j['key'].get(c,{}).get('item')=='minecraft:stick'else symbol if c!=' 'else' ' for c in line))
 patterns.append(f'({46+i},&['+','.join(json.dumps(v)for v in pat)+'])')
 pins['recipe/'+key]=dict(source=origin,sha256=hashlib.sha256(b).hexdigest(),pattern=j['pattern'],key=j['key'],result=j['result'])
 b,origin=textures[key];im=Image.open(io.BytesIO(b)).convert('RGBA');assert im.size==(16,16);raw=im.tobytes()
 for y in range(16):
  off=(y+slot//16*16)*256*4+slot%16*16*4;payload[off:off+64]=raw[y*64:y*64+64]
 pins['texture/'+key]=dict(source=origin,sha256=hashlib.sha256(b).hexdigest(),slot=slot)
 mapping.append(dict(native_id=id,reference='minecraft:'+key,wear=wear,slot=slot,kind=k))
changed={v['slot']for v in mapping}
for pix in range(len(payload)//4):
 y,x=divmod(pix,256)
 if y>=128 or y//16*16+x//16 not in changed:assert payload[pix*4:pix*4+4]==old[16+pix*4:20+pix*4]
h=0xcbf29ce484222325
for v in payload:h=((h^v)*0x100000001b3)&0xffffffffffffffff
out=R/'private/bedrock-v023/expansion';out.mkdir(parents=True,exist_ok=True);f=out/'expansion.brtex';f.write_bytes(b'BRKEXP01'+struct.pack('<Q',h)+payload);Image.frombytes('RGBA',(256,128),bytes(payload[:256*128*4])).save(out/'atlas-bottom.png')
module='''//! Expanded tools. Old IDs retain their save-compatible prototype wear caps.
use crate::{bag::Stack,world::World};
#[derive(Clone,Copy,PartialEq,Debug)] pub enum Kind{Pick,Axe,Sword,Shovel,Hoe}
#[derive(Clone,Copy,Debug)] pub struct Tool{pub id:u16,pub name:&'static str,pub kind:Kind,pub speed:f32,pub tier:u8,pub damage:u8,pub slot:usize}
pub const TOOLS:&[Tool]=&[TOOLS_DATA];
pub fn get(id:u16)->Option<&'static Tool>{TOOLS.iter().find(|t|t.id==id)}
pub fn is_hoe(id:u16)->bool{id==90||get(id).is_some_and(|t|t.kind==Kind::Hoe)}
pub fn name(id:u16)->Option<&'static str>{get(id).map(|t|t.name)}
pub fn sprite(id:u8)->Option<[f32;2]>{get(id as u16).map(|t|[((t.slot%16)*16)as f32,(128+(t.slot/16)*16)as f32])}
pub fn active(w:&World)->Option<&'static Tool>{if w.bag.enabled&&w.bag.active().count>0 {get(w.bag.active().id)}else{None}}
pub fn wear(w:&mut World,n:u16){if w.creative||active(w).is_none(){return}let s=&mut w.bag.slots[w.bag.hotbar as usize];s.wear=s.wear.saturating_sub(n);if s.wear==0{*s=Stack::default()}w.sync_bag();w.dirty=true;}
// Timing subset: normal dry, grounded player, no enchantments/effects.
// Unsupported block families still use native hardness and remain checklist PARTIAL.
pub fn mining(t:&Tool,id:u8)->Result<f32,&'static str>{
 let (hardness,kind,required)=match id{
 3=>(1.5,Kind::Pick,0),7|11|12|52=>(2.,Kind::Pick,0),13=>(3.,Kind::Pick,0),44=>(3.,Kind::Pick,1),53|54=>(5.,Kind::Pick,2),55=>(5.,Kind::Pick,0),56=>(50.,Kind::Pick,3),17=>(3.5,Kind::Pick,0),
 5=>(2.,Kind::Axe,0),8|9|16|47..=50=>(2.5,Kind::Axe,0),1=>(0.6,Kind::Shovel,0),2|4|60=>(0.5,Kind::Shovel,0),6=>(0.2,Kind::Hoe,0),_ =>(0.5,Kind::Axe,0)};
 if kind==Kind::Pick&&(t.kind!=Kind::Pick||t.tier<required){return Err("NEEDS CORRECT PICK TIER")}
 let speed=if t.kind==kind{t.speed}else{1.};Ok(((hardness*1.5/speed*20.).ceil()/20.).max(0.05))
}
pub fn self_test(dir:&std::path::Path)->std::io::Result<()> {
 for t in TOOLS{assert_eq!(crate::registry::initial_wear(t.id),if t.id<=106{60}else if t.id<=109{132}else if t.id<=114{251}else if t.id<=119{33}else{1562});assert!(sprite(t.id as u8).is_some());}
 assert!(mining(get(110).unwrap(),44).unwrap()<mining(get(104).unwrap(),5).unwrap());assert!(mining(get(115).unwrap(),44).is_err());assert!(mining(get(120).unwrap(),56).is_ok());assert!(mining(get(110).unwrap(),56).is_err());
 let mut w=World::generate(404023);w.bag.enabled=true;w.creative=false;w.bag.slots.fill(Stack::default());
 for (i,t) in TOOLS.iter().enumerate(){w.bag.slots[i]=Stack{id:t.id,count:1,wear:crate::registry::initial_wear(t.id)};}
 w.sync_bag();w.save(&dir.join("tools-world.bin"))?;let n=World::load(&dir.join("tools-world.bin"))?;assert_eq!(n.bag.slots,w.bag.slots);drop(n);
 w.bag.slots[0]=Stack{id:110,count:1,wear:2};w.sync_bag();w.set(60,20,60,44);assert!(w.mine([60,20,60]).is_ok());assert_eq!(w.bag.active().wear,1);w.set(60,20,60,44);assert!(w.mine([60,20,60]).is_ok());assert_eq!(w.bag.active().count,0);
 w.bag.slots[0]=Stack{id:112,count:1,wear:2};w.sync_bag();w.actors[0].health=20;w.actors[0].kind=3;w.strike(0).unwrap();assert_eq!(w.actors[0].health,13);assert_eq!(w.bag.active().wear,1);
 w.creative=true;wear(&mut w,10);assert_eq!(w.bag.active().wear,1);w.creative=false;wear(&mut w,1);assert_eq!(w.bag.active().count,0);
 println!("BRICKRUST_V023_TOOL_REGISTRY_MINING_DAMAGE_WEAR_SAVE_REOPEN_PASS");Ok(())
}
'''.replace('TOOLS_DATA',','.join(code))
(R/'src/tools.rs').write_text(module)
def patch(file,old,new):
 p=R/'src'/file;s=p.read_text();assert old in s,(file,old[:65]);p.write_text(s.replace(old,new,1))
patch('registry.rs','pub const ITEMS: [ItemDef; 88]','pub const ITEMS: [ItemDef; 109]');patch('registry.rs','pub const ITEMS: [ItemDef; 109] = [','pub const ITEMS: [ItemDef; 109] = [\n'+',\n'.join(defs)+',')
# Registry order affects Creative indices, preserve old prefix by move new definitions to end.
p=R/'src/registry.rs';s=p.read_text();start=s.index('\n'+',\n'.join(defs)+',');s=s[:start]+s[start:].replace('\n'+',\n'.join(defs)+',','',1);end=s.index('\n];',s.index('pub const ITEMS:'));s=s[:end]+',\n'.join(defs)+',\n'+s[end:];p.write_text(s)
patch('main.rs','mod production;','mod production;\nmod tools;');patch('main.rs','    let args: Vec<String> = std::env::args().collect();','    let args: Vec<String> = std::env::args().collect();\n    if value(&args,"--self-test-phase").as_deref()==Some("v023"){let p=PathBuf::from(value(&args,"--self-test").unwrap_or_else(||"/tmp/contracts".into()));tools::self_test(&p)?;return Ok(())}')
patch('world.rs','pub const SAVE_VERSION: u32 = 17;','pub const SAVE_VERSION: u32 = 18;')
patch('expansion.rs','.or_else(|| crate::production::name(id))','.or_else(|| crate::production::name(id)).or_else(||crate::tools::name(id))')
patch('expansion.rs','    if let Some(p) = crate::production::sprite(id) {','    if let Some(p)=crate::tools::sprite(id){return Some(p);}\n    if let Some(p) = crate::production::sprite(id) {')
patch('farming.rs','held == 90 && matches!(id, 1 | 2 | FARMLAND)','crate::tools::is_hoe(held) && matches!(id, 1 | 2 | FARMLAND)');patch('farming.rs','if held == 90 {','if crate::tools::is_hoe(held) {')
patch('game.rs','        if matches!(id, 3 | 7 | 11 | 12 | 13 | 44) && self.tools[0] == 0','        if let Some(t)=crate::tools::active(self){return crate::tools::mining(t,id);}\n        if matches!(id, 3 | 7 | 11 | 12 | 13 | 44) && self.tools[0] == 0')
patch('game.rs','self.loot_transaction(p.map(|v| v as f32 + 0.5), |w| w.mine_legacy(p))','self.loot_transaction(p.map(|v| v as f32 + 0.5), |w| {let n=if crate::tools::active(w).is_some_and(|t|t.kind==crate::tools::Kind::Sword){2}else{1};let result=w.mine_legacy(p)?;crate::tools::wear(w,n);Ok(result)})')
patch('actors.rs','        let damage = if self.creative {','        let tool=crate::tools::active(self).copied();\n        let damage = if self.creative {');patch('actors.rs','        } else if self.tools[2] > 0 {\n            3','        } else if let Some(t)=tool { t.damage\n        } else if self.tools[2] > 0 {\n            3')
# Consume after actor result determined to avoid borrowing World while actor mutable.
patch('actors.rs','        let a = &mut self.actors[index];\n        a.health = a.health.saturating_sub(damage);','        if let Some(t)=tool {crate::tools::wear(self,if t.kind==crate::tools::Kind::Sword {1}else{2});}\n        let a = &mut self.actors[index];\n        a.health = a.health.saturating_sub(damage);')
p=R/'src/content.rs';s=p.read_text();s=s.replace('pub const RECIPES: [Recipe; 46]','pub const RECIPES: [Recipe; 67]');pos=s.index('\n];',s.index('pub const RECIPES'));s=s[:pos]+',\n'.join(native_recipes)+',\n'+s[pos:];pos=s.index('\n];',s.index('pub const CRAFT_BOOK'));s=s[:pos]+','.join(map(str,range(46,67)))+','+s[pos:];p.write_text(s)
patch('crafting_grid.rs','const PATTERNS: &[(usize, &[&str])] = &[','const PATTERNS: &[(usize, &[&str])] = &[\n'+',\n'.join(patterns)+',');patch('crafting_grid.rs','        b\'a\' => 92,','        b\'g\' => 86,\n        b\'a\' => 92,')
for file in ['main.rs','graphics.rs']:
 p=R/'src'/file;s=p.read_text().replace('BrickRust0.22.0-ALPHA','BrickRust0.23.0-ALPHA').replace('BRICKRUST 0.22 W','BRICKRUST 0.23 W');p.write_text(s)
report=dict(pass_source_extraction=True,native_items=mapping,entry_pins=pins,sources_sha256=sources,output=str(f),sha256=hashlib.sha256(f.read_bytes()).hexdigest(),originals_unchanged=all(hashlib.sha256(Path(p).read_bytes()).hexdigest()==v for p,v in sources.items()),unchanged_pixels_outside21slots=True,reference_urls=['https://minecraft.wiki/w/Tier','https://minecraft.wiki/w/Damage','https://minecraft.wiki/w/Mining_speed','https://minecraft.wiki/w/Durability'],limitations=['Legacy240/241/242/90durability retained for save compatibility','Copper and netherite not implemented','Mining hardness fallback partial; no enchantments underwater penalties or harvesting without correct pick','Shovel path/axe strip secondary actions missing','No original runtime oracle; physical TG4040 NOT TESTED'])
(R/'reports/v023-tools-reference.json').write_text(json.dumps(report,indent=2));print('V023_TOOLS_SOURCE_INTEGRATED',len(spec))
