//! One continuous Overworld. Spawn choices only select a starting point.
use crate::{bag::Stack, village::put, world::World};
pub fn start(w: &mut World, style: usize) {
    let (x, z, yaw) = match style {
        3 => (192, 208, 0.),
        4 => (96, 102, 0.),
        5 => (288, 208, 0.),
        _ => (96, 208, -0.85),
    };
    let mut p = [x as f32 + 0.5, 14., z as f32 + 0.5];
    for (dx, dz) in [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0), (0, 2), (0, -2)] {
        let q = [(x + dx) as f32 + 0.5, 14., (z + dz) as f32 + 0.5];
        if !w.blocked(q)
            && !w.actor_blocks_player(q)
            && crate::content::solid(w.get(x + dx, 13, z + dz))
        {
            p = q;
            break;
        }
    }
    w.player = [p[0], p[1], p[2], yaw, -0.09];
    w.spawn = p;
    if w.bag.total(176) == 0 {
        let _ = w.bag.add(Stack {
            id: 176,
            count: 1,
            wear: 0,
        });
    }
    w.sync_bag();
    w.dirty = true;
}
pub fn finish(w: &mut World) {
    // Irregular borders, pocket groves and footpaths to each front step.
    for (x, z) in [
        (85, 197),
        (107, 197),
        (85, 217),
        (107, 217),
        (85, 293),
        (107, 293),
        (277, 293),
        (299, 293),
    ] {
        let road = if z > 250 { 304 } else { 208 };
        let dir = if x < 96 || x == 277 { 1 } else { -1 };
        let mut trail = Vec::new();
        if z == 217 {
            for i in 0..=11 {
                trail.push((x + i * dir, 221));
            }
        } else {
            for j in z + 4..road {
                trail.push((x, j));
            }
        }
        for (a, b) in trail {
            for i in -1..=1 {
                let (u, v) = if z == 217 { (a, b + i) } else { (a + i, b) };
                if w.get(u, 13, v) == 1
                    && w.get(u, 14, v) == 0
                    && (i == 0 || (u * 37 + v * 17) % 5 != 0)
                {
                    put(w, u, 13, v, if (u + v) % 6 == 0 { 85 } else { 86 });
                }
            }
        }
        for dx in [-3, -2, 2, 3] {
            let a = x + dx;
            let b = z + 4;
            if w.get(a, 14, b) == 0 && w.get(a, 13, b) == 1 {
                put(w, a, 14, b, if dx < 0 { 21 } else { 22 })
            }
        }
    }
    for (a, b) in [
        (77, 204),
        (90, 190),
        (101, 191),
        (115, 205),
        (92, 212),
        (116, 214),
        (76, 223),
        (102, 227),
        (79, 288),
        (113, 300),
        (280, 312),
        (297, 314),
    ] {
        if (-2..=2).any(|i| (-2..=2).any(|j| (14..=20).any(|y| w.get(a + i, y, b + j) != 0))) {
            continue;
        }
        if w.get(a, 13, b) != 1 {
            continue;
        }
        for h in 14..=18 {
            put(w, a, h, b, 5);
        }
        for h in 17..=20 {
            for i in -2i32..=2 {
                for j in -2i32..=2 {
                    if i * i + j * j <= if h == 20 { 2 } else { 5 } && w.get(a + i, h, b) == 0 {
                        put(w, a + i, h, b, 6)
                    }
                }
            }
        }
    }
    crate::gates::ruin(w);
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::background_save::Saver;
    std::fs::create_dir_all(dir)?;
    let file = dir.join("test-village.bin");
    let mut w = crate::realms::generate(24);
    crate::lobby::ready(&mut w, true)?;
    for i in 2..=5 {
        start(&mut w, i);
        assert!(!w.blocked([w.player[0], w.player[1], w.player[2]]));
        assert!(w.bag.total(176) > 0);
    }
    start(&mut w, 2);
    assert_eq!(w.get(349, 3, 240), 119);
    let k = w
        .objects
        .iter()
        .position(|o| o.kind == 19 && o.p == [85, 14, 200])
        .unwrap();
    w.save(&file)?;
    let before = std::fs::read(&file)?;
    let old = w.objects[k].flags;
    let mut saver = Saver::default();
    w.toggle_door(k).unwrap();
    let tx = saver.start_gated_fixture(&mut w, &file)?;
    let start = std::time::Instant::now();
    for _ in 0..201 {
        w.toggle_door(k).unwrap();
    }
    let us = start.elapsed().as_micros();
    assert_eq!(w.objects[k].flags, old);
    assert!(w.dirty && saver.pending());
    assert_eq!(std::fs::read(&file)?, before);
    tx.send(()).unwrap();
    saver.finish(&mut w, &file)?;
    assert!(w.dirty);
    saver.save_sync(&mut w, &file)?;
    let mut next = World::load(&file)?;
    assert_eq!(next.objects[k].flags, old);
    next.toggle_door(k).unwrap();
    next.save(&file)?;
    assert_eq!(World::load(&file)?.objects[k].flags, old ^ 1);
    println!(
        "V037_GREENWAY_FOUR_STARTS_202_TOGGLES_NO_SYNC_GATED_REOPEN_PASS loop_us={}",
        us
    );
    crate::layout::test();
    Ok(())
}
