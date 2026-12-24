//! River Wilds. A single active district, independent deterministic seeds.
use crate::{
    bag::Stack,
    container_world::Contents,
    village::{cottage, object, put},
    world::{World, X, Z},
};
fn hash(x: i32, z: i32, seed: u64) -> u32 {
    let a = seed ^ (x as u64).wrapping_mul(2654435761) ^ (z as u64).wrapping_mul(0x85ebca6b);
    let b = (a ^ (a >> 13)).wrapping_mul(0xff51afd7ed558ccd);
    (b ^ (b >> 32)) as u32
}
pub fn generate(w: &mut World) {
    w.objects.clear();
    w.job_sites.clear();
    w.actors.clear();
    w.blocks.fill(0);
    w.enable_economy();
    w.enable_life();
    w.game_time = 105.;
    let phase = (w.seed % 17) as f32;
    let mut trees = vec![];
    let joined = crate::highlands::applies(w.seed);
    for z in 0..if joined { 128 } else { Z } {
        let v = z as f32;
        let bend = ((z - 96).abs() as f32 / 52.).min(1.);
        let river = 127 + ((v * 0.045 + phase).sin() * 17. * bend) as i32;
        for x in 0..X {
            let u = x as f32;
            let d = (x - river).abs();
            let n = hash(x, z, w.seed);
            let dist = ((x - 96).abs().max((z - 96).abs()) - 22).max(0) as f32;
            let rise = ((u * 0.078 + phase).cos() * 3.
                + (v * 0.115).sin() * 2.
                + (u * 0.035 + v * 0.02).sin() * 6.
                + 7.)
                * (dist / 26.).min(1.);
            let mut h = 13 + (rise * ((d - 9).max(0) as f32 / 14.).min(1.)) as i32;
            if d <= 7 {
                h = 8 + d * 5 / 7;
            }
            if (76..=118).contains(&x) && (72..=120).contains(&z)
                || (117..=145).contains(&x) && (92..=100).contains(&z) && d > 7
            {
                h = 13;
            }
            let hill = (146..=210).contains(&x) && (69..=118).contains(&z);
            if hill {
                h = h.max(19 + ((x - 146).min(210 - x).min((z - 69).min(118 - z))).clamp(0, 9));
            }
            if x > 210 && x <= 240 && (z - 96).abs() <= 5 {
                h = h.min(13 + (x - 217).max(0));
            }
            for y in 0..=h {
                let id = if y <= 1 {
                    3
                } else if y == h {
                    if d <= 7 {
                        4
                    } else if hill {
                        99
                    } else {
                        1
                    }
                } else if y >= h - 2 {
                    2
                } else if (n + y as u32) % 59 == 0 {
                    13
                } else {
                    98
                };
                put(w, x, y, z, id);
            }
            for y in h + 1..=12 {
                put(w, x, y, z, 23);
            }
            if d > 9
                && dist > 2.
                && x > 3
                && z > 3
                && x < X - 4
                && z < Z - 4
                && !(x >= 108 && x <= 240 && (z - 96).abs() <= 6)
                && n % 47 == 0
            {
                trees.push((x, h, z, n));
            }
        }
    }
    for (x, h, z, n) in trees {
        let top = h + 4 + (n % 4) as i32;
        for y in top - 2..=top + 1 {
            let r = if y >= top { 1 } else { 2 };
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx * dx + dz * dz <= r * r + 1 && w.get(x + dx, y, z + dz) == 0 {
                        put(w, x + dx, y, z + dz, 6);
                    }
                }
            }
        }
        for y in h + 1..=top {
            put(w, x, y, z, 5);
        }
    }
    // Boardwalk, moorings, lantern arches and approach trail.
    for x in 84..=146 {
        for z in 94..=98 {
            put(
                w,
                x,
                13,
                z,
                if (117..=138).contains(&x) {
                    100
                } else if x % 5 == 0 {
                    101
                } else {
                    102
                },
            );
            if (117..=138).contains(&x) && (z == 94 || z == 98) {
                put(w, x, 14, z, 100);
                if x % 7 == 0 {
                    for y in 8..=16 {
                        put(w, x, y, z, 5);
                    }
                    put(w, x, 17, z, 75);
                }
            }
        }
    }
    // Main gallery, two side chambers, crystal seam and second exit.
    for x in 146..=210 {
        for z in 69..=118 {
            let pocket = (x - 173i32).pow(2) + (z - 82i32).pow(2);
            let side = (x - 188i32).pow(2) + (z - 105i32).pow(2);
            let arch = if pocket < 65 || side < 49 {
                7
            } else if (z - 96).abs() <= 3 {
                6 - (z - 96).abs()
            } else if ((x - 173).abs() <= 2 && z > 81 && z < 96)
                || ((x - 188).abs() <= 2 && z > 96 && z < 106)
            {
                4
            } else {
                0
            };
            if arch == 0 {
                continue;
            }
            for y in 14..14 + arch {
                put(w, x, y, z, 0);
            }
            put(w, x, 13, z, if (x + z) % 7 == 0 { 99 } else { 98 });
            if (x * 7 + z) % 17 == 0 {
                put(w, x, 14 + arch, z, 104);
            }
            if z == 96 && x % 9 == 0 {
                put(w, x, 18, z, 76);
            }
            if z == 96 && x % 8 == 0 {
                for a in [-3, 3] {
                    for y in 14..18 {
                        put(w, x, y, z + a, 100);
                    }
                }
                for a in -3..=3 {
                    put(w, x, 18, z + a, 100);
                }
            }
            if (46..65).contains(&pocket) || (32..49).contains(&side) {
                for y in 14..=14 + (hash(x, z, w.seed) % 4) as i32 {
                    put(w, x, y, z, 104);
                }
            }
        }
    }
    for (i, x) in [87, 98, 109].into_iter().enumerate() {
        cottage(w, x, 85, 1, i, 3);
    }
    let job = w.job_sites[1].0;
    w.job_sites[1].1 = 97;
    put(w, job[0], 14, job[2], 97);
    for x in 91..=94 {
        put(w, x, 14, 89, 103);
    }
    for x in [84, 92, 104, 114] {
        put(w, x, 14, 99, 99);
        put(w, x, 15, 99, 75);
    }
    for p in [[97, 14, 98], [173, 14, 82], [188, 14, 105]] {
        object(w, p, 16, 0);
    }
    put(w, 96, 14, 98, 9);
    w.enable_containers().expect("river containers");
    for (p, items) in [
        (
            [97, 14, 98],
            &[
                (190, 1),
                (191, 1),
                (187, 12),
                (66, 16),
                (39, 4),
                (188, 3),
                (189, 3),
                (192, 3),
                (180, 16),
                (186, 3),
                (15, 6),
                (14, 6),
            ][..],
        ),
        ([173, 14, 82], &[(186, 12), (171, 6), (39, 3)][..]),
        ([188, 14, 105], &[(183, 20), (189, 5), (186, 6)][..]),
    ] {
        if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&p) {
            for (i, &(id, count)) in items.iter().enumerate() {
                c.slots[i] = Stack { id, count, wear: 0 };
            }
        }
    }
    w.spawn = [98.5, 14., 102.5];
    w.player = [98.5, 14., 102.5, 0., -0.17];
    let base = crate::actors::initial(w);
    for i in 0..3 {
        let mut a = base[6].clone();
        let (p, id) = w.job_sites[i];
        a.pos = [p[0] as f32 - 0.5, 14., 90.5];
        a.yaw = std::f32::consts::PI;
        let t = &mut w.economy.traders[i];
        t.identity = (i + 1) as u32;
        t.job = Some(p);
        t.profession = crate::trading::job_profession(id);
        w.actors.push(a);
    }
    for (i, (x, z, kind)) in [
        (101, 96, 7),
        (97, 94, 7),
        (109, 99, 7),
        (115, 92, 7),
        (84, 93, 7),
        (88, 104, 4),
        (90, 106, 5),
        (109, 104, 6),
        (154, 96, 8),
        (165, 95, 8),
        (173, 84, 8),
        (180, 97, 8),
        (188, 103, 8),
        (199, 96, 8),
    ]
    .into_iter()
    .enumerate()
    {
        let mut a = base[8].clone();
        a.kind = kind;
        a.pos = [x as f32 + 0.5, 14., z as f32 + 0.5];
        a.health = a.max_health();
        a.phase = i as f32 * 0.4;
        a.yaw = if kind == 8 { 1.57 } else { 2.8 };
        w.actors.push(a);
    }
    w.seed_fluids();
    w.dirty = true;
}
pub fn paint(p: &mut [u8]) {
    for n in 0..14usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let t = 312 + n;
                let k = ((t / 16 * 16 + y) * 256 + t % 16 * 16 + x) * 4;
                let a = x.abs_diff(8);
                let b = y.abs_diff(8);
                let d = a * a + b * b;
                let r = (x * 71 ^ y * 43 ^ x * y * 5 ^ n * 11) % 13;
                let mut c = if n < 8 {
                    crate::content::COLORS[97 + n]
                } else {
                    [
                        [0.25, 0.85, 0.52],
                        [0.29, 0.75, 0.64],
                        [0.96, 0.57, 0.29],
                        [1., 0.79, 0.28],
                        [0.41, 0.93, 1.],
                        [0.95, 0.75, 0.4],
                    ][n - 8]
                };
                let mut light = 0.84 + r as f32 * 0.019;
                let mut on = true;
                match n {
                    0 | 6 => {
                        if x < 2 || x > 13 || y < 2 || y > 13 || n == 6 && x == y {
                            c = [0.49, 0.28, 0.15]
                        } else if n == 0 && a + b < 5 {
                            c = [0.89, 0.99, 0.71]
                        }
                    }
                    1 | 2 | 5 => {
                        if y % 5 == 0 || (x + 4 * (y / 5)) % 8 == 0 {
                            light *= 0.63;
                        } else if n == 2 && r < 4 {
                            c = [0.53, 0.71, 0.28]
                        }
                    }
                    3 => {
                        if y % 4 == 0 || (x + 7 * (y / 4)) % 16 == 0 {
                            light *= 0.5
                        }
                    }
                    4 => {
                        if a + b == 6 || a + b == 8 {
                            light *= 0.62
                        } else if a + b < 6 {
                            light *= 1.21
                        }
                    }
                    7 => {
                        if a + b * 2 <= 5 || b + a * 2 <= 5 || r == 0 {
                            c = [0.47, 0.94, 1.]
                        }
                    }
                    8 => {
                        on = a == 0 && y >= 5 || a + b < 7 && x != 8 && y < 11;
                        if (x + y) % 4 == 0 {
                            light *= 0.6
                        }
                    }
                    9 => {
                        on = (4..=12).contains(&y) && a <= if y < 7 { 7 } else { 13 - y }
                            || a == 2 && y < 4;
                        if y < 5 {
                            c = [0.96, 0.98, 1.]
                        }
                    }
                    10 | 13 => {
                        on = a * a + 2 * b * b < 45;
                        if a + b > 5 || n == 10 && (x + y) % 4 == 0 {
                            light *= 0.66;
                        } else if n == 13 && r < 3 {
                            c = [0.17, 0.56, 0.31]
                        }
                    }
                    11 => {
                        on = a <= 5 && b <= 5 || a <= 2 && y < 4;
                        if a >= 4 || b >= 4 {
                            c = [0.56, 0.32, 0.18]
                        } else if a + b <= 3 {
                            c = [1., 1., 0.76]
                        }
                    }
                    _ => {
                        on = d < 35 || x == y && x > 9 || x + 1 == y && x > 9;
                        if d >= 21 {
                            c = [0.45, 0.28, 0.15]
                        } else if x < 8 {
                            c = [0.83, 1., 1.]
                        }
                    }
                }
                for j in 0..3 {
                    p[k + j] = (c[j] * light * 255.) as u8;
                }
                p[k + 3] = if on { 255 } else { 0 };
            }
        }
    }
}

pub fn bearing(w: &World) -> (i32, i32) {
    (
        146 - w.player[0].floor() as i32,
        96 - w.player[2].floor() as i32,
    )
}
pub fn scene(w: &mut World, slot: &mut u8, s: &mut crate::settings::Settings, n: &str) {
    *slot = 18;
    *w = crate::realms::generate(18);
    s.rain = false;
    s.weather_mode = 1;
    s.third_person = false;
    w.player = match n {
        "river" => [126.5, 17., 107.5, 0., -0.38],
        "market" => [99.5, 14., 94., 0., -0.21],
        "cave" => [150.5, 14., 96.5, 1.57, -0.22],
        "hare" => [101.5, 14., 99., 0., -0.44],
        "bridge" => [114.5, 14., 96.5, 1.57, -0.11],
        "grotto" => [173.5, 14., 87.5, 0., -0.22],
        _ => w.player,
    };
    w.bag.slots.fill(Stack::default());
    w.bag.hotbar = 0;
    for (i, id) in [190, 191, 187, 188, 189, 192, 186, 179, 183]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = crate::gear::full(id);
    }
    if n == "bridge" {
        w.bag.hotbar = 1;
    }
    w.sync_bag();
    println!("V029_CAPTURE {}", n);
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::storage::{active, slot_path, switch};
    use std::fs;
    let data = dir.join("wilds");
    fs::create_dir_all(&data)?;
    let old = fs::read("/seed/actual-v23.bin")?;
    let file = slot_path(&data, 9);
    fs::write(&file, &old)?;
    let mut before = World::load(&file)?;
    assert_eq!(before.loaded_version, 23);
    let sum = crate::world::checksum(&before.blocks);
    let mut v = switch(&data, 9, &mut before, 18)?;
    assert_eq!(fs::read(file.with_extension("v23-backup.bin"))?, old);
    assert_eq!(active(&data)?, 18);
    for i in 0..3 {
        assert_eq!(crate::realms::target(i, 8), Some(i + 18));
        assert_eq!(crate::realms::cursor(i + 18), 8);
    }
    assert_eq!(v.actors.len(), 17);
    assert_eq!(v.get(127, 12, 96), 23);
    for x in 90..=217 {
        assert_ne!(v.get(x, 13, 96), 0);
        for y in 14..=15 {
            assert_eq!(v.get(x, y, 96), 0);
        }
    }
    for a in &v.actors {
        assert!(
            !crate::actors::solid(&v, a.pos, a.radius(), a.height()),
            "spawn {:?}",
            a.pos
        );
    }
    assert_eq!(bearing(&v), (48, -6));
    assert_eq!(v.economy.traders[1].profession, 6);
    assert!(v.job_valid(&v.economy.traders[1]));
    let ci = v.object_at([97, 14, 98]).unwrap();
    assert_eq!(v.container_slots(ci).unwrap()[0].id, 190);
    v.creative = false;
    v.player = [99.5, 14., 92.5, 0., 0.];
    v.bag.slots.fill(Stack::default());
    v.bag.slots[0] = Stack {
        id: 66,
        count: 5,
        wear: 0,
    };
    v.bag.hotbar = 0;
    v.sync_bag();
    v.economy_trade(1, 0).unwrap();
    assert_eq!(v.bag.total(187), 6);
    assert!(v.set(115, 14, 95, 101));
    let mut back = switch(&data, 18, &mut v, 9)?;
    assert_eq!(sum, crate::world::checksum(&back.blocks));
    assert_eq!(back.bag.total(187), 6);
    let mut r = switch(&data, 9, &mut back, 18)?;
    assert_eq!(r.get(115, 14, 95), 101);
    assert_eq!(r.actors, v.actors);
    assert_eq!(r.economy.traders[1], v.economy.traders[1]);
    assert_eq!(r.loaded_version, crate::world::SAVE_VERSION);
    assert!(switch(&data, 18, &mut r, 19).is_err());
    println!("V029_V23_BACKUP_RIVER_TRADE_REOPEN_PASS");
    let far = r.actors[11].clone();
    r.player = [101.5, 14., 100.5, 0., 0.];
    r.bag.slots[0] = crate::gear::full(187);
    r.sync_bag();
    let mut hopped = false;
    for _ in 0..32 {
        r.tick_actors(0.04);
        hopped |= r.actors[3].pos[1] > 14.05;
    }
    assert!(hopped && r.actors[3].pos[2] > 96.5);
    assert_eq!(r.actors[11], far);
    r.player = [150.5, 14., 96.5, 0., 0.];
    r.creative = false;
    for _ in 0..32 {
        r.tick_actors(0.04);
    }
    assert!(r.actors[11].pos[0] < 154.5);
    r.save(&slot_path(&data, 18))?;
    assert_eq!(World::load(&slot_path(&data, 18))?.actors, r.actors);
    println!("V029_HARE_BEETLE_DORMANCY_PASS");
    let mut w = crate::v010::arena();
    w.creative = false;
    w.set(63, 10, 60, 9);
    for i in 111..123 {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        let mut j = 0;
        let r = &crate::content::RECIPES[i];
        for &(id, n) in r.cost {
            for _ in 0..n {
                w.grid.cells[[0, 1, 3, 4][j]] = crate::gear::full(id as u16);
                j += 1;
            }
        }
        assert_eq!(w.grid.recipe(2), Some(i));
        w.grid_craft(true).unwrap();
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n);
        }
    }
    for id in 179..=186 {
        w.bag.slots[0] = crate::gear::full(id);
        w.bag.hotbar = 0;
        w.sync_bag();
        w.place([60, 10, 57]).unwrap();
        assert_eq!(w.get(60, 10, 57), (id - 82) as u8);
        assert_eq!(w.mine([60, 10, 57]).unwrap() as u16, id);
    }
    for id in [187, 188, 189, 192] {
        assert!(crate::survival::food_profile(id).is_some());
    }
    for slot in [19, 20] {
        let mut q = crate::realms::generate(slot);
        let path = slot_path(&data, slot);
        q.save(&path)?;
        let re = World::load(&path)?;
        assert_eq!(re.seed, crate::realms::seed(slot));
        assert_ne!(
            crate::world::checksum(&q.blocks),
            crate::world::checksum(&r.blocks)
        );
        for x in 90..=217 {
            assert_eq!(re.get(x, 14, 96), 0);
        }
    }
    println!("V029_BLOCK8_CRAFT12_FOOD4_PASS");
    Ok(())
}
