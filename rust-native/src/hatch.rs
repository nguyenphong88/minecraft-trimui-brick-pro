//! Native creative animals. Actor indices remain stable during a world session.
use crate::{
    actors::{Actor, MAX_ACTORS},
    world::World,
};
use std::{io, path::Path};
pub type Tags = [String; MAX_ACTORS];
const MAGIC: &[u8] = b"BRKTAG01";
fn valid(s: &str) -> bool {
    s.len() <= 16 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub fn encode(tags: &Tags, out: &mut Vec<u8>) -> io::Result<()> {
    out.extend_from_slice(MAGIC);
    for name in tags {
        if !valid(name) {
            return Err(io::Error::other("bad name"));
        }
        let mut buf = [0; 16];
        buf[..name.len()].copy_from_slice(name.as_bytes());
        out.extend_from_slice(&buf)
    }
    Ok(())
}
pub fn decode(data: &[u8], end: usize) -> io::Result<(Tags, usize)> {
    let bad = || io::Error::other("invalid tag record");
    let start = end.checked_sub(8 + MAX_ACTORS * 16).ok_or_else(bad)?;
    let raw = data.get(start..end).ok_or_else(bad)?;
    if !raw.starts_with(MAGIC) {
        return Err(bad());
    }
    let mut tags: Tags = Default::default();
    for (s, chunk) in tags.iter_mut().zip(raw[8..].chunks_exact(16)) {
        let n = std::str::from_utf8(chunk)
            .map_err(|_| bad())?
            .trim_end_matches('\0');
        if !valid(n) {
            return Err(bad());
        }
        *s = n.to_owned();
    }
    Ok((tags, start))
}
pub fn name(w: &mut World, i: usize, s: &str) -> Result<&'static str, &'static str> {
    if !valid(s) || s.is_empty() || !w.actors.get(i).is_some_and(|a| a.health > 0) {
        return Err("USE A NAME ON A LIVE CREATURE");
    }
    if !w.creative {
        if !crate::forge::has_anvil(w) {
            return Err("PLACE AN ANVIL NEARBY (1 XP)");
        }
        if !w.bag.enabled || w.bag.total(229) < 1 {
            return Err("NEED A NAME TAG");
        }
        if w.gear.xp < crate::forge::SURVIVAL_TAG_XP {
            return Err("NEED 1 XP TO NAME");
        }
        let before = w.bag.clone();
        if w.bag.take(229, 1).is_err() || w.bag.validate().is_err() {
            w.bag = before;
            return Err("NEED A NAME TAG");
        }
        w.gear.xp -= crate::forge::SURVIVAL_TAG_XP;
        w.sync_bag();
    }
    w.tags[i] = if s.eq_ignore_ascii_case("jeb_") {
        "jeb_".into()
    } else {
        s.to_owned()
    };
    w.dirty = true;
    Ok(if w.actors[i].kind == 4 && w.tags[i] == "jeb_" {
        "RAINBOW WOOL"
    } else {
        "NAME APPLIED"
    })
}
pub fn spawn(
    w: &mut World,
    id: u16,
    cell: Option<[i32; 3]>,
    target: Option<usize>,
) -> Result<&'static str, &'static str> {
    if !w.creative {
        return Err("CREATIVE ONLY");
    }
    let kind = match id {
        225 => 5,
        226 => 4,
        227 => 6,
        228 => 9,
        _ => return Err("SELECT AN EGG"),
    };
    if w.actors.len() >= MAX_ACTORS {
        return Err("AREA FULL  32 CREATURES");
    }
    let mut a = Actor {
        kind,
        young: 0,
        rest: 0,
        pos: [0.; 3],
        health: 1,
        vy: 0.,
        phase: w.actors.len() as f32 * 0.19,
        cooldown: 0.,
        respawn: 0.,
        yaw: -w.player[3] + std::f32::consts::PI,
        walk: 0.,
    };
    a.health = a.max_health();
    let mut places = [[0; 3]; 8];
    let n = if let Some(i) = target {
        let b = w
            .actors
            .get(i)
            .filter(|b| b.health > 0 && b.kind == kind)
            .ok_or("MATCH EGG TO ANIMAL")?;
        a.young = 120;
        let [x, y, z] = b.pos.map(|v| (v + 0.001).floor() as i32);
        for (p, (dx, dz)) in places.iter_mut().zip([
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ]) {
            *p = [x + dx, y, z + dz];
        }
        8
    } else {
        places[0] = cell.ok_or("AIM AT THE GROUND")?;
        1
    };
    for &[x, y, z] in &places[..n] {
        if !World::inside(x, y + 1, z)
            || y < 1
            || !crate::content::opaque(w.get(x, y - 1, z))
            || w.get(x, y, z) != 0
        {
            continue;
        }
        let p = [x as f32 + 0.5, y as f32, z as f32 + 0.5];
        if !w.room_for(MAX_ACTORS, p, &a) {
            continue;
        }
        a.pos = p;
        w.tags[w.actors.len()].clear();
        w.actors.push(a);
        w.dirty = true;
        return Ok(if target.is_some() {
            "BABY BORN"
        } else {
            match kind {
                4 => "SHEEP",
                5 => "PIG",
                6 => "CHICKEN",
                _ => "COW",
            }
        });
    }
    Err("NEED OPEN GROUND")
}
pub fn wool(t: f32) -> [f32; 3] {
    let colors = [
        [1., 0.23, 0.26],
        [1., 0.58, 0.12],
        [1., 0.94, 0.2],
        [0.28, 0.94, 0.33],
        [0.17, 0.85, 1.],
        [0.33, 0.36, 1.],
        [0.91, 0.26, 0.96],
    ];
    let u = t.rem_euclid(7.);
    let k = u as usize % 7;
    std::array::from_fn(|j| colors[k][j] + (colors[(k + 1) % 7][j] - colors[k][j]) * u.fract())
}
pub fn paint(p: &mut [u8]) {
    let tones = [
        ([252, 166, 172], [171, 71, 85]),
        ([249, 248, 233], [153, 151, 138]),
        ([255, 234, 131], [221, 98, 31]),
        ([128, 79, 56], [245, 224, 200]),
        ([253, 206, 114], [133, 76, 42]),
    ];
    for (i, (base, spot)) in tones.into_iter().enumerate() {
        for y in 0..16i32 {
            for x in 0..16i32 {
                let k = 4 * ((400 + y as usize) * 256 + 48 + i * 16 + x as usize);
                let mask = |x: i32, y: i32| {
                    if i == 4 {
                        (3..=16).contains(&(x + y))
                            && (x - y).abs() <= 4
                            && x >= 1
                            && y >= 1
                            && !(x == 3 && y == 3)
                    } else {
                        (1..=14).contains(&y)
                            && (2 * x - 15).abs()
                                <= [0, 3, 5, 7, 7, 9, 9, 11, 11, 11, 11, 9, 9, 7, 3][y as usize]
                    }
                };
                let [r, g, b] = if !mask(x, y) {
                    p[k..k + 4].fill(0);
                    continue;
                } else if !mask(x - 1, y) || !mask(x + 1, y) || !mask(x, y - 1) || !mask(x, y + 1) {
                    [56, 39, 39]
                } else if i == 4 && x == y + 2
                    || i != 4 && ((x / 2 * 11 + y / 2 * 3 + i as i32) % 7 <= 1)
                {
                    spot
                } else if x > 9 || y > 11 {
                    base.map(|n| (n as u16 * 76 / 100) as u8)
                } else {
                    base
                };
                p[k..k + 4].copy_from_slice(&[r, g, b, 255])
            }
        }
    }
}
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = true;
    for (slot, id) in (225..=229).enumerate() {
        w.bag.hotbar = slot as u8;
        w.catalog_give(crate::bag::CATALOG.iter().position(|&v| v == id).unwrap())
            .unwrap();
    }
    w.bag.slots[5] = crate::bag::Stack {
        id: crate::art_pack::RAINBOW_WOOL_ITEM,
        count: 64,
        wear: 0,
    };
    w.bag.hotbar = 4;
    w.sync_bag();
    w.set(58, 10, 57, crate::art_pack::RAINBOW_WOOL_BLOCK);
    w.set(59, 10, 56, crate::art_pack::RAINBOW_WOOL_BLOCK);
    spawn(&mut w, 226, Some([60, 10, 58]), None).unwrap();
    name(&mut w, 0, "jeb_").unwrap();
    spawn(&mut w, 225, Some([62, 10, 57]), None).unwrap();
    w.player[4] = -0.31;
    w.actors[0].yaw = 2.48;
    w.game_time = 102.4;
    w
}
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = demo();
    assert_eq!(
        w.actor_target([60.5, 11.62, 60.5], crate::world::direction(0., -0.31), 3.2),
        Some(0)
    );
    assert!(spawn(&mut w, 225, Some([60, 10, 58]), None).is_err());
    assert!(spawn(&mut w, 226, None, Some(1)).is_err());
    spawn(&mut w, 225, None, Some(1)).unwrap();
    assert!(w.actors[2].young > 0);
    spawn(&mut w, 227, Some([54, 10, 58]), None).unwrap();
    spawn(&mut w, 228, Some([56, 10, 58]), None).unwrap();
    name(&mut w, 1, "PIGGY").unwrap();
    assert!(name(&mut w, 1, "").is_err());
    let mut b = crate::workshop::Browser::default();
    let mut cursor = 0;
    b.begin_tag(0, "");
    for key in [7, 3] {
        assert!(b.input(&std::array::from_fn(|j| j == key), &mut cursor));
    }
    assert_eq!(b.query, "jeb_");
    let path = dir.join("herd.bin");
    w.save(&path)?;
    let mut v = World::load(&path)?;
    assert_eq!(v.actors, w.actors);
    assert_eq!(v.tags, w.tags);
    assert_eq!(v.bag.active().id, 229);
    assert_eq!(v.tags[0], "jeb_");
    assert_ne!(wool(0.), wool(3.));
    assert_eq!(wool(0.), wool(7.));
    let mut bytes = vec![];
    encode(&v.tags, &mut bytes)?;
    bytes[9] = 255;
    assert!(decode(&bytes, bytes.len()).is_err());
    v.creative = false;
    assert!(spawn(&mut v, 225, None, Some(1)).is_err());
    v.creative = true;
    v.actors.resize(MAX_ACTORS, v.actors[0].clone());
    assert!(spawn(&mut v, 226, None, Some(0)).is_err());
    println!("V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS");
    Ok(())
}
