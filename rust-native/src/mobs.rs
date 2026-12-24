use crate::world::{World, X, Y, Z};
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Arrow {
    pub pos: [f32; 3],
    pub velocity: [f32; 3],
    pub ttl: f32,
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Combat {
    pub fuse: [f32; crate::actors::MAX_ACTORS],
    pub shot: [f32; crate::actors::MAX_ACTORS],
    pub arrows: Vec<Arrow>,
}
pub const BYTES: usize = 12 + crate::actors::MAX_ACTORS * 8 + 16 * 28;
pub fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}
impl World {
    pub fn visible(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let d = distance(a, b);
        let steps = (d * 12.).ceil().max(1.) as usize;
        for i in 1..=steps {
            let p =
                std::array::from_fn::<_, 3, _>(|k| a[k] + (b[k] - a[k]) * i as f32 / steps as f32);
            let cell = p.map(|v| v.floor() as i32);
            if self.shape_collides(
                self.get(cell[0], cell[1], cell[2]),
                cell,
                p.map(|v| v - 0.002),
                p.map(|v| v + 0.002),
            ) {
                return false;
            }
        }
        true
    }
    pub fn tick_mob_combat(&mut self, dt: f32) -> bool {
        if !self.bag.enabled {
            return false;
        }
        let dt = dt.clamp(0., 0.05);
        let target = [self.player[0], self.player[1] + 0.9, self.player[2]];
        let old_health = self.health;
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let eye = [a.pos[0], a.pos[1] + a.height() * 0.8, a.pos[2]];
            let d = distance(eye, target);
            let sees = matches!(a.kind, 0 | 1)
                && d < 15.
                && a.health > 0
                && !self.creative
                && self.visible(eye, target);
            self.combat.shot[i] = (self.combat.shot[i] - dt).max(0.);
            if a.kind == 0 {
                if sees && (d < 2.5 || self.combat.fuse[i] > 0. && d < 6.) {
                    self.combat.fuse[i] += dt;
                } else {
                    self.combat.fuse[i] = 0.;
                }
                if self.combat.fuse[i] >= 1.5 {
                    let center = [a.pos[0], a.pos[1] + 0.5, a.pos[2]];
                    self.combat.fuse[i] = 0.;
                    self.actors[i].health = 0;
                    self.actors[i].respawn = 60.;
                    self.explode(center);
                    println!("CREEPER_EXPLODE power=3 fuse=1.5 terrain=subset");
                }
            } else {
                self.combat.fuse[i] = 0.;
            }
            let a = &self.actors[i];
            if a.kind == 1
                && sees
                && d < 15.
                && d > 0.5
                && self.combat.shot[i] == 0.
                && self.combat.arrows.len() < 16
            {
                let speed = 12.;
                let flight = d / speed;
                let mut v = std::array::from_fn(|k| (target[k] - eye[k]) / d * speed);
                v[1] += 0.5 * 9.8 * flight;
                self.combat.arrows.push(Arrow {
                    pos: eye,
                    velocity: v,
                    ttl: 5.,
                });
                self.combat.shot[i] = 3.;
                println!("SKELETON_ARROW interval=3 range=15");
            }
        }
        let mut arrows = std::mem::take(&mut self.combat.arrows);
        for a in &mut arrows {
            a.ttl = (a.ttl - dt).max(0.);
            a.velocity[1] -= 9.8 * dt;
            let next = std::array::from_fn(|k| a.pos[k] + a.velocity[k] * dt);
            if !self.visible(a.pos, next)
                || next[1] < 0.
                || next[1] >= Y as f32
                || next[0] < 0.
                || next[0] >= X as f32
                || next[2] < 0.
                || next[2] >= Z as f32
            {
                a.ttl = 0.;
                continue;
            }
            let steps = (distance(a.pos, next) * 20.).ceil().max(1.) as usize;
            for i in 1..=steps {
                let p = std::array::from_fn::<_, 3, _>(|k| {
                    a.pos[k] + (next[k] - a.pos[k]) * i as f32 / steps as f32
                });
                if !self.creative
                    && (p[0] - self.player[0]).abs() < 0.3
                    && (p[2] - self.player[2]).abs() < 0.3
                    && p[1] > self.player[1]
                    && p[1] < self.player[1] + 1.8
                {
                    self.defend(3, [p[0] - a.velocity[0], p[1], p[2] - a.velocity[2]]);
                    a.ttl = 0.;
                    break;
                }
            }
            a.pos = next;
        }
        arrows.retain(|a| a.ttl > 0.);
        self.combat.arrows = arrows;
        if self.health == 0 {
            self.return_home();
            self.combat.arrows.clear();
        }
        self.health != old_health
    }
    pub fn explode(&mut self, c: [f32; 3]) {
        // Bounded native approximation. Water shields terrain; containers/linked supports stay intact.
        let wet = self.water_at(c);
        let target = [self.player[0], self.player[1] + 0.9, self.player[2]];
        let d = distance(c, target);
        if !self.creative && d < 6. && self.visible(c, target) {
            let impact = 1. - d / 6.;
            let damage = (((impact * impact + impact) * 0.5 * 42.) + 1.).min(20.) as u8;
            self.defend(damage, c);
        }
        if !wet {
            let p = c.map(|v| v.floor() as i32);
            let mut edits = Vec::new();
            for y in p[1] - 2..=p[1] + 2 {
                for z in p[2] - 2..=p[2] + 2 {
                    for x in p[0] - 2..=p[0] + 2 {
                        let q = [x, y, z];
                        if y <= 0 || distance(c, q.map(|n| n as f32 + 0.5)) > 2.5 {
                            continue;
                        }
                        let b = self.get(x, y, z);
                        if !matches!(b, 1 | 2 | 4 | 5 | 6 | 8 | 12)
                            || matches!(self.get(x, y + 1, z), 20..=22)
                        {
                            continue;
                        }
                        if self.objects.iter().any(|o| {
                            o.cells().iter().any(|(cell, _)| {
                                cell[0] == x && cell[2] == z && (cell[1] == y || cell[1] == y + 1)
                            })
                        }) {
                            continue;
                        }
                        edits.push(q);
                    }
                }
            }
            for q in edits {
                self.set(q[0], q[1], q[2], 0);
                let chunk = [q[0] / 16, q[2] / 16];
                if !self.visual_edits.contains(&chunk) {
                    self.visual_edits.push(chunk)
                }
            }
        }
        self.dirty = true;
    }
}
pub fn encode(c: &Combat) -> Result<Vec<u8>, &'static str> {
    if c.arrows.len() > 16 {
        return Err("too many arrows");
    }
    let mut out = b"BRKAI001".to_vec();
    out.extend_from_slice(&[c.arrows.len() as u8, 0, 0, 0]);
    for i in 0..crate::actors::MAX_ACTORS {
        for v in [c.fuse[i], c.shot[i]] {
            out.extend_from_slice(&v.to_le_bytes())
        }
    }
    for i in 0..16 {
        let a = c.arrows.get(i).copied().unwrap_or_default();
        for v in a.pos.into_iter().chain(a.velocity).chain([a.ttl]) {
            out.extend_from_slice(&v.to_le_bytes())
        }
    }
    decode(&out)?;
    Ok(out)
}
pub fn decode(b: &[u8]) -> Result<Combat, &'static str> {
    if ![BYTES, 652, 556].contains(&b.len())
        || &b[..8] != b"BRKAI001"
        || b[8] > 16
        || b[9..12] != [0; 3]
    {
        return Err("invalid combat header");
    }
    let mut c = Combat::default();
    let mut n = 12;
    let mut f = || {
        let v = f32::from_le_bytes(b[n..n + 4].try_into().unwrap());
        n += 4;
        v
    };
    for i in 0..(b.len() - 12 - 16 * 28) / 8 {
        c.fuse[i] = f();
        c.shot[i] = f();
        if !c.fuse[i].is_finite()
            || !(0.0..1.5).contains(&c.fuse[i])
            || !c.shot[i].is_finite()
            || !(0.0..=3.0).contains(&c.shot[i])
        {
            return Err("invalid mob timer");
        }
    }
    for i in 0..16 {
        let mut a = Arrow::default();
        for v in &mut a.pos {
            *v = f()
        }
        for v in &mut a.velocity {
            *v = f()
        }
        a.ttl = f();
        if a.pos
            .iter()
            .chain(a.velocity.iter())
            .chain([&a.ttl])
            .any(|v| !v.is_finite())
        {
            return Err("invalid projectile float");
        }
        if i < (b[8] as usize) {
            if !(0.0..=5.0).contains(&a.ttl)
                || a.velocity.iter().any(|v| v.abs() > 50.)
                || a.pos[0] < 0.
                || a.pos[0] >= X as f32
                || a.pos[2] < 0.
                || a.pos[2] >= Z as f32
                || a.pos[1] < 0.
                || a.pos[1] >= Y as f32
            {
                return Err("invalid projectile bounds");
            }
            c.arrows.push(a)
        }
    }
    Ok(c)
}
