//! Eastern ridge and southern archipelago. Old maps keep the exact first 384 columns/rows.
use crate::{
    container_world::Contents,
    village::{object, put},
    world::{World, X, Y, Z},
};
pub const STOPS: [(&str, i32, i32); 11] = [
    ("HUB", 192, 208),
    ("WILLOW VALE", 96, 208),
    ("RIVER WILDS", 96, 102),
    ("RED MESA", 96, 304),
    ("PINE COAST", 288, 304),
    ("SUNMEADOW", 288, 208),
    ("MISTWOOD", 432, 96),
    ("HIGH PASS", 432, 208),
    ("BEACON BAY", 432, 432),
    ("TWIN ISLES", 288, 432),
    ("AMBER HILL", 96, 432),
];
pub fn applies(seed: u64) -> bool {
    (24..=26).any(|slot| crate::realms::seed(slot) == seed)
}
pub fn region(x: i32, z: i32) -> &'static str {
    STOPS[if z >= 384 && x < 180 {
        10
    } else if z >= 384 && x < 360 {
        9
    } else if z >= 321 {
        8
    } else if z < 150 {
        6
    } else {
        7
    }]
    .0
}
pub fn dist(w: &World, n: usize) -> f32 {
    let (_, x, z) = STOPS[n];
    (w.player[0] - x as f32 - 0.5).hypot(w.player[2] - z as f32 - 0.5)
}
pub fn near(w: &World) -> Option<usize> {
    (0..STOPS.len()).find(|&k| dist(w, k) <= 6.0 && (w.player[1] - 14.).abs() < 3.)
}
pub fn ride(w: &mut World, n: usize) -> Result<&'static str, &'static str> {
    if n >= STOPS.len() || !applies(w.seed) || !w.bag.enabled || w.bag.active().id != 176 {
        return Err("HOLD TRAVEL MAP");
    }
    if !w.creative && near(w).is_none() {
        return Err("MOVE WITHIN 6 BLOCKS OF A STOP");
    }
    let (name, x, z) = STOPS[n];
    for (dx, dz) in [
        (0, 0),
        (0, 1),
        (1, 0),
        (-1, 0),
        (0, -1),
        (0, 2),
        (2, 0),
        (-2, 0),
        (0, -2),
    ] {
        let (x, z) = (x + dx, z + dz);
        let p = [x as f32 + 0.5, 14., z as f32 + 0.5];
        if !crate::content::opaque(w.get(x, 13, z))
            || w.get(x, 14, z) != 0
            || w.get(x, 15, z) != 0
            || w.blocked(p)
            || w.actors.iter().any(|a| {
                a.health > 0
                    && (a.pos[0] - p[0]).hypot(a.pos[2] - p[2]) < 1.45
                    && (a.pos[1] - 14.).abs() < 2.0
            })
        {
            continue;
        }
        w.player = [p[0], p[1], p[2], if n >= 6 { 0.70 } else { 0.0 }, 0.05];
        w.gear.reset_action();
        w.dirty = true;
        println!("ATLAS_ARRIVED {} {} {}", name, x, z);
        return Ok(name);
    }
    Err("LANDING BLOCKED")
}
fn noise(seed: u64, x: i32, z: i32) -> u32 {
    let mut r = (x as u64 * 611953) ^ (z as u64 * 859573) ^ seed;
    r = (r ^ (r >> 13)).wrapping_mul(0x517cc1b727220a95);
    (r ^ (r >> 32)) as u32
}
fn lane(x: i32, z: i32) -> i32 {
    let mut d = 999;
    if (88..=438).contains(&z) {
        d = (x - 432).abs()
    }
    if (89..=440).contains(&x) {
        d = d.min((z - 432).abs())
    }
    if x <= 432 {
        d = d.min((z - 208).abs())
    }
    if z <= 432 {
        d = d.min((x - 96).abs()).min((x - 288).abs())
    }
    d
}
fn road(w: &mut World, x: i32, z: i32) {
    let water = w.get(x, 11, z) == 23;
    for y in 11..Y {
        let id = if y > 13 {
            0
        } else if y == 13 {
            if water {
                91
            } else {
                86
            }
        } else if water {
            if (x + z) % 7 == 0 {
                90
            } else if y == 11 {
                23
            } else {
                0
            }
        } else {
            12
        };
        put(w, x, y, z, id);
    }
}
fn tower(w: &mut World, x: i32, z: i32, k: usize) {
    let color = [90, 70, 79, 108, 92][k - 6];
    let height = [5, 8, 13, 6, 7][k - 6];
    for u in -3i32..=3 {
        for v in -3i32..=3 {
            let r = u.abs().max(v.abs());
            if r <= 2 {
                put(w, x + u, 13, z + v, 12)
            }
            for j in 0..height {
                let wall = match k {
                    6 => u.abs() == 2 && v.abs() == 2,
                    7 => r == 2 && (j < 2 || u.abs() == v.abs()),
                    8 => r == 2 && !(u == 0 && v == 2 && j < 3),
                    9 => u.abs() == 2 && v.abs() == 2 || r == 2 && j == height - 1,
                    _ => r == 2 && !(u == 0 && v == 2 && j < 3),
                };
                if wall {
                    put(
                        w,
                        x + u,
                        14 + j,
                        z + v,
                        if k == 8 && j % 5 < 2 {
                            71
                        } else if k == 10 && j == 3 && (u == 0 || v == 0) {
                            51
                        } else {
                            color
                        },
                    )
                }
            }
            if k == 8 && r < 3 {
                put(w, x + u, 14 + height, z + v, 11);
            }
            if r == 2 && u.abs() == 2 && v.abs() == 2 {
                for j in 0..3 {
                    put(w, x + u, 14 + height + j, z + v, 90)
                }
            }
            if r <= 3 {
                put(
                    w,
                    x + u,
                    14 + height + 3,
                    z + v,
                    if k == 6 {
                        82
                    } else if k == 8 {
                        79
                    } else {
                        91
                    },
                )
            }
            if r == 1 {
                put(w, x + u, 14 + height + 1, z + v, 75);
                put(w, x + u, 14 + height + 2, z + v, 51)
            }
            if r < 2 {
                put(
                    w,
                    x + u,
                    14 + height + 4,
                    z + v,
                    if k == 8 { 79 } else { 108 },
                )
            }
        }
    }
    if k == 10 {
        for i in -4i32..=4 {
            put(w, x + i, 19 + i, z + 3, 109);
            put(w, x - i, 19 + i, z + 3, 109)
        }
        put(w, x, 19, z + 4, 75)
    }
    if k == 8 {
        for i in 0..height {
            let (u, v) = [
                (-3, 2),
                (-3, 1),
                (-3, 0),
                (-3, -1),
                (-3, -2),
                (-3, -3),
                (-2, -3),
                (-1, -3),
                (0, -3),
                (1, -3),
                (2, -3),
                (3, -3),
                (3, -2),
            ][i as usize];
            put(w, x + u, 14 + i, z + v, 11)
        }
    }
}
pub fn expand(w: &mut World, fresh: bool) -> Result<(), &'static str> {
    // Populate new coordinates only. Do not flatten player builds on the old side of the seam.
    for z in 0..Z {
        for x in (if z < 384 { 384 } else { 0 })..X {
            let r = noise(w.seed, x, z);
            let trail = lane(x, z);
            let site = STOPS[6..]
                .iter()
                .any(|&(_, a, b)| (x - a).abs() <= 14 && (z - b).abs() <= 16);
            let waves = (((x + z) as f32 * 0.075).sin() * 3. + (z as f32 * 0.13).cos() * 2.) as i32;
            let mut h = if z >= 336 && x >= 181 {
                let island = [
                    (432, 432, 28),
                    (288, 432, 22),
                    (325, 459, 16),
                    (474, 389, 14),
                    (230, 400, 11),
                ]
                .into_iter()
                .map(|(a, b, r)| r - ((x - a) as f32).hypot((z - b) as f32) as i32)
                .max()
                .unwrap();
                (11 + island / 3 + waves / 2).clamp(6, 16)
            } else if x >= 384 && z >= 150 {
                13 + ((x - 432).abs() / 4).min(13) + waves
            } else {
                14 + waves
            };
            let seam = (x - 383).max(z - 383);
            if seam <= 10 {
                let (sx, sz) = (x.min(383), z.min(383));
                let y = (6..=22)
                    .rev()
                    .find(
                        |&y| matches!(w.get(sx,y,sz),1..=4|7|8|11|12|66|70|71|79..=82|85|92|93|98),
                    )
                    .unwrap_or(12);
                h = y + (h - y) * seam / 11;
            }
            if site {
                h = 13
            } else if trail <= 5 && h > 11 {
                h = 13
            }
            for y in 0..if z < 140 { Y } else { h.max(11) + 1 } {
                let id = if y == 0 {
                    3
                } else if y > h {
                    if y <= 11 {
                        23
                    } else {
                        0
                    }
                } else if y == h {
                    if h <= 11 {
                        4
                    } else if h >= 22 {
                        71
                    } else if z >= 384 && x < 180 {
                        if r % 7 == 0 {
                            79
                        } else {
                            1
                        }
                    } else {
                        1
                    }
                } else if y == 5 && r % 83 == 0 {
                    64
                } else if y == 7 && r % 29 == 0 {
                    63
                } else if y < h - 2 {
                    if h > 20 {
                        70
                    } else {
                        3
                    }
                } else {
                    2
                };
                put(w, x, y, z, id);
            }
            if trail <= 1 {
                road(w, x, z)
            } else if !site && trail >= 5 && h > 11 && h <= 17 && r % 13 == 0 {
                put(w, x, h + 1, z, if r % 3 == 0 { 22 } else { 21 })
            }
        }
    }
    for z in (8..505).step_by(7) {
        for x in (8..505).step_by(7) {
            if (x < 389 && z < 389)
                || lane(x, z) < 7
                || STOPS[6..]
                    .iter()
                    .any(|&(_, a, b)| (x - a).abs() <= 17 && (z - b).abs() <= 19)
            {
                continue;
            }
            let r = noise(w.seed, x, z);
            if r % 5 > if z < 150 { 3 } else { 1 } {
                continue;
            }
            let y = w.top(x, z);
            if w.get(x, y, z) != 1 {
                continue;
            }
            for h in 1..=5 {
                put(w, x, y + h, z, 5)
            }
            for h in 3..=6 {
                let size = if h <= 4 { 2 } else { 1 };
                for u in -size..=size {
                    for v in -size..=size {
                        if (h == 6 || u != 0 || v != 0) && u * u + v * v <= 5 {
                            put(w, x + u, y + h, z + v, 6)
                        }
                    }
                }
            }
        }
    }
    if fresh {
        for x in 291..384 {
            for z in 207..=209 {
                road(w, x, z)
            }
        }
        for z in 306..384 {
            for x in [95, 96, 97] {
                road(w, x, z)
            }
            if z > 355 {
                for x in 287..=289 {
                    road(w, x, z)
                }
            }
        }
    }
    for (i, &(_, x, z)) in STOPS.iter().enumerate().skip(6) {
        tower(w, x + 8, z - 9, i);
        for j in [-3, 3] {
            for h in 14..18 {
                put(w, x + j, h, z - 2, if h == 17 { 76 } else { 77 })
            }
        }
        for u in -1..=1 {
            for v in -1..=1 {
                put(w, x + u, 13, z + v, if u == 0 && v == 0 { 75 } else { 78 })
            }
        }
        if w.objects.len() < crate::objects::MAX {
            object(w, [x + 4, 14, z + 2], 16, 0);
        }
    }
    if w.containers.enabled {
        w.enable_containers()?;
        for (i, &(_, x, z)) in STOPS.iter().enumerate().skip(6) {
            if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&[x + 4, 14, z + 2]) {
                for (j, id) in [
                    176,
                    218,
                    214 + (i as u16 - 6) % 4,
                    219,
                    220,
                    221,
                    8,
                    12,
                    51,
                    [5, 37, 75, 66, 29][i - 6],
                ]
                .into_iter()
                .enumerate()
                {
                    c.slots[j] = crate::bag::Stack {
                        count: if j == 0 {
                            1
                        } else {
                            crate::bag::limit(id).min(if j >= 6 { 32 } else { 4 })
                        },
                        ..crate::gear::full(id)
                    };
                }
            }
        }
    }
    Ok(())
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::{background_save::Saver, gear::full, world::checksum};
    use std::fs;
    let old = fs::read("/seed/actual-v27.bin")?;
    let p = dir.join("ridge.bin");
    fs::write(&p, &old)?;
    let mut latest = old.clone();
    let far = 53 + (40 * 384 + 381) * 384 + 383;
    latest[far] = 8;
    let len = latest.len();
    let hash = checksum(&latest[..len - 8]);
    latest[len - 8..].copy_from_slice(&hash.to_le_bytes());
    let mut pages = b"BRKPAGE1".to_vec();
    pages.extend(&old[len - 8..]);
    pages.extend((len as u32).to_le_bytes());
    for (i, part) in latest.chunks(1024).enumerate() {
        if part != &old[1024 * i..1024 * i + part.len()] {
            pages.extend((i as u32).to_le_bytes());
            pages.extend(part)
        }
    }
    pages.extend(checksum(&pages).to_le_bytes());
    fs::write(p.with_extension("pages"), &pages)?;
    let mut w = World::load(&p)?;
    assert!(w.expanded_legacy);
    assert_eq!(w.loaded_version, 27);
    assert_eq!(w.get(383, 40, 381), 8);
    for y in 0..48 {
        for z in 0..384 {
            let offset = 53 + (y * 384 + z) * 384;
            let dst = World::index(0, y as i32, z as i32);
            assert_eq!(&latest[offset..offset + 384], &w.blocks[dst..dst + 384]);
        }
    }
    w.save(&p)?;
    assert_eq!(fs::read(p.with_extension("v27-backup.bin"))?, old);
    assert_eq!(
        fs::read(p.with_extension("v27-backup.recovered.bin"))?,
        latest
    );
    assert!(!p.with_extension("pages").exists());
    drop(old);
    drop(latest);
    let mut loaded = World::load(&p)?;
    assert_eq!(loaded.blocks, w.blocks);
    assert_eq!(loaded.actors, w.actors);
    assert_eq!(loaded.containers, w.containers);
    assert_eq!(loaded.bag, w.bag);
    assert!(!loaded.expanded_legacy);
    drop(w);
    println!("V034_384_TO_512_PAGES_BACKUP_7077888_PASS");
    loaded.enable_slots();
    loaded.bag.hotbar = 0;
    loaded.bag.slots[0] = full(176);
    loaded.sync_bag();
    loaded.creative = false;
    loaded.player = [192.5, 14., 208.5, 0., 0.];
    for k in 0..STOPS.len() {
        let result = ride(&mut loaded, k);
        assert!(result.is_ok(), "stop {} {:?}", k, result);
        assert_eq!(near(&loaded), Some(k));
        if k >= 6 {
            let (_, x, z) = STOPS[k];
            let idx = loaded.object_at([x + 4, 14, z + 2]).unwrap();
            assert_eq!(loaded.container_slots(idx).unwrap()[0].id, 176);
        }
    }
    loaded.player[0] = 75.;
    assert!(ride(&mut loaded, 0).is_err());
    loaded.creative = true;
    ride(&mut loaded, 8).unwrap();
    for x in 430..=434 {
        for z in 94..=98 {
            loaded.set(x, 14, z, 3);
        }
    }
    let before = loaded.player;
    assert!(ride(&mut loaded, 6).is_err());
    assert_eq!(before, loaded.player);
    loaded.set(510, 41, 510, 7);
    loaded.set(511, 41, 511, 8);
    let mut sv = Saver::default();
    sv.start(&mut loaded, &p)?;
    sv.finish(&mut loaded, &p)?;
    assert!(fs::metadata(p.with_extension("pages"))?.len() < 100000);
    let check = World::load(&p)?;
    assert_eq!(check.player, loaded.player);
    assert_eq!(check.blocks, loaded.blocks);
    drop(check);
    sv.save_sync(&mut loaded, &p)?;
    assert_eq!(World::load(&p)?.get(511, 41, 511), 8);
    println!("V034_11_STOPS_5_CACHES_BLOCKED_FAR511_PAGE_REOPEN_PASS");
    drop(loaded);
    let fresh = crate::realms::generate(24);
    let mut samples = 0;
    for ((x, z), (tx, tz)) in [
        ((288, 208), (432, 208)),
        ((432, 96), (432, 432)),
        ((432, 432), (96, 432)),
        ((96, 432), (96, 304)),
        ((288, 304), (288, 432)),
    ] {
        let len = ((tx - x) as i32).abs() + ((tz - z) as i32).abs();
        for j in 0..=len * 4 {
            let u = x as f32 + 0.5 + (tx - x) as f32 * j as f32 / (len * 4) as f32;
            let v = z as f32 + 0.5 + (tz - z) as f32 * j as f32 / (len * 4) as f32;
            assert!(
                !fresh.blocked([u, 14., v]) && fresh.blocked([u, 13.85, v]),
                "route {},{} {:?}",
                u,
                v,
                (
                    fresh.get(u as i32, 13, v as i32),
                    fresh.get(u as i32, 14, v as i32)
                )
            );
            samples += 1;
        }
    }
    println!("V034_NEW_ROADS samples={}", samples);
    Ok(())
}
