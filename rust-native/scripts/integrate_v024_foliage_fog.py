from pathlib import Path
import shutil,json,re
R=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');b=R/'work/v024-before-foliage-fog';assert not b.exists();b.mkdir();shutil.copytree(R/'src',b/'src');shutil.copy2(R/'build/brickrust',b/'brickrust');shutil.copy2(R/'reports/build.json',b/'build.json')
(R/'src/foliage.rs').write_text('''//! Bounded native leaf ticks. Block6=natural/unclassified legacy;62=player-placed persistent.
use crate::world::{World,X,Y,Z};
use std::collections::{VecDeque,BTreeSet};
pub const PLACED:u8=62;pub const LIMIT:usize=4096;
#[derive(Clone,Default)]pub struct Pending{queue:VecDeque<([i32;3],f32)>,keys:BTreeSet<[i32;3]>,clock:f32,cursor:usize}
pub fn leaf(id:u8)->bool{matches!(id,6|PLACED)}
impl Pending{fn put(&mut self,p:[i32;3],due:f32){if self.queue.len()<LIMIT&&self.keys.insert(p){self.queue.push_back((p,due));}}}
fn delay(w:&World,p:[i32;3])->f32{let x=(World::index(p[0],p[1],p[2])as u64).wrapping_mul(0x9e3779b97f4a7c15)^w.seed;1.+((x^(x>>32))%90)as f32/10.}
const DIRS:[[i32;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
pub fn connected(w:&World,p:[i32;3])->bool{
 let mut queue=[([0;3],0u8);129];let(mut head,mut tail)=(0,1);queue[0]=(p,0);let mut seen=[false;729];seen[364]=true;
 while head<tail{let(c,d)=queue[head];head+=1;if d>=4{continue}
  for offset in DIRS{let q=std::array::from_fn(|i|c[i]+offset[i]);let id=w.get(q[0],q[1],q[2]);if id==5{return true}if !leaf(id)||d+1>=4{continue}
   let rel=std::array::from_fn::<_,3,_>(|i|q[i]-p[i]+4);if rel.iter().any(|v|!(0..9).contains(v)){continue}let key=((rel[1]*9+rel[2])*9+rel[0])as usize;if !seen[key]{seen[key]=true;if tail<queue.len(){queue[tail]=(q,d+1);tail+=1;}}
  }
 }false
}
impl World{
 pub fn schedule_leaf_near(&mut self,p:[i32;3]){for dy in -4i32..=4{for dz in -4i32..=4{for dx in -4i32..=4{if dx.abs()+dy.abs()+dz.abs()>4{continue}let q=[p[0]+dx,p[1]+dy,p[2]+dz];if self.get(q[0],q[1],q[2])==6{let due=self.game_time+delay(self,q);self.foliage.put(q,due);}}}}}
 pub fn tick_foliage(&mut self,dt:f32)->Vec<[i32;2]>{
  if !dt.is_finite()||dt<=0.{return vec![]}self.foliage.clock+=dt.min(0.1);if self.foliage.clock<0.1{return vec![]}self.foliage.clock=(self.foliage.clock-0.1).min(0.1);
  // Reconcile only8 nearby columns per tick; resumes orphan leaves after reload without a world scan.
  for _ in 0..8{let n=self.foliage.cursor%4225;self.foliage.cursor=(n+1)%4225;let x=self.player[0].floor()as i32-32+(n%65)as i32;let z=self.player[2].floor()as i32-32+(n/65)as i32;if !(0..X).contains(&x)||!(0..Z).contains(&z){continue}for y in 1..Y{if self.get(x,y,z)==6{let p=[x,y,z];let due=self.game_time+delay(self,p);self.foliage.put(p,due);}}}
  let mut changes=vec![];for _ in 0..2{let Some((p,due))=self.foliage.queue.pop_front()else{break};self.foliage.keys.remove(&p);if due>self.game_time{self.foliage.put(p,due);continue}if self.get(p[0],p[1],p[2])!=6||connected(self,p){continue}
   // Native sapling subset, not full Bedrock leaf loot/enchantment tables.
   let drops=self.life.enabled&&(self.food_state.rng.wrapping_add(World::index(p[0],p[1],p[2])as u32)%20==0);
   if drops{let stack=crate::bag::Stack{id:24,count:1,wear:0};if self.life.spawn(stack,p.map(|v|v as f32+0.5),[0.;3],0.5,crate::world_life::LOOT_LIMIT).is_err(){self.foliage.put(p,self.game_time+1.);continue}self.food_state.roll(100);}
   if self.set(p[0],p[1],p[2],0){if self.leaf_fx.len()>=8{self.leaf_fx.remove(0);}self.leaf_fx.push((p.map(|v|v as f32+0.5),self.game_time));let chunk=[p[0]/16,p[2]/16];if !changes.contains(&chunk){changes.push(chunk);}}
  }changes
 }
}
pub fn self_test(dir:&std::path::Path)->std::io::Result<()>{
 let mut w=crate::v010::arena();w.enable_life();w.actors.clear();w.set(70,20,70,5);for x in 71..=74{w.set(x,20,70,6);}assert!(connected(&w,[74,20,70]));w.set(75,20,70,6);assert!(!connected(&w,[75,20,70]));w.set(75,20,70,0);
 w.bag.slots.fill(crate::bag::Stack::default());w.bag.slots[0]=crate::bag::Stack{id:6,count:2,wear:0};w.sync_bag();w.creative=false;w.place([78,20,70]).unwrap();assert_eq!(w.get(78,20,70),PLACED);w.set(70,20,70,0);
 let mut peak=0;for _ in 0..240{w.game_time+=0.1;let before=w.blocks.iter().filter(|b|**b==6).count();w.tick_foliage(0.1);let after=w.blocks.iter().filter(|b|**b==6).count();assert!(before.saturating_sub(after)<=2);peak=peak.max(w.foliage.queue.len());}
 for x in 71..=74{assert_eq!(w.get(x,20,70),0);}assert_eq!(w.get(78,20,70),PLACED);assert!(peak<=LIMIT);
 w.save(&dir.join("leaf-world.bin"))?;let mut loaded=World::load(&dir.join("leaf-world.bin"))?;assert_eq!(loaded.get(78,20,70),PLACED);assert_eq!(loaded.mine([78,20,70]).unwrap(),6);drop(loaded);drop(w);
 // Real release18 migrates without rewriting any voxel and preserves its exact pre-upgrade file.
 let p=dir.join("actual-v18.bin");let original=std::fs::read(&p)?;let mut w=World::load(&p)?;assert_eq!(w.loaded_version,18);let hash=crate::world::checksum(&w.blocks);let bag=w.bag.clone();w.save(&p)?;assert_eq!(std::fs::read(p.with_extension("v18-backup.bin"))?,original);drop(w);let w=World::load(&p)?;assert_eq!(w.loaded_version,crate::world::SAVE_VERSION);assert_eq!(crate::world::checksum(&w.blocks),hash);assert_eq!(w.bag,bag);
 println!("V024_LEAF_DISTANCE4_GRADUAL_BUDGET2_PLACED62_SAVE19_MINEITEM6_ACTUAL18_BYTEBACKUP_PASS");Ok(())
}
''')
def patch(file,old,new):
 p=R/'src'/file;s=p.read_text();assert old in s,(file,old[:55]);p.write_text(s.replace(old,new,1))
patch('world.rs','pub const SAVE_VERSION: u32 = 18;','pub const SAVE_VERSION: u32 = 19;');patch('world.rs','    pub leaf_fx: Vec<([f32; 3], f32)>,','    pub leaf_fx: Vec<([f32; 3], f32)>,\n    pub foliage: crate::foliage::Pending,')
p=R/'src/world.rs';s=p.read_text().replace('            leaf_fx: Vec::new(),','            leaf_fx: Vec::new(),\n            foliage: crate::foliage::Pending::default(),');needle='        self.blocks[i] = id;';s=s.replace(needle,needle+'\n        if old==5&&id!=5||crate::foliage::leaf(old)&&!crate::foliage::leaf(id){self.schedule_leaf_near(cell);}',1);p.write_text(s)
p=R/'src/content.rs';s=p.read_text().replace('pub const MAX_BLOCK: u8 = 61;','pub const MAX_BLOCK: u8 = 62;').replace('pub const ITEM_COUNT: usize = 62;','pub const ITEM_COUNT: usize = 63;').replace('pub const NAMES: [&str; 62]','pub const NAMES: [&str; 63]').replace('pub const COLORS: [[f32; 3]; 62]','pub const COLORS: [[f32; 3]; 63]');i=s.index('\n];',s.index('pub const NAMES:'));s=s[:i]+'    "LEAVES",\n'+s[i:];i=s.index('\n];',s.index('pub const COLORS:'));s=s[:i]+'    [0.18,0.5,0.12],\n'+s[i:];p.write_text(s)
p=R/'src/registry.rs';s=p.read_text().replace('pub const BLOCK_KEYS: [&str; 62]','pub const BLOCK_KEYS: [&str; 63]');i=s.index('\n];',s.index('pub const BLOCK_KEYS:'));s=s[:i]+'    "brickrust:placed_leaves",\n'+s[i:];p.write_text(s)
p=R/'src/game.rs';s=p.read_text().replace('            6 => 0.18,','            6 | 62 => 0.18,').replace('            45 | 46 => 38,','            62 => 6,\n            45 | 46 => 38,').replace('        if id == 6 {','        if crate::foliage::leaf(id) {').replace('self.bag_transaction(|w| w.place_legacy(p))','self.bag_transaction(|w| {w.place_legacy(p)?;if w.selected==6{w.set(p[0],p[1],p[2],crate::foliage::PLACED);}Ok(())})');p.write_text(s)
p=R/'src/tools.rs';s=p.read_text().replace('        6 => (0.2, Kind::Hoe, 0),','        6 | 62 => (0.2, Kind::Hoe, 0),').replace('assert_eq!(n.loaded_version, 18);','assert_eq!(n.loaded_version, crate::world::SAVE_VERSION);');p.write_text(s)
p=R/'src/background_save.rs';s=p.read_text().replace('ACTUAL17_BACKUP18_EXIT_DRAIN_PASS','ACTUAL17_BACKUP19_EXIT_DRAIN_PASS');p.write_text(s)
p=R/'src/main.rs';s=p.read_text().replace('mod farming;','mod farming;\nmod foliage;',1);needle='    let args: Vec<String> = std::env::args().collect();';s=s.replace(needle,needle+'\n    if value(&args,"--self-test-phase").as_deref()==Some("v024-leaf"){let p=PathBuf::from(value(&args,"--self-test").unwrap_or_else(||"/tmp/contracts".into()));foliage::self_test(&p)?;return Ok(())}',1)
needle='                for chunk in w.tick_farming(dt) {';s=s.replace(needle,'                for chunk in w.tick_foliage(dt){renderer.edited(&w,chunk[0]*16+8,chunk[1]*16+8);}\n'+needle,1)
# Empty leaf/grass loot is a successful removal, never an AIR item.
a=s.index('                                                &format!(',s.index('match w.mine(target)'));b=s.index('\n                                            );',a);s=s[:a]+'''                                                &if drop==0 {"BLOCK CLEARED - NO ITEM DROP".to_owned()}else{format!("{} {}",if w.life.enabled&&!w.creative{"DROPPED"}else{"COLLECTED"},bag::name(drop as u16))},'''+s[b:];s=s.replace('BrickRust0.24.0-DEV','BrickRust0.24.0-ALPHA');p.write_text(s)
p=R/'src/graphics.rs';s=p.read_text().replace('    uv_scale: i32,','    uv_scale: i32,\n    fog:i32,\n    fog_eye:i32,\n    submerged_since:Option<f32>,',1)
a=s.index('        let vs=shader(');b=s.index('        let program',a);part=s[a:b];part=part.replace('varying float v_light;','varying float v_light;varying float v_distance;',2);part=part.replace('uniform float u_local;','uniform float u_local;uniform vec4 u_eye;',1);part=part.replace('gl_Position=u_mvp*vec4(a_pos,1.0);','v_distance=length(a_pos-u_eye.xyz);gl_Position=u_mvp*vec4(a_pos,1.0);',1);part=part.replace('uniform float u_vscale;','uniform float u_vscale;uniform vec4 u_fog;',1);part=part.replace('gl_FragColor=vec4(c*v_light,u_opacity);','vec3 lit=mix(c*v_light,u_fog.rgb,clamp(v_distance*u_fog.a,0.0,0.98));gl_FragColor=vec4(lit,u_opacity);',1);s=s[:a]+part+s[b:]
needle='        let uv_scale = (gl.GetUniformLocation)(program, b"u_vscale\\0".as_ptr() as _);';assert needle in s;s=s.replace(needle,needle+'\n        let fog=(gl.GetUniformLocation)(program,b"u_fog\\0".as_ptr() as _);let fog_eye=(gl.GetUniformLocation)(program,b"u_eye\\0".as_ptr() as _);if fog<0||fog_eye<0{return Err("water fog shader uniforms missing".into());}',1);s=s.replace('            uv_scale,','            uv_scale,\n            fog,\n            fog_eye,\n            submerged_since:None,',1)
s=s.replace('if (id < 16 || fluid)','if (id < 16 || id==62 || fluid)').replace('|| id == 6 && next == 6','|| crate::foliage::leaf(id) && crate::foliage::leaf(next)');s=s.replace('                            let tile = match (id, face) {','                            let tile = match (id, face) {\n                                (62,_)=>6,',1)
needle='        (self.gl.ClearColor)(0.46 * daylight, 0.71 * daylight, 0.91 * daylight, 1.);';assert needle in s;s=s.replace(needle,'''        let submerged=w.water_at([viewpoint[0],viewpoint[1],viewpoint[2]]);
        let fog=if submerged{let entered=*self.submerged_since.get_or_insert(w.game_time);let t=(w.game_time-entered).max(0.);let fraction=if t<5.{0.25+0.35*t/5.}else{(0.6+0.4*(t-5.)/25.).min(1.)};[68./255.*daylight,175./255.*daylight,245./255.*daylight,1./(0.01+(60.-0.01)*fraction)]}else{self.submerged_since=None;[0.;4]};
        if submerged{(self.gl.ClearColor)(fog[0],fog[1],fog[2],1.);}else{(self.gl.ClearColor)(0.46*daylight,0.71*daylight,0.91*daylight,1.);}
''',1)
needle='        (self.gl.UseProgram)(self.program);';s=s.replace(needle,needle+'\n        let eye=[viewpoint[0],viewpoint[1],viewpoint[2],0.];(self.gl.Uniform4fv)(self.fog_eye,1,eye.as_ptr());(self.gl.Uniform4fv)(self.fog,1,fog.as_ptr());',1)
needle='        if w.sleep.is_none()\n';assert needle in s;s=s.replace(needle,'        // Viewmodel and HUD use their own coordinates; do not apply world-distance fog.\n        (self.gl.Uniform4fv)(self.fog,1,[0f32;4].as_ptr());\n'+needle,1);s=s.replace('BRICKRUST 0.24DEV W','BRICKRUST 0.24 W');p.write_text(s)
print('SAVE19_PLACED_LEAF_STATE_BOUNDED_DECAY_UNDERWATER_FOG_GRASS_TOAST_INTEGRATED')
