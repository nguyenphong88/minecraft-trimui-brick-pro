//! Separate 512-wide districts keep the active block array at a fixed size.
use crate::{
    bag::Stack,
    container_world::Contents,
    objects::Object,
    world::{World, X, Y, Z},
};

pub(crate) fn put(w: &mut World, x: i32, y: i32, z: i32, id: u8) {
    w.blocks[World::index(x, y, z)] = id;
}
pub(crate) fn object(w: &mut World, p: [i32; 3], kind: u8, facing: u8) {
    let mut o = Object::new(p, kind);
    o.facing = facing;
    for ([x, y, z], id) in o.cells() {
        put(w, x, y, z, id);
    }
    w.objects.push(o);
}
pub(crate) fn cottage(w: &mut World, x: i32, z: i32, side: i32, n: usize, style: u8) {
    let roof = match style {
        4 => 92,
        5 => 85,
        _ => [82, 81, 83][n % 3],
    };
    let wood = if style == 5 { 91 } else { 84 };
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            let (a, b) = (x + dx, z + dz);
            put(w, a, 13, b, wood);
            if dx.abs() != 3 && dz.abs() != 3 {
                continue;
            }
            for dy in 0..4 {
                let id = if dx.abs() == 3 && dz.abs() == 3 {
                    if style == 5 {
                        90
                    } else {
                        5
                    }
                } else if dx == 0 && dz == 3 * side && dy < 2 {
                    0
                } else if dy == 1
                    && (dx.abs() == 3 && dz.abs() <= 1 || dx.abs() == 2 && dz.abs() == 3)
                {
                    0
                } else if dy == 3 {
                    wood
                } else {
                    80
                };
                put(w, a, 14 + dy, b, id);
            }
        }
    }
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            let h = 17 + (4 - dx.abs()) / 2;
            for y in 17..=h {
                put(w, x + dx, y, z + dz, if y == h { roof } else { wood });
            }
        }
    }
    object(w, [x, 14, z + 3 * side], 19, if side > 0 { 0 } else { 1 });
    object(w, [x + 2, 14, z - 1], 18, 0);
    object(
        w,
        [x - 2, 14, z - side * 2],
        16,
        if side > 0 { 0 } else { 1 },
    );
    object(w, [x - 2, 14, z], 17, if side > 0 { 0 } else { 1 });
    put(w, x, 14, z - 2 * side, 9);
    put(w, x, 16, z, 75);
    // Covered street counter. Work remains reachable with the door closed.
    for dx in -3..=3 {
        for dz in 4..=5 {
            put(w, x + dx, 17, z + dz * side, 87);
        }
    }
    for dx in [-3, 3] {
        for y in 14..17 {
            put(w, x + dx, y, z + 5 * side, 5);
        }
    }
    let job = [x + 2, 14, z + 5 * side];
    let id = [47, 48, 49, 95, 96, 95, 96, 47][n];
    put(w, job[0], 14, job[2], id);
    w.job_sites.push((job, id));
    put(w, x - 2, 14, z + 5 * side, 84);
    put(w, x - 2, 15, z + 5 * side, if n % 2 == 0 { 75 } else { 76 });
}
fn orchard(w: &mut World, x: i32, z: i32) {
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            let (a, b) = (x + dx, z + dz);
            if dx.abs() == 3 || dz.abs() == 3 {
                put(w, a, 13, b, 84);
                continue;
            }
            if dx == 0 {
                put(w, a, 13, b, 23);
                continue;
            }
            w.set(a, 13, b, 60);
            w.life.crops.push(crate::world_life::Crop {
                p: [a, 14, b],
                kind: (dz + 3).rem_euclid(3) as u8,
                stage: if dx > 0 { 7 } else { 4 },
                growth: 0.,
            });
            w.set(a, 14, b, 61);
        }
    }
}
pub(crate) fn landscape(w: &mut World, style: u8) {
    let seed = w.seed;
    for z in 0..Z {
        for x in 0..X {
            let dx = x - 96;
            let dz = z - 96;
            let plaza = dx.abs() <= 31 && dz.abs() <= 26;
            if style == 3 && !plaza {
                continue;
            }
            let r = ((x as u64 * 74591) ^ (z as u64 * 7919) ^ seed).wrapping_mul(0x9e3779b9);
            let mut h = 13;
            if !plaza {
                let wave = ((x as f32 + seed as f32 % 67.) * 0.061).sin()
                    + (z as f32 * 0.049).cos()
                    + ((x + z) as f32 * 0.034).sin();
                h = if style == 4 {
                    11 + ((wave + 1.0).max(0.) * 2.1).floor() as i32 * 3
                } else {
                    (14. + wave * 2.8 - ((x - 133) as f32 * 0.15).clamp(0., 14.)).max(7.) as i32
                };
            }
            for y in 1..Y {
                let id = if y > h {
                    if style == 5 && y <= 11 {
                        23
                    } else {
                        0
                    }
                } else if y == h {
                    if plaza {
                        if style == 4 {
                            4
                        } else {
                            1
                        }
                    } else if style == 4 {
                        if y > 19 {
                            80
                        } else {
                            79
                        }
                    } else if y <= 12 {
                        4
                    } else {
                        1
                    }
                } else if y + 3 > h && style != 4 {
                    2
                } else if (r ^ (y as u64 * 31337)) % 277 == 1 {
                    94
                } else if y < 7 {
                    93
                } else if style == 4 {
                    [79, 79, 80, 92, 79, 93][(y / 2 % 6) as usize]
                } else if style == 5 && h <= 12 {
                    89
                } else {
                    3
                };
                put(w, x, y, z, id);
            }
        }
    }
    if style == 5 {
        for z in (6..Z - 6).step_by(8) {
            for x in (5..132).step_by(7) {
                let a = x + (x * z % 4);
                let h = w.top(a, z);
                if (a - 96).abs() < 35 && (z - 96).abs() < 30
                    || w.get(a, h, z) != 1
                    || (x + z) % 5 == 0
                {
                    continue;
                }
                for dy in 1..=7 {
                    put(w, a, h + dy, z, 90);
                }
                for dy in 3..=8 {
                    let rad = if dy == 8 {
                        0
                    } else if dy > 5 {
                        1
                    } else {
                        2
                    };
                    for dx in -rad..=rad {
                        for dz in -rad..=rad {
                            if (dx == 0 && dz == 0 && dy < 8) || dx * dx + dz * dz > rad * rad + 1 {
                                continue;
                            }
                            put(w, a + dx, h + dy, z + dz, 6);
                        }
                    }
                }
            }
        }
        // Pier and navigation beacons
        for x in 121..=182 {
            for z in 94..=98 {
                put(w, x, 13, z, 91);
                for y in 14..=27 {
                    put(w, x, y, z, 0);
                }
            }
            if x % 9 == 0 {
                for z in [94, 98] {
                    for y in 8..=14 {
                        put(w, x, y, z, 90);
                    }
                    put(w, x, 15, z, 76);
                }
            }
        }
    }
    if style == 4 {
        for x in [66, 126] {
            for z in [77, 116] {
                for y in 14..=26 {
                    for dx in -1..=1 {
                        for dz in -1..=1 {
                            put(
                                w,
                                x + dx,
                                y,
                                z + dz,
                                if y == 18 {
                                    94
                                } else if y % 4 == 0 {
                                    80
                                } else {
                                    79
                                },
                            );
                        }
                    }
                }
                put(w, x, 27, z, 75);
            }
        }
    }
}
pub fn generate(w: &mut World, style: u8) {
    w.objects.clear();
    w.job_sites.clear();
    w.actors.clear();
    w.game_time = 110.;
    landscape(w, style);
    w.player = [96.5, 14., 107.5, 0., -0.045];
    w.spawn = [96.5, 14., 107.5];
    w.enable_economy();
    w.enable_life();
    for x in 66..=126 {
        for z in 72..=120 {
            if (x - 96i32).abs() <= 2
                || (z - 96i32).abs() <= 2
                || ((x - 96i32).abs() <= 18 && (z - 96i32).abs() <= 8)
            {
                put(w, x, 13, z, if (x + z) % 9 == 0 { 85 } else { 86 });
            }
        }
    }
    for x in 93..=99 {
        for z in 93..=99 {
            let edge = (x - 96i32).abs().max((z - 96i32).abs());
            if edge <= 2 {
                put(w, x, 13, z, if edge == 2 { 88 } else { 23 });
            }
            if edge == 2 {
                put(w, x, 14, z, 85);
            }
        }
    }
    for y in 13..=16 {
        put(w, 96, y, 96, 77);
    }
    put(w, 96, 17, 96, 75);
    let mut residents = vec![];
    for side in [1, -1] {
        for x in [78, 90, 102, 114] {
            let n = residents.len();
            if style != 3 && (x == 78 || x == 114 || side < 0) {
                continue;
            }
            let z = 96 - 13 * side;
            cottage(w, x, z, side, n, style);
            residents.push(([x + 1, 14, z + 5 * side], side));
        }
    }
    if style == 3 {
        orchard(w, 72, 96);
        orchard(w, 120, 96);
        for x in [68, 124] {
            for z in [87, 105] {
                for y in 14..=18 {
                    put(w, x, y, z, 5);
                }
                for dx in -2..=2 {
                    for dz in -2..=2 {
                        for y in 17..=20 {
                            if (dx != 0 || dz != 0 || y > 18)
                                && dx * dx + dz * dz <= if y >= 20 { 2 } else { 6 }
                            {
                                put(w, x + dx, y, z + dz, 6);
                            }
                        }
                    }
                }
            }
        }
    }
    for x in [86, 106] {
        for z in [93, 99] {
            for y in 14..=16 {
                put(w, x, y, z, 90);
            }
            put(w, x, 17, z, if x == 86 { 75 } else { 76 });
        }
    }
    // Public supply chest and workbench
    object(w, [94, 14, 103], 16, 0);
    put(w, 93, 14, 103, 9);
    w.enable_containers().expect("generated containers");
    if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&[94, 14, 103]) {
        for (i, (id, count)) in [
            (176, 1),
            (14, 15),
            (15, 32),
            (29, 18),
            (172, 2),
            (173, 2),
            (174, 2),
            (175, 2),
            (171, 3),
            (88, 8),
            (75, 6),
            (86, 1),
            (66, 8),
            (12, 12),
            (81, 3),
        ]
        .into_iter()
        .enumerate()
        {
            c.slots[i] = Stack { id, count, wear: 0 };
        }
    }
    let templates = crate::actors::initial(w);
    let mut actors = Vec::new();
    for (i, (p, side)) in residents.iter().enumerate() {
        let mut a = templates[6].clone();
        a.pos = [p[0] as f32 + 0.5, 14., p[2] as f32 + 0.5];
        a.yaw = if *side > 0 { std::f32::consts::PI } else { 0. };
        a.phase = i as f32 * 0.6;
        let t = &mut w.economy.traders[i];
        t.identity = (i + 1) as u32;
        t.profession = crate::trading::job_profession(w.job_sites[i].1);
        t.choice = (i % 2) as u8;
        t.job = Some(w.job_sites[i].0);
        actors.push(a);
    }
    let animals = if style == 3 { 9 } else { 12 };
    for i in 0..animals {
        let mut a = templates[8 + i % 3].clone();
        a.pos = [
            if i % 2 == 0 { 82.5 } else { 110.5 },
            14.,
            91.5 + (i / 2) as f32 * 1.85,
        ];
        a.phase = (i as f32 * 0.65) % 6.;
        actors.push(a);
    }
    for i in 0..(24 - actors.len()) {
        let mut a = templates[[0, 4, 7][i % 3]].clone();
        a.health = 0;
        a.respawn = 5. + i as f32;
        actors.push(a);
    }
    w.actors = actors;
    w.job_sites.sort_by_key(|s| s.0);
    w.seed_fluids();
    w.dirty = true;
    println!(
        "DISTRICT_READY style={} residents={} animals={} actors={} objects={}",
        style,
        residents.len(),
        animals,
        w.actors.len(),
        w.objects.len()
    );
}
pub fn paint(p: &mut [u8]) {
    for n in 0..24usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let i = ((288 + n / 16 * 16 + y) * 256 + n % 16 * 16 + x) * 4;
                let noise = (x * 61 ^ y * 47 ^ x * y * 5 ^ n * 91) % 17;
                let mut c = if n >= 22 {
                    crate::content::COLORS[n + 73]
                } else if n < 16 {
                    crate::content::COLORS[n + 79]
                } else {
                    [
                        [0.15, 0.95, 0.63],
                        [0.94, 0.47, 0.14],
                        [0.97, 0.52, 0.38],
                        [0.69, 0.35, 0.14],
                        [0.93, 0.72, 0.34],
                        [0.91, 0.81, 0.53],
                    ][n - 16]
                };
                let mut light = 0.88 + noise as f32 / 105.;
                let a = x.abs_diff(8);
                let b = y.abs_diff(8);
                let mut visible = true;
                match n {
                    22 | 23 => {
                        if y < 3 || y == 14 || x < 2 || x > 13 {
                            light *= 0.55;
                        } else if y == 4 || y == 11 {
                            light *= 1.32;
                        } else if n == 22 && a + b <= 4 {
                            c = [1., 0.86, 0.53];
                        } else if n == 23 && (y == x || a + b == 5) {
                            c = [0.75, 0.85, 0.93];
                        }
                    }
                    0 | 1 | 6 | 7 | 13 => {
                        if y % 5 == 0 || (x + (y / 5 % 2) * 4) % 8 == 0 {
                            light *= 0.69;
                        }
                    }
                    2 | 9 => {
                        if a + b == 5 || a + b == 9 || x == 0 || y == 0 {
                            c = [0.96, 0.78, 0.39]
                        } else if a + b < 5 {
                            light *= 1.26;
                        }
                    }
                    3 => {
                        if y % 4 == 0 || x % 5 == 0 {
                            light *= 0.62;
                        } else if y % 4 == 1 {
                            light *= 1.22;
                        }
                    }
                    4 | 11 => {
                        if (x + y / 6) % 4 == 0 {
                            light *= 0.67;
                        }
                    }
                    5 | 12 => {
                        if y % 4 == 0 || (x + y / 4 * 7) % 16 == 0 {
                            light *= 0.61
                        } else if noise < 4 {
                            light *= 1.12
                        }
                    }
                    8 => {
                        if x / 4 % 2 == 0 {
                            c = [0.97, 0.88, 0.68]
                        }
                    }
                    10 | 14 => {
                        if (x / 3 + y / 2) % 4 == 2 {
                            light *= 0.76;
                        }
                    }
                    15 => {
                        if (x / 2 * 17 + y / 2 * 5) % 13 < 3 {
                            c = [0.12, 0.92, 0.64]
                        }
                    }
                    16 => {
                        visible = a + b <= 7 && a <= 5;
                        if x < 7 {
                            light *= 1.25;
                        } else {
                            light *= 0.73;
                        }
                    }
                    17 => {
                        visible = (5..=13).contains(&y) && a <= if y < 9 { 7 } else { 15 - y };
                        if y > 7 {
                            c = [0.57, 0.3, 0.16];
                        } else if noise < 5 {
                            c = [0.31, 0.75, 0.18];
                        }
                    }
                    18 => {
                        visible = a * a + 2 * b * b <= 44;
                        if a + b >= 5 {
                            c = [0.83, 0.52, 0.21];
                        } else if noise < 4 {
                            light *= 0.43;
                        }
                    }
                    19 | 20 => {
                        visible = a * a + 2 * b * b <= 43;
                        if n == 19 && a < 2 {
                            c = [0.89, 0.76, 0.48]
                        } else if n == 20 && (x + y / 3) % 4 == 0 {
                            light *= 0.65;
                        }
                    }
                    _ => {
                        visible = a < 7 && b < 6;
                        if x == 5 || x == 10 {
                            light *= 0.69;
                        }
                        if (x + y == 16 || x == y) && a < 3 {
                            c = [0.82, 0.16, 0.08];
                        } else if y == x / 3 + 3 {
                            c = [0.18, 0.55, 0.71];
                        }
                    }
                }
                for k in 0..3 {
                    p[i + k] = (255. * c[k] * light).clamp(0., 255.) as u8;
                }
                p[i + 3] = if visible { 255 } else { 0 };
            }
        }
    }
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::storage::{active, slot_path, switch};
    use std::fs;
    let data = dir.join("districts");
    fs::create_dir_all(&data)?;
    let old = fs::read("/seed/actual-v22.bin")?;
    let file = slot_path(&data, 0);
    fs::write(&file, &old)?;
    let mut w = World::load(&file)?;
    assert_eq!(w.loaded_version, 22);
    let original = crate::world::checksum(&w.blocks);
    w.gear.xp = 35;
    let mut v = switch(&data, 0, &mut w, 9)?;
    assert_eq!(active(&data)?, 9);
    assert_eq!(fs::read(file.with_extension("v22-backup.bin"))?, old);
    assert_eq!(v.gear.xp, 35);
    assert_eq!(v.actors.len(), 24);
    assert_eq!(v.objects.len(), 33);
    assert_eq!(v.life.crops.len(), 40);
    assert_eq!(v.actors.iter().filter(|a| a.kind == 2).count(), 8);
    assert_eq!(v.job_sites.len(), 8);
    for i in 0..8 {
        assert!(v.job_valid(&v.economy.traders[i]));
        assert!(v.work_target(i, v.actors[i].pos).is_some());
    }
    for i in [3usize, 4] {
        let a = &v.actors[i];
        let o = crate::trading::offers(&v.economy.traders[i]).unwrap()[0];
        v.player = [
            a.pos[0],
            a.pos[1],
            a.pos[2] + if i == 3 { 2. } else { -2. },
            0.,
            0.,
        ];
        v.bag.slots.fill(Stack::default());
        v.bag.slots[0] = Stack {
            id: o.input,
            count: o.cost,
            wear: 0,
        };
        v.sync_bag();
        v.economy_trade(i, 0).unwrap();
        assert_eq!(v.bag.total(39), 1);
    }
    let ci = v.object_at([94, 14, 103]).unwrap();
    assert_eq!(v.container_slots(ci).unwrap()[0].id, 176);
    let di = v.object_at([78, 14, 86]).unwrap();
    v.toggle_door(di).unwrap();
    let mut seen = std::collections::HashSet::new();
    for a in &v.actors {
        if a.health > 0 {
            assert!(!crate::actors::solid(&v, a.pos, a.radius(), a.height()));
            assert!(seen.insert(a.pos.map(|x| x as i32)));
        }
    }
    v.player = [79.5, 14., 90.5, 0., 0.];
    v.bag.slots.fill(Stack::default());
    v.bag.slots[0] = Stack {
        id: 14,
        count: 15,
        wear: 0,
    };
    v.sync_bag();
    v.economy_trade(0, 0).unwrap();
    assert_eq!(v.bag.total(39), 1);
    v.player = [96.5, 14., 107.5, 0., 0.];
    v.creative = false;
    for _ in 0..80 {
        v.tick_actors(0.05);
        v.tick_economy(0.05);
    }
    v.game_time = 370.;
    v.prepare_hostile_spawns();
    assert!(v
        .actors
        .iter()
        .any(|a| a.health > 0 && matches!(a.kind, 0 | 1 | 3)));
    v.combat.shot[23] = 1.25;
    v.save(&slot_path(&data, 9))?;
    let mut v = World::load(&slot_path(&data, 9))?;
    assert_eq!(v.combat.shot[23], 1.25);
    assert_eq!(v.actors.len(), 24);
    assert!(v.economy.traders[0].xp > 0);
    assert_eq!(v.life.crops.len(), 40);
    assert_eq!(v.container_slots(ci).unwrap()[0].id, 176);
    println!("V028_V22_BACKUP_24_ACTORS_EIGHT_JOBS_FARM_TRADE_CHEST_PASS");
    let mut mesa = switch(&data, 9, &mut v, 12)?;
    assert_eq!(mesa.get(66, 18, 77), 94);
    assert_eq!(mesa.bag.total(39), 1);
    let mut coast = switch(&data, 12, &mut mesa, 15)?;
    assert_eq!(coast.get(182, 13, 96), 91);
    assert!(coast.blocks.iter().filter(|&&b| b == 90).count() > 500);
    let mut back = switch(&data, 15, &mut coast, 9)?;
    assert_eq!(back.actors, v.actors);
    assert_eq!(back.gear.xp, 35);
    assert!(switch(&data, 9, &mut back, 1).is_err());
    let mut w = switch(&data, 9, &mut back, 0)?;
    assert_eq!(original, crate::world::checksum(&w.blocks));
    assert_eq!(w.bag.total(39), 1);
    println!("V028_ALL_DISTRICTS_REOPEN_AND_SLOT_ISOLATION_PASS");
    w = crate::v010::arena();
    w.creative = false;
    w.set(63, 10, 60, 9);
    for i in 90..111 {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        let mut j = 0;
        let r = &crate::content::RECIPES[i];
        for &(id, n) in r.cost {
            for _ in 0..n {
                w.grid.cells[j] = crate::gear::full(id as u16);
                j += 1;
            }
        }
        assert_eq!(w.grid.recipe(3), Some(i));
        w.grid_craft(true).unwrap();
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n);
            assert_ne!(crate::bag::name(id as u16), "UNKNOWN");
        }
    }
    for id in (155..=170).chain(177..=178) {
        w.bag.slots[0] = crate::gear::full(id);
        w.bag.hotbar = 0;
        w.sync_bag();
        w.place([60, 10, 57]).unwrap();
        assert_eq!(
            w.get(60, 10, 57),
            (id - if id >= 177 { 82 } else { 76 }) as u8
        );
        w.set(60, 10, 57, 0);
    }
    for id in 172..=175 {
        assert!(crate::survival::food_profile(id).is_some());
    }
    println!("V028_BLOCK18_CRAFT21_FOOD4_PASS");
    Ok(())
}
pub fn scene(w: &mut World, slot: &mut u8, s: &mut crate::settings::Settings, n: &str) {
    *slot = match n {
        "mesa" => 12,
        "coast" => 15,
        _ => 9,
    };
    *w = crate::realms::generate(*slot);
    s.rain = false;
    s.weather_mode = 1;
    s.third_person = false;
    w.player = match n {
        "market" => [90.5, 14., 92.5, 0., -0.05],
        "farm" => [72.5, 15., 102.5, 0., -0.38],
        "dusk" => {
            w.game_time = 360.;
            [96.5, 17., 105.5, 0., -0.3]
        }
        "mesa" => [73.5, 14., 85.5, -0.72, 0.17],
        "coast" => [155.5, 14., 96.5, 1.57, -0.08],
        "square" => [96.5, 20., 112., 0., -0.38],
        _ => w.player,
    };
    println!("V028_CAPTURE {}", n);
}
