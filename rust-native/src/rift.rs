//! Portal anchors are lower interior cells. Each Nether map owns its links.
use crate::{
    gates,
    world::{World, X, Y, Z},
};
use std::{io, path::Path};
pub type P = [i32; 3];
pub type Link = (u8, P, P);
fn err() -> io::Error {
    io::Error::other("invalid journey state")
}
pub fn encode(w: &World, out: &mut Vec<u8>) -> io::Result<()> {
    let start = out.len();
    if w.links.len() > 128 || w.wing.hp > crate::wing::MAX {
        return Err(err());
    }
    out.extend(b"BRKWNG01");
    out.extend([w.wing.hp, w.links.len() as u8]);
    for &(slot, a, b) in &w.links {
        out.push(slot);
        for v in a.into_iter().chain(b) {
            out.extend((v as u16).to_le_bytes());
        }
    }
    out.extend(((out.len() - start) as u16).to_le_bytes());
    Ok(())
}
pub fn decode(
    buf: &[u8],
    end: usize,
    seed: u64,
) -> io::Result<(crate::wing::Wing, Vec<Link>, usize)> {
    if end < 12 {
        return Err(err());
    }
    let n = u16::from_le_bytes(buf[end - 2..end].try_into().unwrap()) as usize;
    if !(10..=1674).contains(&n) || end < n + 2 {
        return Err(err());
    }
    let start = end - n - 2;
    let b = &buf[start..end - 2];
    if &b[..8] != b"BRKWNG01"
        || b[8] > crate::wing::MAX
        || n != 10 + 13 * b[9] as usize
        || (b[9] != 0 && gates::kind(seed) != 1)
    {
        return Err(err());
    }
    let mut links = vec![];
    for row in b[10..].chunks_exact(13) {
        let v = |i: usize| u16::from_le_bytes([row[i], row[i + 1]]) as i32;
        let (s, a, c) = (row[0], [v(1), v(3), v(5)], [v(7), v(9), v(11)]);
        if s >= 27
            || crate::realms::seed(27 + s % 3) != seed
            || [a, c].iter().any(|p| !World::inside(p[0], p[1], p[2]))
            || links.iter().any(|&(t, x, y)| (s == t && a == x) || y == c)
        {
            return Err(err());
        }
        links.push((s, a, c));
    }
    Ok((
        {
            let mut state = crate::wing::Wing::default();
            state.hp = b[8];
            state
        },
        links,
        start,
    ))
}
fn at(w: &World, p: P) -> u8 {
    w.get(p[0], p[1], p[2])
}
fn portal(w: &World, mut p: P) -> Option<P> {
    let id = at(w, p);
    if !matches!(id, 115 | 116) {
        return None;
    }
    for axis in [1, if id == 115 { 0 } else { 2 }] {
        while p[axis] > 0 {
            let mut q = p;
            q[axis] -= 1;
            if at(w, q) != id {
                break;
            }
            p = q;
        }
    }
    Some(p)
}
fn current(w: &World) -> Option<P> {
    [0.01, 0.75].iter().find_map(|dy| {
        portal(
            w,
            [
                w.player[0].floor() as i32,
                (w.player[1] + dy).floor() as i32,
                w.player[2].floor() as i32,
            ],
        )
    })
}
pub fn route(d: &Path, slot: u8, w: &World, k: u8) -> io::Result<u8> {
    if (27..30).contains(&slot) && k == 1 {
        if let Some(p) = current(w) {
            if let Some(&(s, _, _)) = w.links.iter().find(|l| l.2 == p) {
                return Ok(s);
            }
        }
    }
    gates::destination(d, slot, k)
}
fn scaled(p: P, inbound: bool) -> io::Result<P> {
    let axis = |x: i32| {
        256 + if inbound {
            (x - 256).div_euclid(8)
        } else {
            (x - 256) * 8
        }
    };
    let q = [axis(p[0]), p[1], axis(p[2])];
    if !(0..X).contains(&q[0]) || !(0..Z).contains(&q[2]) {
        return Err(io::Error::other("outside 8:1 map"));
    }
    Ok(q)
}
fn valid(w: &World, [x, y, z]: P) -> bool {
    if !(2..X - 3).contains(&x) || !(2..Y - 3).contains(&y) || !(2..Z - 2).contains(&z) {
        return false;
    }
    // New frames only occupy air. Both sides have a walkable, dry landing.
    for i in -1..=2 {
        for a in -1..=3 {
            if w.get(x + i, y + a, z) != 0 {
                return false;
            }
        }
        for j in [-1, 1] {
            if (0..=2).any(|a| w.get(x + i, y + a, z + j) != 0) {
                return false;
            }
        }
        for j in -1..=1 {
            let b = w.get(x + i, y - 2, z + j);
            if !crate::content::solid(b) || b == 121 || w.get(x + i, y - 1, z + j) != 0 {
                return false;
            }
        }
    }
    !w.objects.iter().any(|o| {
        let p = o.p;
        (p[0] as i32 - x).abs() <= 3 && (p[2] as i32 - z).abs() <= 2
    })
}
fn pick(w: &World, [x, y, z]: P, inbound: bool, used: &[Link], region: u8) -> io::Result<P> {
    let mut best = None;
    for r in 0i32..=1 {
        for i in -r..=r {
            for j in -r..=r {
                if i.abs().max(j.abs()) != r {
                    continue;
                }
                for h in 2..Y - 2 {
                    let q = [x + i, h, z + j];
                    if portal(w, q) != Some(q)
                        || used.iter().any(|l| {
                            if inbound {
                                l.2 == q
                            } else {
                                l.0 == region && l.1 == q
                            }
                        })
                    {
                        continue;
                    }
                    let cost = (h - y).abs() + 3 * (i.abs() + j.abs());
                    if best.map_or(true, |(old, _)| cost < old) {
                        best = Some((cost, q))
                    }
                }
            }
        }
    }
    if let Some((_, p)) = best {
        return Ok(p);
    }
    for r in 0i32..=10 {
        for i in -r..=r {
            for j in -r..=r {
                if i.abs().max(j.abs()) != r {
                    continue;
                }
                for dh in 0..Y {
                    for h in [y + dh, y - dh] {
                        let q = [x + i, h, z + j];
                        if valid(w, q) {
                            return Ok(q);
                        }
                    }
                }
            }
        }
    }
    Err(io::Error::other("no safe portal site"))
}
pub fn arrive(w: &mut World, src: &World, from: u8, to: u8) -> io::Result<()> {
    let inbound = (27..30).contains(&to);
    if !inbound && !(27..30).contains(&from) {
        return gates::arrival(w, to >= 27);
    }
    let Some(p) = current(src) else {
        return gates::arrival(w, to >= 27);
    };
    let region = if inbound { from } else { to };
    let links = if inbound { &w.links } else { &src.links };
    let paired = links
        .iter()
        .find(|l| l.0 == region && if inbound { l.1 == p } else { l.2 == p })
        .map(|l| if inbound { l.2 } else { l.1 });
    // The original 0.35 emergency exit remains usable on old maps.
    if !inbound && p == [256, 14, 252] && paired.is_none() {
        return gates::arrival(w, false);
    }
    let q = if let Some(q) = paired.filter(|&q| portal(w, q) == Some(q)) {
        q
    } else {
        pick(w, scaled(p, inbound)?, inbound, links, region)?
    };
    let [x, y, z] = q;
    if portal(w, q).is_none() {
        for i in -1..=2 {
            for j in [-1, 1] {
                w.set(x + i, y - 1, z + j, 56);
            }
        }
        for i in -1..=2 {
            for j in -1..=3 {
                w.set(
                    x + i,
                    y + j,
                    z,
                    if i == -1 || i == 2 || j == -1 || j == 3 {
                        56
                    } else {
                        115
                    },
                );
            }
        }
    }
    if inbound {
        w.links.retain(|l| !(l.0 == region && l.1 == p) && l.2 != q);
        if w.links.len() >= 128 {
            return Err(io::Error::other("128 links full"));
        }
        w.links.push((region, p, q));
    }
    let along = at(w, q) == 115;
    for dist in [4, 3, 2, 1] {
        for side in [1, -1] {
            let offset = dist * side;
            let (a, b) = if along {
                (x, z + offset)
            } else {
                (x + offset, z)
            };
            for h in [y, y - 1, y + 1] {
                let pos = [a as f32 + 0.5, h as f32, b as f32 + 0.5];
                if !World::inside(a, h, b)
                    || !(1..Y - 1).contains(&h)
                    || !crate::content::solid(w.get(a, h - 1, b))
                    || w.get(a, h, b) != 0
                    || w.get(a, h + 1, b) != 0
                    || w.blocked(pos)
                    || w.actor_blocks_player(pos)
                {
                    continue;
                }
                let yaw = if along {
                    if side == 1 {
                        0.
                    } else {
                        std::f32::consts::PI
                    }
                } else {
                    -std::f32::consts::FRAC_PI_2 * side as f32
                };
                w.player = [pos[0], pos[1], pos[2], yaw, -0.08];
                w.dirty = true;
                println!("PAIR_8X {:?} -> {:?} region={}", p, q, region);
                return Ok(());
            }
        }
    }
    Err(io::Error::other("blocked portal"))
}
pub fn hint(w: &World) -> String {
    if gates::kind(w.seed) == 1 {
        if let Some((_, _, p)) = w
            .links
            .iter()
            .filter(|l| portal(w, l.2) == Some(l.2))
            .min_by_key(|l| {
                (l.2[0] - w.player[0] as i32).pow(2) + (l.2[2] - w.player[2] as i32).pow(2)
            })
        {
            return format!("RETURN GATE  X {} Y {} Z {}", p[0], p[1], p[2]);
        }
    }
    "RETURN GATE  X 256  Y 14  Z 252".into()
}
pub fn test(d: &Path) -> io::Result<()> {
    for x in 0..512 {
        let p = scaled([x, 14, x], true)?;
        let q = scaled(p, false)?;
        assert!((0..=7).contains(&(x - q[0])));
    }
    assert!(scaled([400, 14, 280], false).is_err());
    let mut net = World::load(&crate::storage::slot_path(d, 27))?;
    let mut surface = World::load(&crate::storage::slot_path(d, 0))?;
    let first = net.links[0];
    for x in [311, 306] {
        for i in 0..2 {
            for j in 0..3 {
                surface.set(x + i, 14 + j, 247, 115);
            }
        }
        surface.player = [x as f32 + 0.5, 14., 247.5, 0., 0.];
        arrive(&mut net, &surface, 0, 27)?;
        let dst = net.links.last().unwrap().2;
        if x == 311 {
            assert_eq!(dst[0], 262);
            assert_eq!(dst[2], 254);
        }
        net.player = [
            dst[0] as f32 + 1.5,
            dst[1] as f32 + 1.,
            dst[2] as f32 + 0.5,
            0.,
            0.,
        ];
        assert_eq!(route(d, 27, &net, 1)?, 0);
        arrive(&mut surface, &net, 27, 0)?;
        assert_eq!(surface.player[0] as i32, x);
    }
    assert_eq!(net.links.len(), 3);
    assert_ne!(net.links[1].2, net.links[2].2);
    assert_eq!(net.links[0], first);
    let p = d.join("pairs.bin");
    net.save(&p)?;
    assert_eq!(World::load(&p)?.links, net.links);
    assert_eq!(scaled([266, 14, 256], false)?, [336, 14, 256]);
    let mut blocked = World::blank(0);
    blocked.blocks.fill(5);
    assert!(pick(&blocked, [256, 14, 256], false, &[], 0).is_err());
    assert!(blocked.blocks.iter().all(|v| *v == 5));
    println!("V036_PAIR_8X_NEGATIVE_ROUNDTRIP_COLLISION_RELOAD_NO_OVERWRITE_PASS");
    Ok(())
}
