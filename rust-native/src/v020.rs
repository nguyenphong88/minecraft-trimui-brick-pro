use crate::{
    bag::Stack,
    world::{World, X, Y, Z},
};
use std::{fs, io, path::Path};
pub fn self_test(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    assert_eq!([X, Y, Z], [384, 48, 384]);
    let seed = dir.join("actual-v15.bin");
    let original = fs::read(&seed)?;
    let mut old = World::load(&seed)?;
    assert!(old.expanded_legacy);
    for y in 0..48usize {
        for z in 0..192usize {
            let from = 53 + (y * 192 + z) * 192;
            let to = World::index(0, y as i32, z as i32);
            assert_eq!(&old.blocks[to..to + 192], &original[from..from + 192]);
        }
    }
    let pin = (
        old.bag.clone(),
        old.containers.clone(),
        old.life.clone(),
        old.economy.clone(),
    );
    old.set(350, 20, 350, 7);
    old.player = [350.5, 30., 350.5, 0., 0.];
    old.save(&seed)?;
    assert_eq!(fs::read(seed.with_extension("v15-backup.bin"))?, original);
    assert_eq!(
        u32::from_le_bytes(fs::read(&seed)?[8..12].try_into().unwrap()),
        crate::world::SAVE_VERSION
    );
    let new = World::load(&seed)?;
    assert_eq!(new.get(350, 20, 350), 7);
    assert_eq!((new.bag, new.containers, new.life, new.economy), pin);
    drop(old);
    let mut q = b"BRKFLOW1".to_vec();
    q.extend_from_slice(&2u32.to_le_bytes());
    q.extend_from_slice(&0u64.to_le_bytes());
    for [x, y, z] in [[100, 10, 100], [191, 20, 191]] {
        q.extend_from_slice(&(((y * 192 + z) * 192 + x) as u32).to_le_bytes());
    }
    let mut f = crate::water::Fluid::default();
    f.restore_dimensions(&q, 192, 192).unwrap();
    let encoded = f.encode();
    assert_eq!(
        u32::from_le_bytes(encoded[20..24].try_into().unwrap()) as usize,
        World::index(100, 10, 100)
    );
    assert_eq!(
        u32::from_le_bytes(encoded[24..28].try_into().unwrap()) as usize,
        World::index(191, 20, 191)
    );
    println!("V020_WORLD384_SAVECURRENT_ACTUAL_V15_ALL_VOXELS_BYTEBACKUP_TYPED_STATE_FAR_EDIT_FLUID_REINDEX_PASS");
    crate::chest_pair::self_test(dir)?;
    let mut w = crate::v010::arena();
    w.enable_life();
    w.creative = true;
    w.bag.slots[0] = Stack {
        id: 23,
        count: 64,
        wear: 0,
    };
    w.sync_bag();
    w.set(60, 10, 60, 23);
    for _ in 0..40 {
        w.tick_fluids(0.25);
    }
    assert!(crate::water::is(w.get(62, 10, 60)));
    w.place([62, 11, 60]).unwrap();
    for _ in 0..80 {
        w.tick_fluids(0.25);
    }
    assert_eq!(w.get(62, 11, 60), 23);
    assert!([[1, 0], [-1, 0], [0, 1], [0, -1]]
        .iter()
        .any(|d| crate::water::is(w.get(62 + d[0], 11, 60 + d[1]))));
    w.save(&dir.join("water-stack.bin"))?;
    let r = World::load(&dir.join("water-stack.bin"))?;
    assert_eq!(r.blocks, w.blocks);
    println!("V020_CREATIVE_WATER_ABOVE_FLOW_SOURCE_PERSISTS_ADJACENT_FLOW_UPDATES_REOPEN_PASS");
    drop(r);
    drop(w);
    let mut a = crate::v010::arena();
    a.enable_life();
    a.creative = false;
    a.blocks.fill(0);
    for z in 15..120 {
        for x in 15..120 {
            a.set(x, 9, z, 3);
        }
    }
    a.player = [60.5, 10., 65.5, 0., 0.];
    a.spawn = [60.5, 10., 65.5];
    a.game_time = 100.;
    assert!(crate::actors::safe_hostile_point(&a, 0, 1).is_none());
    a.game_time = 400.;
    for i in 0..8 {
        let p = crate::actors::safe_hostile_point(&a, i, 1).unwrap();
        assert!((p[0] - a.player[0]).hypot(p[2] - a.player[2]) >= 24.);
        assert!((p[0] - a.spawn[0]).hypot(p[2] - a.spawn[2]) >= 16.);
    }
    a.actors = World::generate(4040).actors;
    a.prepare_hostile_spawns();
    a.place_object([60, 10, 62], 18).unwrap();
    let i = a.object_at([60, 10, 62]).unwrap();
    a.begin_sleep(i).unwrap();
    for _ in 0..200 {
        a.tick_sleep(0.05);
    }
    assert!(a.sleep.is_none());
    assert!(a.game_time < 300.);
    println!("V020_HOSTILE_DAY_LIGHT_PLAYER24_BED16_SAFE_SLEEP_NIGHT_TO_MORNING_PASS");

    let mut chase = crate::v010::arena();
    chase.enable_life();
    chase.enable_economy();
    chase.creative = false;
    chase.game_time = 400.;
    chase.player = [60.5, 10., 80.5, 0., 0.];
    let mut zombie = World::generate(4040).actors[7].clone();
    zombie.kind = 3;
    zombie.health = 20;
    zombie.pos = [60.5, 10., 60.5];
    zombie.yaw = std::f32::consts::PI;
    chase.actors = vec![zombie];
    for _ in 0..100 {
        chase.tick_actors(0.05);
    }
    assert!(chase.actors[0].pos[2] > 68.);
    assert!(chase.actors[0].pos[2] < 75.);
    println!("V020_ACTUAL_ZOMBIE_CHASE_FIVE_SECONDS_MOVES_OVER7_5_BLOCKS_FACE_FORWARD_PASS");

    let mut death = crate::v010::arena();
    death.enable_life();
    death.creative = false;
    death.game_time = 400.;
    death.health = 1;
    death.player = [60.5, 10., 65.5, 0., 0.];
    death.spawn = [70.5, 10., 70.5];
    let initial = World::generate(4040).actors;
    let mut z = initial[7].clone();
    z.kind = 3;
    z.health = 20;
    z.cooldown = 0.;
    z.pos = [60.5, 10., 64.5];
    let mut npc = initial[6].clone();
    npc.pos = death.spawn;
    npc.health = 20;
    death.actors = vec![z, npc];
    death.tick_actors(0.05);
    assert_eq!(death.health, 20);
    assert_eq!(death.actors[1].health, 20);
    assert!(!death.actor_blocks_player(death.player[..3].try_into().unwrap()));
    println!("V020_REAL_MOB_KILL_RESPAWN_PRESERVES_NPC_NO_PLAYER_OVERLAP_PASS");
    for item in [true, false] {
        for i in 0..101 {
            let r = crate::hand_animation::DURATION * i as f32 / 100.;
            let (p, a) = crate::hand_animation::first_person(r, item);
            assert!(p.iter().chain(a.iter()).all(|v| v.is_finite()));
        }
        assert_eq!(
            crate::hand_animation::first_person(0., item),
            ([0.; 3], [0.; 3])
        );
        assert_eq!(
            crate::hand_animation::first_person(crate::hand_animation::DURATION, item),
            ([0.; 3], [0.; 3])
        );
    }

    let rest = ([0.; 3], crate::hand_animation::matrix([0.; 3]));
    let active = ([1., 2., 3.], crate::hand_animation::matrix([0.4, 0.3, 0.2]));
    let (m, d) = crate::hand_animation::camera_bone_delta(rest, active);
    assert!(m[0] < 0. && m[1] > 0.);
    for c in 0..3 {
        let len = (0..3).map(|r| d[r * 4 + c].powi(2)).sum::<f32>();
        assert!((len - 1.).abs() < 0.00001);
    }
    let (_, idle) = crate::hand_animation::camera_bone_delta(rest, rest);
    assert_eq!(idle, rest.1);
    println!("V020_MOLANG_FIRSTPERSON_ITEM_ARM_CURVES_FINITE_BLEND_ENDPOINTS_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.actors.clear();
    w.enable_life();
    w.creative = true;
    w.game_time = 100.;
    w.player = [60.5, 10., 65.5, 0., -0.2];
    w.bag.slots.fill(Stack::default());
    w.bag.cursor = Stack::default();
    settings.third_person = false;
    settings.front_camera = false;
    settings.rain = false;
    match name {
        "zombiefront" | "zombieback" => {
            let mut a = World::generate(4040).actors[7].clone();
            a.kind = 3;
            a.health = 20;
            a.pos = [60.5, 10., 61.5];
            a.yaw = if name == "zombiefront" {
                std::f32::consts::PI
            } else {
                0.
            };
            w.actors.push(a);
        }
        "chest" => {
            w.place_object([60, 10, 62], 16).unwrap();
            w.place_object([61, 10, 62], 16).unwrap();
            w.enable_containers().unwrap();
            if let Some(crate::container_world::Contents::Chest(c)) =
                w.containers.entries.get_mut(&[61, 10, 62])
            {
                c.slots[26] = Stack {
                    id: 64,
                    count: 32,
                    wear: 0,
                };
            }
            w.player[4] = -0.3;
        }
        "plants" => {
            for (x, id) in [(59, 21), (60, 22), (61, 24)] {
                if id == 24 {
                    w.set(x, 9, 61, 1);
                    w.place_object([x, 10, 61], id).unwrap();
                } else {
                    w.set(x, 10, 61, id);
                }
            }
            w.player[4] = -0.1;
        }
        "water" => {
            w.set(60, 10, 60, 23);
            for _ in 0..40 {
                w.tick_fluids(0.25);
            }
            w.bag.slots[0] = Stack {
                id: 23,
                count: 64,
                wear: 0,
            };
            w.player[4] = -0.45;
        }
        "sleep" | "wake" => {
            w.creative = false;
            w.game_time = 400.;
            w.actors = World::generate(4040).actors;
            w.prepare_hostile_spawns();
            w.place_object([60, 10, 62], 18).unwrap();
            settings.third_person = true;
            w.player[4] = -0.3;
        }
        "travel" => {
            *w = World::generate(4040);
            w.actors.clear();
            w.enable_life();
            w.creative = true;
            w.player = w.tour_position(60, 60);
        }
        _ => {}
    }
    w.sync_bag();
    println!("V020_MAINLOOP_FIXTURE {}", name);
}
