//! A single finite surface, with one voxel store and one save. Roads cross chunk boundaries.
use crate::{
    actors::Actor,
    bag::Stack,
    container_world::Contents,
    village::{cottage, object, put},
    world::{World, X, Y, Z},
};
pub const HOME: [i32; 3] = [190, 14, 205];
pub fn region(x: i32, z: i32) -> &'static str {
    if x >= 384 || z >= 384 {
        return crate::highlands::region(x, z);
    }
    if z < 135 {
        "RIVER WILDS"
    } else if z >= 256 {
        if x < 192 {
            "RED MESA"
        } else {
            "PINE COAST"
        }
    } else if x < 144 {
        "WILLOW VALE"
    } else if x >= 240 {
        "SUNMEADOW"
    } else {
        "SURFACE"
    }
}
fn flat(w: &mut World, x: i32, z: i32, id: u8) {
    for y in 11..Y {
        put(
            w,
            x,
            y,
            z,
            if y < 13 {
                2
            } else if y == 13 {
                id
            } else {
                0
            },
        );
    }
}
fn lamp(w: &mut World, x: i32, z: i32) {
    for y in 14..=16 {
        put(w, x, y, z, if y == 16 { 75 } else { 108 })
    }
}
fn recruit(w: &mut World, mut a: Actor, job: Option<[i32; 3]>) {
    let i = w.actors.len();
    if let Some(p) = job {
        let prof = crate::trading::job_profession(w.get(p[0], p[1], p[2]));
        let t = &mut w.economy.traders[i];
        t.identity = i as u32 + 1;
        t.job = Some(p);
        t.profession = prof;
        a.yaw = std::f32::consts::PI;
    }
    w.actors.push(a)
}
fn cabin(w: &mut World, base: &Actor, x: i32, z: i32, n: usize, style: u8, staff: bool) {
    cottage(w, x, z, 1, n, style);
    if staff {
        let mut a = base.clone();
        a.pos = [x as f32 + 1.5, 14., z as f32 + 5.5];
        recruit(w, a, Some([x + 2, 14, z + 5]));
    }
}
fn farm(w: &mut World) {
    let mut f = w.clone();
    f.blocks.fill(0);
    f.life = Default::default();
    f.containers = Default::default();
    f.economy = Default::default();
    f.actors.clear();
    f.objects.clear();
    f.job_sites.clear();
    f.lights.clear();
    // Use the same settlement plan as standalone Sunmeadow, with a local flat foundation.
    for z in 70..=122 {
        for x in 65..=127 {
            put(&mut f, x, 13, z, 1);
        }
    }
    crate::homestead::layout(&mut f);
    let shift = |[x, y, z]: [i32; 3]| [x + 192, y, z + 80];
    for z in 70..=122 {
        for x in 65..=127 {
            for y in 13..=23 {
                put(w, x + 192, y, z + 80, f.get(x, y, z));
            }
        }
    }
    for mut o in f.objects {
        o.p = shift(o.p);
        w.objects.push(o);
    }
    for (p, c) in f.containers.entries {
        w.containers.entries.insert(shift(p), c);
    }
    for mut c in f.life.crops {
        c.p = shift(c.p);
        w.life.crops.push(c);
    }
    for mut s in f.life.soils {
        s.p = shift(s.p);
        w.life.soils.push(s);
    }
    for (p, b) in f.job_sites {
        w.job_sites.push((shift(p), b));
    }
    for (i, mut a) in f.actors.into_iter().enumerate() {
        a.pos[0] += 192.;
        a.pos[2] += 80.;
        recruit(w, a, f.economy.traders[i].job.map(shift));
    }
}
pub fn generate(w: &mut World) {
    crate::wilds::generate(w);
    let trader = w.actors[1].clone();
    let beetle = w.actors[11].clone();
    let mut deer = w.actors[3].clone();
    let job = w.economy.traders[1].job;
    w.actors.clear();
    w.economy = Default::default();
    w.enable_economy();
    recruit(w, trader.clone(), job);
    recruit(w, beetle, None);
    // Keep the original bridge and cavern in the north; taper the southern foothills to the roads.
    for z in 123..384 {
        for x in 0..384 {
            let r = (x as u64 * 73856093 ^ z as u64 * 19349663 ^ w.seed).wrapping_mul(0x9e3779b9);
            let wave = (x as f32 * 0.076).sin() * 3.8
                + (z as f32 * 0.115).cos() * 2.6
                + ((x + z) as f32 * 0.06).sin() * 2.;
            let border =
                252 + (9. * (x as f32 * 0.038).sin() + 6. * (x as f32 * 0.076).cos()) as i32;
            let mesa = z > border && x < 185 + (wave * 2.) as i32;
            let coast = z > border - 3 && x > 206 + (wave * 2.) as i32;
            let sea = coast
                && (z > 330 + (x as f32 * 0.085).sin().mul_add(7., 0.) as i32
                    || x > 336 + (7. * (z as f32 * 0.061).cos()) as i32);
            let mut h = if sea {
                8 + (r % 3) as i32
            } else if mesa {
                13 + (wave.max(0.) as i32 / 2) * 3
            } else {
                14 + (wave * 0.74) as i32
            };
            let lane = if x >= 93 && x <= 291 {
                (z - 208).abs().min((z - 304).abs())
            } else {
                50
            }
            .min(if z <= 308 { (x - 96).abs() } else { 50 })
            .min(if (183..=308).contains(&z) {
                (x - 288).abs()
            } else {
                50
            });
            let town = [(96, 208), (192, 208), (96, 304), (288, 304), (288, 176)]
                .iter()
                .any(|&(a, b)| {
                    (x - a).abs() <= if b == 176 { 33 } else { 24 }
                        && (z - b).abs() <= if b == 176 { 28 } else { 20 }
                });
            if town || lane < 4 {
                h = 13;
            } else if lane < 14 {
                h = 13 + (h - 13) * (lane - 3) / 11;
            }
            let top = if sea {
                4
            } else if mesa {
                if h > 17 {
                    80
                } else {
                    79
                }
            } else if coast && h <= 12 {
                4
            } else {
                1
            };
            put(w, x, 0, z, 3);
            for y in 1..if z < 140 { Y } else { h.max(11) + 1 } {
                let b = if y > h {
                    if sea && y <= 11 {
                        23
                    } else {
                        0
                    }
                } else if y == h {
                    top
                } else if y < 7 {
                    if r % 199 == y as u64 {
                        64
                    } else {
                        3
                    }
                } else if mesa {
                    [79, 80, 92, 79][(y / 2 % 4) as usize]
                } else if y + 3 > h {
                    2
                } else if r % 89 == y as u64 {
                    13
                } else {
                    3
                };
                put(w, x, y, z, b);
            }
            if !town
                && lane > 5
                && top == 1
                && x > 3
                && z > 3
                && x < X - 4
                && z < Z - 4
                && r % 31 == 0
            {
                put(w, x, h + 1, z, if r % 2 == 0 { 21 } else { 22 });
            }
        }
    }
    // Tree crowns are placed after the terrain pass.
    for z in (143..376).step_by(7) {
        for x in (8..375).step_by(7) {
            let r = (x * 191 + z * 67 + (w.seed % 41) as i32) % 13;
            let a = x + ((x * 17 ^ z * 13) % 7);
            let b = z + ((x * 37 ^ z * 29) % 7);
            let h = w.top(a, b);
            if r > if b > 259 && a > 210 { 8 } else { 3 }
                || w.get(a, h, b) != 1
                || [96, 192, 288].iter().any(|s| (a - s).abs() < 5)
                || [208, 304].iter().any(|s| (b - s).abs() < 5)
                || (a - 288).abs() < 37 && (b - 176).abs() < 32
                || [(96, 208), (192, 208), (96, 304), (288, 304)]
                    .iter()
                    .any(|&(x, z)| (a - x).abs() < 24 && (b - z).abs() < 22)
            {
                continue;
            }
            for y in 1..=5 {
                put(w, a, h + y, b, 5);
            }
            for j in 3..=7 {
                let radius = if j <= 5 { 2 } else { 1 };
                for dx in -radius..=radius {
                    for dz in -radius..=radius {
                        if dx * dx + dz * dz <= radius * radius + 1
                            && w.get(a + dx, h + j, b + dz) == 0
                        {
                            put(w, a + dx, h + j, b + dz, 6);
                        }
                    }
                }
            }
        }
    }
    // Continuous main loop plus the river spur.
    for z in 102..=305 {
        for x in 95..=97 {
            flat(w, x, z, 86);
        }
    }
    for z in 185..=305 {
        for x in 287..=289 {
            flat(w, x, z, 107);
        }
    }
    for z in [208, 304] {
        for x in 95..=289 {
            for dz in -1..=1 {
                flat(w, x, z + dz, if z == 208 { 85 } else { 86 });
            }
        }
    }
    for z in (120..=300).step_by(16) {
        lamp(w, 99, z);
        if z >= 216 {
            lamp(w, 291, z);
        }
    }
    for x in (112..=276).step_by(16) {
        if x != 192 {
            lamp(w, x, 211);
        }
        lamp(w, x, 307);
    }
    for (x, z, n, style, staff) in [
        (85, 197, 0, 3, true),
        (107, 197, 1, 3, true),
        (85, 217, 2, 3, false),
        (107, 217, 3, 3, false),
        (85, 293, 3, 4, true),
        (107, 293, 4, 4, false),
        (277, 293, 5, 5, true),
        (299, 293, 6, 5, false),
    ] {
        cabin(w, &trader, x, z, n, style, staff);
    }
    for (x, z) in [(96, 208), (96, 304), (288, 304), (192, 208)] {
        for i in -3i32..=3 {
            for j in -3i32..=3 {
                if i.abs() + j.abs() <= 4 {
                    put(
                        w,
                        x + i,
                        13,
                        z + j,
                        if i == 0 || j == 0 { 114 } else { 111 },
                    );
                }
            }
        }
    }
    // A timber pier and a mesa lookout.
    for z in 308..=355 {
        for x in 287..=289 {
            flat(w, x, z, 108);
        }
        if z % 7 == 0 {
            lamp(w, 287, z);
        }
    }
    for i in 0..5 {
        for x in 84 + i..=92 - i {
            for z in 311 + i..=319 - i {
                put(w, x, 14 + i, z, if i % 2 == 0 { 112 } else { 92 });
            }
        }
    }
    farm(w);
    object(w, HOME, 16, 0);
    put(w, 189, 14, 205, 9);
    object(w, [188, 14, 205], 17, 0);
    for x in [189, 195] {
        for y in 14..=18 {
            put(w, x, y, 201, if y % 2 == 0 { 112 } else { 111 });
        }
    }
    for x in 188..=196 {
        put(w, x, 19, 201, if x == 192 { 75 } else { 114 });
    }
    for x in 190..=194 {
        put(w, x, 18, 201, 113);
    }
    w.enable_containers().unwrap();
    if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&HOME) {
        for (i, (id, count)) in [
            (176, 1),
            (218, 12),
            (219, 10),
            (220, 4),
            (221, 4),
            (214, 16),
            (215, 16),
            (216, 16),
            (217, 16),
            (5, 8),
            (15, 16),
            (29, 12),
            (66, 16),
            (8, 16),
            (37, 10),
            (51, 8),
            (12, 8),
            (197, 4),
            (198, 4),
            (6, 12),
            (191, 1),
            (196, 1),
            (84, 4),
            (75, 6),
            (88, 6),
            (187, 6),
            (14, 8),
        ]
        .into_iter()
        .enumerate()
        {
            c.slots[i] = Stack {
                count,
                ..crate::gear::full(id)
            };
        }
    }
    deer.kind = 10;
    deer.health = deer.max_health();
    deer.yaw = std::f32::consts::PI;
    for x in [191.5, 193.5] {
        deer.pos = [x, 14., 199.5];
        w.actors.push(deer.clone());
    }
    let mut hostile = crate::actors::initial(w)[7].clone();
    hostile.health = 0;
    hostile.respawn = 8.;
    w.actors.push(hostile);
    crate::settlers::layout(w);
    w.enable_containers().unwrap();
    crate::settlers::supply(w);
    crate::highlands::expand(w, true).expect("new highlands");
    crate::greenway::finish(w);
    w.spawn = [192.5, 14., 208.5];
    w.player = [192.5, 14., 208.5, 0., -0.14];
    w.job_sites.sort_by_key(|s| s.0);
    w.visual_edits.clear();
    w.seed_fluids();
    w.dirty = true;
    println!(
        "CROSSROADS_READY actors={} fields={} objects={}",
        w.actors.len(),
        w.life.crops.len(),
        w.objects.len()
    );
}
pub fn scene(w: &mut World, slot: &mut u8, s: &mut crate::settings::Settings, n: &str) {
    *slot = 24;
    *w = crate::realms::generate(24);
    s.rain = false;
    s.weather_mode = 1;
    s.third_person = false;
    w.player = match n {
        "stag" => [192.5, 14., 202.4, 0., -0.28],
        "coast" => [288.5, 16., 322.5, 3.14, -0.23],
        "mesa" => [96.5, 17., 306., -1., -0.35],
        "farm" => [288.5, 19., 191.5, 0., -0.46],
        "vale" => [96.5, 17., 207., 0., -0.28],
        "river" => [115.5, 15., 96.5, 1.57, -0.18],
        _ => w.player,
    };
    w.bag.slots.fill(Stack::default());
    w.bag.hotbar = 0;
    for (i, id) in [176, 219, 218, 214, 215, 216, 217, 220, 221]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = crate::gear::full(id);
    }
    if n != "map" {
        w.bag.hotbar = 1;
    }
    w.sync_bag();
    if n == "vale" || n == "mesa" || n == "coast" || n == "farm" {
        let i = match n {
            "vale" => 0,
            "mesa" => 1,
            "farm" => 2,
            _ => 3,
        };
        let x = 206 + i * 7;
        w.player = [x as f32 + 0.5, 14., 205.5, 0., 0.];
        w.creative = true;
        w.bag.hotbar = 2;
        w.sync_bag();
        crate::settlers::build(w, [x, 14, 203]).unwrap();
        w.player = [x as f32 + 3.6, 16., 209.8, -0.39, -0.24];
    }
    println!("CROSSROADS_CAPTURE {}", n);
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::storage::{active, slot_path, switch};
    use std::fs;
    crate::addons::test(dir);
    let data = dir.join("roads");
    fs::create_dir_all(&data)?;
    let old = fs::read("/seed/actual-v25.bin")?;
    let file = slot_path(&data, 21);
    fs::write(&file, &old)?;
    let mut src = World::load(&file)?;
    assert_eq!(src.loaded_version, 25);
    let sum = crate::world::checksum(&src.blocks);
    let mut w = switch(&data, 21, &mut src, 24)?;
    assert_eq!(fs::read(file.with_extension("v25-backup.bin"))?, old);
    assert_eq!(active(&data)?, 24);
    assert_eq!(w.actors.len(), 25);
    assert_eq!(w.life.crops.len(), 96);
    for i in 0..3 {
        assert_eq!(crate::realms::target(i, 10), Some(i + 24));
        assert_eq!(crate::realms::cursor(i + 24), 10);
    }
    for (i, a) in w.actors.iter().enumerate() {
        if a.health > 0 {
            assert!(
                !crate::actors::solid(&w, a.pos, a.radius(), a.height()),
                "spawn {} {:?}",
                i,
                a.pos
            );
        }
        if a.kind == 2 {
            assert!(w.job_valid(&w.economy.traders[i]), "job {}", i);
        }
    }
    assert_eq!(
        w.container_slots(w.object_at(HOME).unwrap()).unwrap()[0].id,
        176
    );
    let mut regions = std::collections::BTreeSet::new();
    let mut samples = 0;
    let mut pos: [i32; 2] = [192, 208];
    for end in [
        [96, 208],
        [96, 102],
        [96, 304],
        [288, 304],
        [288, 188],
        [288, 208],
        [192, 208],
    ] {
        let len = (end[0] - pos[0] as i32).abs() + (end[1] - pos[1] as i32).abs();
        for step in 0..=len * 8 {
            let f = step as f32 / (len * 8) as f32;
            let x = pos[0] as f32 + 0.5 + (end[0] - pos[0]) as f32 * f;
            let z = pos[1] as f32 + 0.5 + (end[1] - pos[1]) as f32 * f;
            assert!(
                !w.blocked([x, 14., z]) && w.blocked([x, 13.94, z]),
                "road {x} {z}"
            );
            regions.insert(region(x as i32, z as i32));
            w.player[0] = x;
            w.player[2] = z;
            samples += 1;
            if step % 32 == 0 {
                w.tick_actors(0.04);
            }
        }
        pos = end;
    }
    assert_eq!(regions.len(), 6);
    println!("V032_ROAD6_PASS samples={} regions={:?}", samples, regions);
    w.creative = false;
    w.bag.hotbar = 0;
    w.bag.slots.fill(Default::default());
    let i = w.actors.iter().position(|a| a.kind == 10).unwrap();
    w.actors[i].pos = [191.5, 14., 199.5];
    w.actors[i + 1].pos = [193.5, 14., 199.5];
    w.player = [192.5, 14., 201.5, 0., -0.25];
    w.tend(i).unwrap();
    assert_eq!(w.bag.active().id, crate::addons::active().herd.gift);
    assert!(w.tend(i).is_err());
    for _ in 0..90 {
        w.tick_herd();
    }
    w.bag.slots[0] = Stack {
        count: 2,
        ..crate::gear::full(crate::addons::active().herd.lure)
    };
    w.sync_bag();
    w.tend(i).unwrap();
    assert_eq!(w.actors.last().unwrap().young, 120);
    w.bag.slots[0] = crate::gear::full(214);
    w.sync_bag();
    w.place([194, 14, 205]).unwrap();
    w.bag.slots[1] = crate::gear::full(221);
    w.sync_bag();
    let mut back = switch(&data, 24, &mut w, 21)?;
    assert_eq!(crate::world::checksum(&back.blocks), sum);
    assert_eq!(back.bag.total(221), 1);
    let mut re = switch(&data, 21, &mut back, 24)?;
    assert_eq!(re.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(re.get(194, 14, 205), 111);
    assert_eq!(re.actors, w.actors);
    assert_eq!(re.containers, w.containers);
    assert!(switch(&data, 24, &mut re, 25).is_err());
    assert_eq!(active(&data)?, 24);
    for n in [3, 6] {
        let mut other = switch(&data, 24, &mut re, n)?;
        assert_eq!(other.bag.total(221), 1);
        re = switch(&data, n, &mut other, 24)?;
        assert_eq!(re.get(194, 14, 205), 111);
    }
    println!("V032_HERD_V25_BACKUP_ROUNDTRIP_EMBER_FROST_PASS");
    Ok(())
}
