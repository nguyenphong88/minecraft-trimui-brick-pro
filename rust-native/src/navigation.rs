//! Bounded local routes: 13x13 cells/96 expanded nodes, one-block steps, no global world scan.
use crate::{actors::Actor, world::World};
#[derive(Clone, Copy, Default, Debug)]
pub struct Route {
    pub next: [f32; 3],
    pub ttl: f32,
    pub memory: f32,
    pub head: f32,
    pub last: [f32; 3],
}
fn stand(w: &World, a: &Actor, x: i32, y: i32, z: i32) -> Option<[f32; 3]> {
    for sy in [y, y + 1, y - 1] {
        let p = [x as f32 + 0.5, sy as f32, z as f32 + 0.5];
        if !crate::actors::solid(w, p, a.radius(), a.height())
            && crate::actors::solid(w, [p[0], p[1] - 0.09, p[2]], a.radius(), 0.05)
            && !w.water_at(p)
        {
            return Some(p);
        }
    }
    None
}
pub fn direction(w: &World, a: &Actor, r: &mut Route, target: [f32; 3], dt: f32) -> [f32; 2] {
    r.ttl = (r.ttl - dt).max(0.);
    let d2 = (r.next[0] - a.pos[0]).powi(2) + (r.next[2] - a.pos[2]).powi(2);
    if r.ttl == 0. || d2 < 0.0016 || crate::actors::solid(w, r.next, a.radius(), a.height()) {
        let sx = a.pos[0].floor() as i32;
        let sz = a.pos[2].floor() as i32;
        let start = [sx, a.pos[1].round() as i32, sz];
        let mut nodes = Vec::with_capacity(96);
        nodes.push((start, usize::MAX));
        let mut seen = [false; 169];
        seen[84] = true;
        let mut head = 0;
        let mut best = 0;
        let mut score = (target[0] - a.pos[0]).powi(2) + (target[2] - a.pos[2]).powi(2);
        while head < nodes.len() && head < 96 {
            let (q, _) = nodes[head];
            for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let x = q[0] + dx;
                let z = q[2] + dz;
                if (x - sx).abs() > 6 || (z - sz).abs() > 6 {
                    continue;
                }
                let k = ((z - sz + 6) * 13 + x - sx + 6) as usize;
                if seen[k] {
                    continue;
                }
                if let Some(p) = stand(w, a, x, q[1], z) {
                    seen[k] = true;
                    if nodes.len() >= 96 {
                        continue;
                    }
                    let n = nodes.len();
                    nodes.push(([x, p[1] as i32, z], head));
                    let d = (target[0] - p[0]).powi(2) + (target[2] - p[2]).powi(2);
                    if d < score {
                        best = n;
                        score = d
                    }
                }
            }
            head += 1;
        }
        while best > 0 && nodes[best].1 != 0 {
            best = nodes[best].1
        }
        r.next = if best == 0 {
            a.pos
        } else {
            nodes[best].0.map(|x| x as f32)
        };
        if best > 0 {
            r.next[0] += 0.5;
            r.next[2] += 0.5;
        }
        r.ttl = 0.4;
    }
    let dx = r.next[0] - a.pos[0];
    let dz = r.next[2] - a.pos[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.04 {
        [0., 0.]
    } else {
        [dx / len, dz / len]
    }
}
pub fn self_test() -> Result<(), String> {
    let mut w = World::generate(4040);
    w.blocks.fill(0);
    for x in 30..65 {
        for z in 30..65 {
            w.set(x, 9, z, 3);
        }
    }
    let mut a = w.actors[7].clone();
    a.pos = [45.5, 10., 45.5];
    for z in 41..=48 {
        for y in 10..13 {
            w.set(47, y, z, 3);
        }
    }
    let target = [50.5, 10., 45.5];
    let mut r = Route::default();
    let mut moved = 0.;
    for _ in 0..500 {
        let v = direction(&w, &a, &mut r, target, 0.05);
        let p = [a.pos[0] + v[0] * 0.05, a.pos[1], a.pos[2] + v[1] * 0.05];
        // Apply the same axis-separated collision as the real actor mainloop.
        for axis in [0, 2] {
            let mut q = a.pos;
            q[axis] = p[axis];
            if !crate::actors::solid(&w, q, a.radius(), a.height()) {
                moved += (q[axis] - a.pos[axis]).abs();
                a.pos = q;
            }
        }
        assert!(!crate::actors::solid(&w, a.pos, a.radius(), a.height()));
    }
    assert!(
        (a.pos[0] - target[0]).abs() < 1. && (a.pos[2] - target[2]).abs() < 1.,
        "route did not detour wall: {:?}",
        a.pos
    );
    assert!(moved > 6.);
    // Closed high wall and abyss cannot become traversable just because a target exists.
    for z in 30..65 {
        for y in 10..14 {
            w.set(52, y, z, 3);
        }
    }
    a.pos = [50.5, 10., 45.5];
    r = Route::default();
    for _ in 0..100 {
        let v = direction(&w, &a, &mut r, [55.5, 10., 45.5], 0.05);
        a.pos[0] += v[0] * 0.05;
        a.pos[2] += v[1] * 0.05;
        assert!(a.pos[0] < 51.8)
    }

    // Exercise the real actor tick, steering and peer collision, not only route selection.
    let mut sim = World::generate(4040);
    sim.blocks.fill(0);
    for x in 35..65 {
        for z in 35..65 {
            sim.set(x, 9, z, 3);
        }
    }
    sim.player = [55.5, 10., 45.5, 0., 0.];
    sim.game_time = 350.;
    sim.bag.enabled = true;
    sim.enable_economy();
    let mut mob = sim.actors[7].clone();
    mob.kind = 3;
    mob.pos = [45.5, 10., 45.5];
    mob.yaw = 0.;
    sim.actors = vec![mob];
    for _ in 0..100 {
        let before = sim.actors[0].clone();
        let neck = sim.routes[0].head;
        sim.tick_actors(0.05);
        assert!((sim.routes[0].head - neck).abs() <= 0.0751);
        let a = &sim.actors[0];
        let turn = (a.yaw - before.yaw)
            .sin()
            .atan2((a.yaw - before.yaw).cos())
            .abs();
        assert!(turn <= 0.3001);
        let dx = a.pos[0] - before.pos[0];
        let dz = a.pos[2] - before.pos[2];
        assert!(
            dx * (-a.yaw.sin()) + dz * (-a.yaw.cos()) >= -0.0001,
            "walking backward"
        );
        assert!(!crate::actors::solid(&sim, sim.actors[0].pos, 0.3, 1.9));
    }
    assert!(
        sim.actors[0].pos[0] > 48.,
        "real chase failed: {:?}",
        sim.actors[0].pos
    );
    let a = &sim.actors[0];
    assert!((a.yaw + std::f32::consts::FRAC_PI_2).sin().abs() < 0.2);
    let q = sim.actors[0].clone();
    sim.actors.push(q);
    sim.actors[1].pos[2] += 0.8;
    for _ in 0..100 {
        sim.tick_actors(0.05);
        let a = &sim.actors[0];
        let b = &sim.actors[1];
        assert!(
            (a.pos[0] - b.pos[0]).abs() >= 0.59 || (a.pos[2] - b.pos[2]).abs() >= 0.59,
            "peer overlap"
        );
    }
    println!("V017_REAL_MOB_TICK_CHASE_FACING_PEER_COLLISION_PASS");
    println!("V017_BOUNDED_NAV96_WALL_DETOUR_CLOSED_WALL_NO_TELEPORT_PASS");
    Ok(())
}
