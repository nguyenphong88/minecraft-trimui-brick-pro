use crate::{bag::Stack, world::World};
use std::{fs, io, path::Path};
fn stack(id: u16, n: u16) -> Stack {
    Stack {
        id,
        count: n,
        wear: 0,
    }
}
pub fn arena() -> World {
    let mut w = World::generate(4040);
    w.blocks.fill(0);
    w.objects.clear();
    w.actors.clear();
    w.fluid = crate::water::Fluid::default();
    for z in 40..82 {
        for x in 40..82 {
            w.set(x, 9, z, 3);
        }
    }
    w.player = [60.5, 10., 60.5, 0., 0.];
    w.spawn = [60.5, 10., 60.5];
    w.enable_slots();
    w
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut w = arena();
    w.bag.add(stack(8, 130)).unwrap();
    w.sync_bag();
    assert_eq!(w.bag.slots[0].count, 64);
    w.inventory_action(0, 1).unwrap();
    w.inventory_action(2, 1).unwrap();
    assert_eq!(w.bag.cursor.count, 31);
    assert_eq!(w.inventory[8], 130);
    w.inventory_action(3, 0).unwrap();
    assert_eq!(w.inventory[8], 130);
    w.set(58, 10, 60, 9);
    w.bag.add(stack(15, 8)).unwrap();
    w.sync_bag();
    w.craft(3).unwrap();
    w.craft(3).unwrap();
    assert_eq!(w.bag.total(240), 2);
    let tool = w.bag.slots.iter().position(|s| s.id == 240).unwrap();
    let second = w.bag.slots.iter().rposition(|s| s.id == 240).unwrap();
    w.bag.hotbar = second as u8;
    w.sync_bag();
    w.set(64, 10, 60, 3);
    w.mine([64, 10, 60]).unwrap();
    assert_eq!(w.bag.slots[tool].wear, 60);
    assert_eq!(w.bag.slots[second].wear, 59);
    let mut large = arena();
    large.bag.add(stack(4, 1024)).unwrap();
    large.sync_bag();
    large.set(64, 10, 60, 4);
    large.mine([64, 10, 60]).unwrap();
    assert_eq!(large.inventory[4], 1025);
    large.save(&dir.join("over999.bin"))?;
    assert_eq!(World::load(&dir.join("over999.bin"))?.bag, large.bag);
    assert_eq!(crate::content::boxes(crate::water::id(10))[0].1[1], 1.);
    assert_eq!(crate::content::boxes(45)[0].1[1], 0.5);
    println!("V010_MULTI_STACK_OVER999_PICKUP_SAVE_FLOW10_RAY_SHAPE_PASS");
    let mut owned = arena();
    owned.creative = true;
    owned.bag.add(stack(4, 80)).unwrap();
    owned.bag.cursor = stack(4, 7);
    owned.bag.overflow[4] = 9;
    owned.sync_bag();
    assert_eq!(owned.owned_count(4), 96);
    assert_eq!(owned.owned_count(32), 0);
    owned
        .catalog_give(crate::bag::CATALOG.iter().position(|i| *i == 32).unwrap())
        .unwrap();
    assert_eq!(owned.owned_count(32), 16);
    println!("V011_CREATIVE_OWNED_TOTAL_SLOTS_CURSOR_OVERFLOW_EMPTY_CATALOG_PASS");

    let mut full = arena();
    for s in &mut full.bag.slots {
        *s = stack(3, 64)
    }
    full.sync_bag();
    full.set(64, 10, 60, 4);
    let old = full.clone();
    assert!(full.mine([64, 10, 60]).is_err());
    assert_eq!(full.blocks, old.blocks);
    assert_eq!(full.bag, old.bag);
    assert_eq!(full.fluid.encode(), old.fluid.encode());
    full.bag.slots[0] = stack(32, 16);
    full.sync_bag();
    full.set(64, 10, 60, 23);
    let before = full.clone();
    assert!(full.bucket_use([64, 10, 60], [64, 10, 61]).is_err());
    assert_eq!(full.bag, before.bag);
    assert_eq!(full.blocks, before.blocks);
    let mut craft_full = full.clone();
    craft_full.bag.slots[0] = stack(8, 64);
    craft_full.sync_bag();
    let old = craft_full.clone();
    assert!(craft_full.craft(2).is_err());
    assert_eq!(craft_full.bag, old.bag);
    assert_eq!(craft_full.inventory, old.inventory);
    let mut catalog = arena();
    catalog.creative = true;
    catalog
        .catalog_give(crate::bag::CATALOG.iter().position(|id| *id == 32).unwrap())
        .unwrap();
    assert_eq!(catalog.bag.active(), stack(32, 16));
    catalog.rotate_hotbar(1);
    catalog
        .catalog_give(
            crate::bag::CATALOG
                .iter()
                .position(|id| *id == 241)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(catalog.tools[1], 140);
    catalog.creative = false;
    assert!(catalog.catalog_give(0).is_err());
    let mut water = arena();
    water.bag.slots[0] = stack(32, 1);
    water.sync_bag();
    water.set(64, 10, 60, 23);
    water.bucket_use([64, 10, 60], [64, 10, 61]).unwrap();
    assert_eq!(water.bag.active().id, 33);
    assert_eq!(water.get(64, 10, 60), 0);
    water.bucket_use([64, 9, 60], [64, 10, 60]).unwrap();
    assert_eq!(water.bag.active().id, 32);
    assert_eq!(water.get(64, 10, 60), 23);
    water.bag.slots[1] = stack(38, 6);
    water.bag.hotbar = 1;
    water.sync_bag();
    water.place([64, 10, 60]).unwrap();
    assert_eq!(water.get(64, 10, 60), 46);
    assert!(!water.water_at([64.5, 10.25, 60.5]));
    assert!(water.water_at([64.5, 10.7, 60.5]));
    water.bag.hotbar = 0;
    water.sync_bag();
    water.bucket_use([64, 10, 60], [64, 10, 61]).unwrap();
    assert_eq!(water.get(64, 10, 60), 45);
    water.bucket_use([64, 10, 60], [64, 10, 61]).unwrap();
    assert_eq!(water.get(64, 10, 60), 46);
    water.mine([64, 10, 60]).unwrap();
    assert_eq!(water.get(64, 10, 60), 23);
    assert_eq!(water.bag.total(38), 6);
    water.set(68, 10, 60, 23);
    water.set(70, 10, 60, 23);
    water.set(69, 9, 60, 23);
    for _ in 0..10 {
        water.tick_fluids(0.25);
    }
    assert_eq!(water.get(69, 10, 60), 23);
    let mut iron = arena();
    iron.set(58, 10, 60, 9);
    iron.bag.slots[0] = stack(44, 3);
    iron.bag.slots[1] = stack(14, 1);
    iron.sync_bag();
    iron.place_object([62, 10, 60], 17).unwrap();
    for _ in 0..3 {
        iron.furnace_action(0, 0, false).unwrap();
    }
    iron.furnace_action(0, 1, false).unwrap();
    for _ in 0..303 {
        iron.tick_objects(0.1);
    }
    assert_eq!(iron.objects[0].output, 37);
    assert_eq!(iron.objects[0].output_n, 3);
    for _ in 0..3 {
        iron.furnace_action(0, 2, true).unwrap();
    }
    assert_eq!(iron.inventory[37], 3);
    iron.craft(19).unwrap();
    assert_eq!(iron.bag.total(32), 1);
    assert_eq!(iron.inventory[37], 0);
    iron.save(&dir.join("iron-bucket.bin"))?;
    assert_eq!(World::load(&dir.join("iron-bucket.bin"))?.bag, iron.bag);
    println!("V010_IRON_SMELT_3INGOTS_CRAFT_BUCKET_SAVE_REOPEN_PASS");
    let path = dir.join("v010-water.bin");
    water.bag.cursor = stack(4, 17);
    water.sync_bag();
    water.tick_fluids(0.1);
    water.save(&path)?;
    let mut loaded = World::load(&path)?;
    assert_eq!(loaded.bag, water.bag);
    assert_eq!(loaded.fluid.encode(), water.fluid.encode());
    assert_eq!(loaded.fluid.elapsed, water.fluid.elapsed);
    for _ in 0..80 {
        assert_eq!(water.tick_fluids(0.25), loaded.tick_fluids(0.25));
        assert_eq!(water.blocks, loaded.blocks);
    }
    println!("V010_SLOTS36_HOTBAR9_SPLIT_MERGE_CURSOR_TOOL_FULLBAG_ROLLBACK_WATER_BUCKET_WETSLAB_QUEUE_REOPEN_PASS");
    let mut ai = arena();
    ai.game_time = 350.;
    let mut a = crate::actors::initial(&ai)[0].clone();
    a.kind = 0;
    a.health = 20;
    a.pos = [60.5, 10., 58.7];
    ai.actors = vec![a.clone()];
    for _ in 0..10 {
        ai.tick_mob_combat(0.05);
    }
    assert!(ai.combat.fuse[0] > 0.4);
    ai.set(60, 11, 59, 3);
    ai.tick_mob_combat(0.05);
    assert_eq!(ai.combat.fuse[0], 0.);
    ai.set(60, 11, 59, 0);
    for _ in 0..10 {
        ai.tick_mob_combat(0.05);
    }
    ai.player[2] = 70.;
    ai.tick_mob_combat(0.05);
    assert_eq!(ai.combat.fuse[0], 0.);
    ai.player[2] = 60.5;
    for _ in 0..16 {
        ai.tick_mob_combat(0.05);
    }
    let p = dir.join("v010-ai.bin");
    ai.save(&p)?;
    let mut reopened = World::load(&p)?;
    assert_eq!(ai.combat, reopened.combat);
    for _ in 0..16 {
        ai.tick_mob_combat(0.05);
        reopened.tick_mob_combat(0.05);
    }
    assert_eq!(ai.actors[0].health, 0);
    assert_eq!(ai.blocks, reopened.blocks);
    assert_eq!(ai.health, reopened.health);
    let mut sk = arena();
    a.kind = 1;
    a.pos = [60.5, 10., 52.5];
    a.health = 20;
    sk.actors = vec![a];
    sk.tick_mob_combat(0.05);
    assert_eq!(sk.combat.arrows.len(), 1);
    assert_eq!(sk.combat.shot[0], 3.);
    let p = dir.join("v010-arrows.bin");
    sk.save(&p)?;
    let mut restored = World::load(&p)?;
    assert_eq!(sk.combat, restored.combat);
    for _ in 0..40 {
        sk.tick_mob_combat(0.05);
        restored.tick_mob_combat(0.05);
    }
    assert_eq!(sk.health, 17);
    assert_eq!(sk.health, restored.health);
    assert_eq!(sk.combat, restored.combat);
    let mut wall = arena();
    wall.actors = sk.actors.clone();
    wall.set(60, 11, 55, 3);
    wall.tick_mob_combat(0.05);
    assert!(wall.combat.arrows.is_empty());
    assert_eq!(wall.health, 20);
    let mut bad = crate::mobs::encode(&sk.combat).unwrap();
    bad[8] = 17;
    assert!(crate::mobs::decode(&bad).is_err());
    let mut bad = crate::bag::encode(&w.bag);
    bad[9] = 9;
    assert!(crate::bag::decode(&bad).is_err());
    let mut bad = water.fluid.encode();
    bad[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(water.fluid.restore(&bad).is_err());
    println!("V010_CREEPER_FUSE_CANCEL_LOS_EXPLODE_SKELETON_ARROWS_WALL_BLOCK_TIMER_PROJECTILE_REOPEN_CORRUPT_REJECT_PASS");
    // Real legacy v6 bytes, not generated by stripping the new v7 serializer.
    let legacy = dir.join("actual-v6.bin");
    if legacy.exists() {
        let bytes = fs::read(&legacy)?;
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 6);
        let mut old = World::load(&legacy)?;
        let blocks = old.blocks.clone();
        let counts = old.inventory;
        old.enable_slots();
        old.save(&legacy)?;
        assert_eq!(fs::read(legacy.with_extension("v6-backup.bin"))?, bytes);
        let next = World::load(&legacy)?;
        assert_eq!(next.blocks, blocks);
        for id in 1..32 {
            assert_eq!(
                next.bag.total(id as u16) + next.bag.overflow[id],
                counts[id]
            );
        }
        println!("V010_ACTUAL_V6_BYTE_IDENTICAL_BACKUP_ALL_BLOCKS_ITEM_TOTALS_V7_REOPEN_PASS");
    }
    Ok(())
}

pub fn scene(w: &mut World, name: &str) {
    *w = arena();
    w.creative = true;
    for (i, id, n) in [
        (0, 4, 16),
        (1, 8, 64),
        (2, 20, 32),
        (3, 32, 16),
        (4, 33, 1),
        (5, 38, 32),
        (6, 37, 16),
    ] {
        w.bag.slots[i] = stack(id, n);
    }
    w.bag.slots[7] = Stack {
        id: 240,
        count: 1,
        wear: 60,
    };
    w.bag.slots[8] = Stack {
        id: 241,
        count: 1,
        wear: 140,
    };
    w.bag.slots[9] = stack(4, 64);
    w.bag.slots[10] = stack(4, 16);
    w.bag.slots[11] = stack(29, 3);
    w.bag.slots[12] = stack(15, 32);
    w.sync_bag();
    w.player = [60.5, 10., 65.5, 0., -0.35];
    match name {
        "inventory" => {
            w.bag.cursor = stack(4, 7);
            w.sync_bag();
        }
        "bucket" => {
            w.bag.hotbar = 4;
            w.set(60, 10, 61, 23);
        }
        "slab" => {
            w.bag.hotbar = 5;
            w.set(60, 10, 61, 46);
            w.set(61, 10, 61, 45);
            w.set(62, 10, 61, 23);
        }
        "mobs" => {
            let base = crate::actors::initial(w)[0].clone();
            for (kind, x, z) in [
                (0, 58.5, 60.5),
                (1, 60.5, 60.5),
                (2, 62.5, 60.5),
                (3, 64.5, 60.5),
                (4, 57.5, 62.5),
                (5, 62.5, 62.5),
                (6, 64.5, 62.5),
            ] {
                let mut a = base.clone();
                a.kind = kind;
                a.pos = [x, 10., z];
                a.health = a.max_health();
                w.actors.push(a);
            }
            w.combat.fuse[0] = 0.6;
            w.combat.arrows.push(crate::mobs::Arrow {
                pos: [60.5, 11.5, 62.],
                velocity: [0., 0., 8.],
                ttl: 4.,
            });
        }
        "play" => {
            w.creative = false;
            for z in 40..82 {
                for x in 40..82 {
                    w.set(x, 9, z, 2);
                }
            }
            w.player = [60.5, 10., 65.5, 0., -0.6];
        }
        _ => {}
    }
    w.sync_bag();
    println!("V010_FIXTURE_SCENE {} canonical_slots=true", name);
}
