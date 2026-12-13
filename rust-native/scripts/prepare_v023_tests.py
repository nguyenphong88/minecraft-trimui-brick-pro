from pathlib import Path
import json
r=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');p=r/'src/tools.rs';s=p.read_text();s=s.replace('    w.bag.enabled = true;','    w.enable_life();\n    w.bag.enabled = true;',1)
e='\n    w.player=[60.5,10.,65.5,0.,0.];w.set(62,10,65,9);\n'
j=json.loads((r/'reports/v023-tools-reference.json').read_text());mats={'minecraft:planks':8,'planks':8,'minecraft:cobblestone':12,'stone_crafting_materials':12,'minecraft:stone_tool_materials':12,'minecraft:iron_ingot':37,'minecraft:gold_ingot':85,'minecraft:diamond':86,'minecraft:stick':15}
for i,t in enumerate(j['native_items']):
 pin=j['entry_pins']['recipe/'+t['reference'].split(':')[1]];fills=[]
 for y,line in enumerate(pin['pattern']):
  for x,c in enumerate(line):
   if c!=' ':
    key=pin['key'][c];name=key.get('item',key.get('tag'));assert name in mats,name;fills.append((y*3+x,mats[name]))
 e+='    for mirror in [false,true]{w.bag.slots.fill(Stack::default());w.grid.cells.fill(Stack::default());\n'
 for slot,id in fills:e+=f'    w.grid.cells[if mirror{{{slot//3*3}+2-{slot%3}}}else{{{slot}}}]=Stack{{id:{id},count:1,wear:0}};\n'
 e+=f'    assert_eq!(w.grid.recipe(3),Some({46+i}));w.grid_craft(true).unwrap();assert_eq!(w.bag.total({t["native_id"]}),1);assert_eq!(w.bag.slots.iter().find(|v|v.id=={t["native_id"]}).unwrap().wear,{t["wear"]});}}\n'
e+='''
    w.bag.slots.fill(Stack{id:3,count:64,wear:0});let before=w.bag.clone();
    w.grid.cells.fill(Stack::default());w.grid.cells[0]=Stack{id:37,count:2,wear:0};w.grid.cells[3]=Stack{id:37,count:2,wear:0};w.grid.cells[6]=Stack{id:15,count:2,wear:0};let grid=w.grid.clone();
    assert!(w.grid_craft(true).is_err());assert_eq!(w.bag,before);assert_eq!(w.grid,grid);
    for id in [109,114,119,124]{w.bag.slots.fill(Stack::default());w.bag.slots[0]=Stack{id,count:1,wear:2};w.sync_bag();w.set(60,20,60,2);w.set(60,21,60,0);assert!(w.farm_can_use([60,20,60]));w.farm_use([60,20,60]).unwrap();assert_eq!(w.bag.active().wear,1);assert_eq!(w.get(60,20,60),60);}
    drop(w);
    let path=dir.join("actual-v17.bin");let original=std::fs::read(&path)?;let mut m=World::load(&path)?;assert_eq!(m.loaded_version,17);let bag=m.bag.clone();let voxels=m.blocks.clone();m.save(&path)?;assert_eq!(std::fs::read(path.with_extension("v17-backup.bin"))?,original);drop(m);let n=World::load(&path)?;assert_eq!(n.loaded_version,18);assert_eq!(n.bag,bag);assert_eq!(n.blocks,voxels);
    println!("V023_GRID21_MIRROR_WEAR_FULLBAG_HOES4_ACTUAL17_BYTEBACKUP_SAVE18_PASS");
'''
s=s.replace('    println!("BRICKRUST_V023_TOOL_REGISTRY_MINING_DAMAGE_WEAR_SAVE_REOPEN_PASS");',e+'    println!("BRICKRUST_V023_TOOL_REGISTRY_MINING_DAMAGE_WEAR_SAVE_REOPEN_PASS");');p.write_text(s)
for name in ['slice','modules','mainloop','production','containers','stress','wide','performance','launcher']:
 s=(r/f'scripts/test_v022_{name}.py').read_text().replace('v022','v023').replace('V022','V023').replace('--fixture-v023-production','--fixture-v022-production').replace('--self-test-phase v023','--self-test-phase v022').replace('V023_GRID7_','V022_GRID7_').replace('V023_FOOD8_','V022_FOOD8_');(r/f'scripts/test_v023_{name}.py').write_text(s)
(r/'scripts/v023_save.py').write_text((r/'scripts/v022_save.py').read_text().replace('[0]==17','[0]==18'))
p=r/'scripts/test_v023_slice.py';s=p.read_text().replace('/runner --kernel49 100 /brickrust --self-test /tmp/contracts --self-test-phase v022','/runner --kernel49 100 /brickrust --self-test /tmp/contracts --self-test-phase v023').replace("'V022_FOOD8_FUEL14_CHARCOAL_SPECIES_LOOT_EFFECT_CODEC_CHEST_REOPEN_PASS'","'V023_GRID21_MIRROR_WEAR_FULLBAG_HOES4_ACTUAL17_BYTEBACKUP_SAVE18_PASS'").replace('/bin/busybox cp /seed/actual-v15.bin /seed/actual-v16.bin /tmp/contracts/','/bin/busybox cp /seed/actual-v15.bin /seed/actual-v16.bin /seed/actual-v17.bin /tmp/contracts/').replace("c.put('TRAILER!!!',0)","c.add('seed/actual-v17.bin',R/'private/bedrock-v022/production-arm64/eatraw-world.bin');c.put('TRAILER!!!',0)").replace('/bin/busybox rm -f /tmp/contracts/actual-v16.bin /seed/actual-v16.bin','/bin/busybox rm -f /tmp/contracts/* /seed/actual-v16.bin /seed/actual-v17.bin\n/bin/busybox cp /seed/actual-v15.bin /tmp/contracts/').replace('timeout=115','timeout=200');p.write_text(s)
print('V023_TESTS_PREPARED')
