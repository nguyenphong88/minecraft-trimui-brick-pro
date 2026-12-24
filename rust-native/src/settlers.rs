//! Directional, all-or-nothing construction on an empty site. Uses normal voxels.
use crate::world::{direction, World};
const NAMES: [&str; 4] = ["CABIN", "LOOKOUT", "GLASSHOUSE", "GATE"];
pub fn plan(w: &World, p: [i32; 3]) -> Option<u8> {
    let id = w.get(p[0], p[1], p[2]);
    if w.bag.enabled && w.bag.active().id == 218 && (111..=114).contains(&id) {
        Some(id - 111)
    } else {
        None
    }
}
pub fn hint(n: u8) -> &'static str {
    [
        "B CABIN  67 PLANK  4 GLASS",
        "B LOOKOUT  42 COBBLE",
        "B GLASSHOUSE  33 PLANK  38 GLASS",
        "B GATE  10 COBBLE  5 PLANK",
    ][n as usize]
}
fn cell(n: u8, u: i32, h: i32, v: i32) -> u8 {
    let edge = u.abs() == 2 || v == 0 || v == 4;
    let entry = u == 0 && v == 0 && h < 2;
    let corner = u.abs() == 2 && (v == 0 || v == 4);
    match n {
        0 if h == 3 => 8,
        0 if h < 3 && edge && !entry => {
            if h == 1 && ((u.abs() == 2 && v == 2) || (v == 4 && u.abs() == 1)) {
                51
            } else {
                8
            }
        }
        1 if corner && h < 4 => 12,
        1 if u == 0 && h == v && v < 4 => 12,
        1 if h == 4 && (v == 4 || u.abs() == 2 || v == 0 || u.abs() == 1) => 12,
        2 if h < 3 && edge && !entry => {
            if corner || h == 0 {
                8
            } else {
                51
            }
        }
        2 if h == 3 && u.abs() < 2 => 51,
        2 if h == 3 => 8,
        3 if v == 0 && u.abs() == 2 && h < 4 => 12,
        3 if v == 0 && h == 4 => 8,
        3 if v == 0 && h == 3 && u.abs() == 1 => 12,
        _ => 0,
    }
}
fn coords(yaw: f32, [x, y, z]: [i32; 3], u: i32, h: i32, v: i32) -> [i32; 3] {
    let [a, _, b] = direction(yaw, 0.);
    let (dx, dz) = if a.abs() > b.abs() {
        (a.signum() as i32, 0)
    } else {
        (0, b.signum() as i32)
    };
    [x + v * dx - u * dz, y + h, z + v * dz + u * dx]
}
pub fn build(w: &mut World, p: [i32; 3]) -> Result<&'static str, &'static str> {
    let n = plan(w, p).ok_or("NEED RESIN AND A MARKER")?;
    let mut changes = Vec::new();
    let mut bag = w.bag.clone();
    if !w.creative {
        bag.take(218, 1)?
    }
    for v in 0..=if n == 3 { 0 } else { 4 } {
        for u in -2..=2 {
            let [x, y, z] = coords(w.player[3], p, u, 0, v);
            if y < 2 || !World::inside(x, y + 6, z) || !crate::content::opaque(w.get(x, y - 1, z)) {
                return Err("NEED LEVEL SOLID GROUND");
            }
            for h in 0..=6 {
                let q = [x, y + h, z];
                let old = w.get(x, y + h, z);
                if q != p && old != 0 {
                    return Err("CLEAR SPACE ABOVE SITE");
                }
                let id = cell(n, u, h, v);
                if id != 0 {
                    let overlaps = |b: [f32; 3], r: f32, height: f32| {
                        (b[0] - x as f32 - 0.5).abs() < 0.51 + r
                            && (b[2] - z as f32 - 0.5).abs() < 0.51 + r
                            && b[1] < (y + h + 1) as f32
                            && b[1] + height > (y + h) as f32
                    };
                    if overlaps([w.player[0], w.player[1], w.player[2]], 0.32, 1.85)
                        || overlaps(w.spawn, 0.32, 1.85)
                        || w.actors
                            .iter()
                            .any(|a| a.health > 0 && overlaps(a.pos, a.radius(), a.height()))
                    {
                        return Err("MOVE AWAY FROM BUILD AREA");
                    }
                    if !w.creative {
                        bag.take(id as u16, 1).map_err(|_| match id {
                            8 => "NEED MORE PLANKS",
                            12 => "NEED MORE COBBLE",
                            _ => "NEED MORE GLASS",
                        })?
                    }
                }
                if id != old {
                    changes.push((q, id))
                }
            }
        }
    }
    // Only air and the one consumed marker can be replaced, never an object or crop.
    for ([x, y, z], id) in changes {
        assert!(w.set(x, y, z, id))
    }
    w.bag = bag;
    w.sync_bag();
    w.dirty = true;
    println!("SETTLERS_BUILT {:?} {}", p, NAMES[n as usize]);
    Ok([
        "CABIN BUILT",
        "LOOKOUT BUILT",
        "GLASSHOUSE BUILT",
        "GATE BUILT",
    ][n as usize])
}
pub fn layout(w: &mut World) {
    use crate::village::{object, put};
    for (x, z, kind) in [(257, 280, 10), (122, 112, 7)] {
        for u in -4..=4 {
            for v in -3..=3 {
                for y in 11..crate::world::Y {
                    put(
                        w,
                        x + u,
                        y,
                        z + v,
                        if y < 13 {
                            2
                        } else if y == 13 {
                            1
                        } else {
                            0
                        },
                    )
                }
            }
        }
        for dx in [-1, 1] {
            let mut a = w.actors.iter().find(|a| a.kind == 10).unwrap().clone();
            a.pos = [(x + dx) as f32 + 0.5, 14., z as f32 + 0.5];
            a.kind = kind;
            a.health = a.max_health();
            w.actors.push(a);
        }
    }
    for x in 202..=231 {
        for z in 194..=206 {
            for y in 11..crate::world::Y {
                put(
                    w,
                    x,
                    y,
                    z,
                    if y < 13 {
                        2
                    } else if y == 13 {
                        1
                    } else {
                        0
                    },
                )
            }
        }
    }
    for i in 0..4 {
        put(w, 206 + 7 * i, 14, 203, 111 + i as u8)
    }
    object(w, [203, 14, 205], 16, 0);
}
pub fn supply(w: &mut World) {
    if let Some(crate::container_world::Contents::Chest(c)) =
        w.containers.entries.get_mut(&[203, 14, 205])
    {
        for (i, id) in [218, 8, 8, 12, 51, 214, 215, 216, 217, 8, 12, 51]
            .into_iter()
            .enumerate()
        {
            c.slots[i] = crate::bag::Stack {
                count: crate::bag::limit(id).min(64),
                ..crate::gear::full(id)
            }
        }
    }
}

pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::{addons, background_save::Saver, bag::Stack, gear::full};
    use std::fs;
    let data = dir.join("pioneers");
    fs::create_dir_all(data.join("mods"))?;
    let template = include_str!("../package-v034/Snow-Stag.brmod");
    fs::write(
        data.join("mods/world-2.brmod"),
        template
            .replace("MOSS INLAY", "LIME INLAY")
            .replace("218,8", "218,11"),
    )?;
    fs::write(data.join("mods/world-3.brmod"), "BRMOD1 broken")?;
    addons::init(&data);
    for slot in [0, 1, 25, 26, 24, 1, 0] {
        addons::select(slot);
        let snow = slot % 3 == 1;
        assert_eq!(
            addons::active().herd.name,
            if snow { "SNOW STAG" } else { "COPPER STAG" }
        );
        let first = &addons::BOOK[crate::content::BASE.len()];
        assert_eq!(first.name, if snow { "LIME INLAY" } else { "MOSS INLAY" });
        assert!(first.cost.contains(&(if snow { 11 } else { 8 }, 1)));
    }
    println!("V033_PACK_SLOT_BOOK_FALLBACK_PASS");
    let bytes = fs::read("/seed/actual-v26.bin")?;
    let path = data.join("w.bin");
    fs::write(&path, &bytes)?;
    let mut w = World::load(&path)?;
    assert_eq!(w.loaded_version, 26);
    let actors = w.actors.clone();
    let bag = w.bag.clone();
    w.save(&path)?;
    assert_eq!(fs::read(path.with_extension("v26-backup.bin"))?, bytes);
    let old = World::load(&path)?;
    assert_eq!(old.actors, actors);
    assert_eq!(old.bag, bag);
    assert_eq!(old.blocks, w.blocks);
    assert_eq!(old.containers, w.containers);
    drop(old);
    drop(w);
    drop(bytes);
    println!("V033_V26_BACKUP_CONTENT_PASS");
    let mut w = crate::realms::generate(24);
    w.enable_slots();
    w.creative = false;
    w.bag.slots.fill(Default::default());
    w.bag.hotbar = 0;
    for (i, (id, count)) in [(218, 4), (8, 64), (8, 41), (51, 42), (12, 52)]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = Stack { count, ..full(id) }
    }
    w.sync_bag();
    let p = [206, 14, 203];
    w.player = [206.5, 14., 205.5, 0., -0.5];
    let before = w.bag.clone();
    w.set(204, 15, 202, 3);
    assert!(build(&mut w, p).is_err());
    assert_eq!(w.bag, before);
    assert_eq!(w.get(206, 14, 203), 111);
    w.set(204, 15, 202, 0);
    w.bag.slots[1] = Default::default();
    let low = w.bag.clone();
    assert!(build(&mut w, p).is_err());
    assert_eq!(w.bag, low);
    assert_eq!(w.get(206, 14, 203), 111);
    w.bag = before;
    for i in 0..4 {
        let x = 206 + 7 * i;
        w.player[0] = x as f32 + 0.5;
        build(&mut w, [x, 14, 203]).unwrap();
    }
    for id in [8, 12, 51, 218] {
        assert_eq!(w.bag.total(id), 0)
    }
    assert_eq!(w.get(206, 17, 202), 8);
    assert_eq!(w.get(213, 18, 199), 12);
    assert_eq!(w.get(220, 17, 201), 51);
    assert_eq!(w.get(227, 18, 203), 8);
    for yaw in [0., 1.57, 3.14, 4.71] {
        let mut seen = std::collections::BTreeSet::new();
        for u in -2..=2 {
            for v in 0..=4 {
                assert!(seen.insert(coords(yaw, p, u, 0, v)))
            }
        }
    }
    assert_eq!(w.actors.len(), 25);
    while w.actors.len() < 32 {
        let mut a = w.actors[19].clone();
        a.pos = [w.actors.len() as f32 + 180., 14., 208.5];
        w.actors.push(a)
    }
    w.save(&path)?;
    let base = fs::read(&path)?;
    let pages = path.with_extension("pages");
    let mut saver = Saver::default();
    for i in 0..3 {
        w.set(205 + i, 19, 204, 3);
        w.player[3] = i as f32;
        assert!(saver.start(&mut w, &path)?);
        saver.finish(&mut w, &path)?;
        assert_eq!(fs::read(&path)?, base);
        assert!(fs::metadata(&pages)?.len() < 65536);
        let check = World::load(&path)?;
        assert_eq!(check.blocks, w.blocks);
        assert_eq!(check.player, w.player);
        assert_eq!(check.actors, w.actors);
        assert_eq!(check.actors.len(), 32);
    }
    let good = fs::read(&pages)?;
    fs::write(path.with_extension("pages.tmp"), b"truncated")?;
    assert_eq!(World::load(&path)?.blocks, w.blocks);
    fs::write(&pages, &good[..good.len() - 3])?;
    assert!(World::load(&path).is_err());
    assert_eq!(fs::read(&path)?, base);
    fs::write(&pages, &good)?;
    saver.save_sync(&mut w, &path)?;
    assert!(!pages.exists());
    assert_eq!(World::load(&path)?.blocks, w.blocks);
    fs::write(&pages, &good)?;
    assert_eq!(World::load(&path)?.blocks, w.blocks);
    println!("V033_PLANS4_ROTATION_COST_ROLLBACK_32_ACTORS_PAGE_REPLAY_PASS");
    Ok(())
}
