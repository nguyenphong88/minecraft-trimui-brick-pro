pub fn relative_head(target: f32, body: f32) -> f32 {
    (target - body)
        .sin()
        .atan2((target - body).cos())
        .clamp(-0.6, 0.6)
}
pub fn turn_toward(body: f32, target: f32, dt: f32) -> f32 {
    let delta = (target - body).sin().atan2((target - body).cos());
    (body + delta.clamp(-6. * dt, 6. * dt))
        .sin()
        .atan2((body + delta.clamp(-6. * dt, 6. * dt)).cos())
}
use crate::{
    content::STACK_MAX,
    world::{World, X, Y, Z},
};
pub const MAX_ACTORS: usize = 32;
pub const BYTES: usize = 1 + MAX_ACTORS * 40;
#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    pub young: u8,
    pub rest: u8,
    pub kind: u8,
    pub health: u8,
    pub pos: [f32; 3],
    pub vy: f32,
    pub phase: f32,
    pub cooldown: f32,
    pub respawn: f32,
    pub yaw: f32,
    pub walk: f32,
}
impl Actor {
    pub fn max_health(&self) -> u8 {
        match self.kind {
            6 => 4,
            7 => 6,
            8 => 12,
            0 => 20,
            4 => 8,
            1 => 20,
            5 | 9 | 10 => 10,
            _ => 20,
        }
    }
    pub fn scale(&self) -> f32 {
        if self.young > 0 {
            0.58
        } else {
            1.
        }
    }
    pub fn height(&self) -> f32 {
        self.scale()
            * match self.kind {
                9 | 10 => 1.45,
                0 => 1.7,
                1 => 1.99,
                2 | 3 => 1.9,
                4 => 1.3,
                5 => 0.9,
                7 => 0.86,
                8 => 0.64,
                _ => 0.8,
            }
    }
    pub fn radius(&self) -> f32 {
        self.scale()
            * match self.kind {
                9 | 10 => 0.45,
                0 => 0.3,
                1 => 0.3,
                2 | 3 => 0.3,
                4 | 5 | 8 => 0.45,
                _ => 0.3,
            }
    }
    pub fn name(&self) -> &'static str {
        match self.kind {
            0 => "CREEPER",
            1 => "SKELETON",
            2 => "VILLAGER",
            3 => "ZOMBIE",
            4 => "SHEEP",
            5 => "PIG",
            7 => "RIVER HARE",
            8 => "CAVE BEETLE",
            9 => "MEADOW COW",
            10 => &crate::addons::active().herd.name,
            _ => "CHICKEN",
        }
    }
}
fn random(mut a: u64) -> u64 {
    a ^= a >> 30;
    a = a.wrapping_mul(0xbf58476d1ce4e5b9);
    a ^= a >> 27;
    a = a.wrapping_mul(0x94d049bb133111eb);
    a ^ (a >> 31)
}
fn point(w: &World, index: usize, salt: u64) -> [f32; 3] {
    for attempt in 0..256u64 {
        let h = random(w.seed ^ (index as u64 * 7919) ^ salt.wrapping_mul(104729) ^ attempt);
        let x = (w.spawn[0] as i32 + (h % 35) as i32 - 17).clamp(2, X - 3);
        let z = (w.spawn[2] as i32 + ((h >> 8) % 35) as i32 - 17).clamp(2, Z - 3);
        let y = w.top(x, z);
        let distance =
            (x as f32 + 0.5 - w.player[0]).powi(2) + (z as f32 + 0.5 - w.player[2]).powi(2);
        if distance > 36.
            && matches!(
                w.get(x, y, z),
                1 | 2 | 3 | 4 | 12 | 67 | 68 | 70 | 71 | 79 | 80
            )
        {
            return [x as f32 + 0.5, (y + 1) as f32, z as f32 + 0.5];
        }
    }
    [2.5, (w.top(2, 2) + 1) as f32, 2.5]
}

pub fn safe_hostile_point(w: &World, index: usize, salt: u64) -> Option<[f32; 3]> {
    for attempt in 0..256u64 {
        let h = random(w.seed ^ (index as u64 * 7919) ^ salt.wrapping_mul(104729) ^ attempt);
        let x = (w.player[0] as i32 + (h % 97) as i32 - 48).clamp(2, X - 3);
        let z = (w.player[2] as i32 + ((h >> 8) % 97) as i32 - 48).clamp(2, Z - 3);
        let y = w.top(x, z) + 1;
        let p = [x as f32 + 0.5, y as f32, z as f32 + 0.5];
        if (p[0] - w.player[0]).hypot(p[2] - w.player[2]) < 24.
            || (p[0] - w.spawn[0]).hypot(p[2] - w.spawn[2]) < 16.
            || y >= Y - 3
            || !matches!(
                w.get(x, y - 1, z),
                1 | 2 | 3 | 4 | 12 | 67 | 68 | 70 | 71 | 79 | 80
            )
            || w.blocked(p)
        {
            continue;
        }
        if w.objects
            .iter()
            .any(|o| o.kind == 18 && (o.p[0] - x).abs() < 16 && (o.p[2] - z).abs() < 16)
        {
            continue;
        }
        if w.lights
            .iter()
            .any(|l| (l[0] - x).abs() + (l[1] - y).abs() + (l[2] - z).abs() <= 8)
        {
            continue;
        }
        if crate::realms::realm(w) != 1
            && (w.game_time < 300. || w.game_time >= 540.)
            && !w.sheltered([p[0], p[1] + 2., p[2]])
        {
            continue;
        }
        if w.actors.iter().enumerate().any(|(j, a)| {
            j != index
                && a.health > 0
                && overlaps(
                    a,
                    [p[0] - 0.3, p[1], p[2] - 0.3],
                    [p[0] + 0.3, p[1] + 1.9, p[2] + 0.3],
                )
        }) {
            continue;
        }
        return Some(p);
    }
    None
}
impl World {
    pub fn prepare_hostile_spawns(&mut self) {
        for i in 0..self.actors.len() {
            if matches!(self.actors[i].kind, 0 | 1 | 3) {
                if let Some(p) = safe_hostile_point(self, i, 0) {
                    self.actors[i].pos = p;
                    self.actors[i].health = self.actors[i].max_health();
                } else {
                    self.actors[i].health = 0;
                    self.actors[i].respawn = 5.;
                }
            }
        }
        self.dirty = true;
        println!("V020_SAFE_HOSTILE_SPAWNS night_light_player24_bed16=true");
    }
}
pub fn initial(w: &World) -> Vec<Actor> {
    (0..12)
        .map(|i| {
            let kind = match i {
                0..=3 => 0,
                4 | 5 => 1,
                6 => 2,
                7 => 3,
                8 | 11 => 4,
                9 => 5,
                _ => 6,
            };
            Actor {
                young: 0,
                rest: 0,
                kind,
                health: match kind {
                    6 => 4,
                    0 => 20,
                    4 => 8,
                    1 => 20,
                    5 | 9 | 10 => 10,
                    _ => 20,
                },
                pos: point(w, i, 0),
                vy: 0.,
                phase: (i as f32).rem_euclid(std::f32::consts::TAU),
                cooldown: 0.,
                respawn: 0.,
                yaw: 0.,
                walk: 0.,
            }
        })
        .collect()
}
pub(crate) fn solid(w: &World, p: [f32; 3], radius: f32, height: f32) -> bool {
    if p[0] < radius
        || p[0] > X as f32 - radius
        || p[2] < radius
        || p[2] > Z as f32 - radius
        || p[1] < 1.
    {
        return true;
    }
    for y in (p[1] + 0.001).floor() as i32..=(p[1] + height).floor() as i32 {
        for z in (p[2] - radius).floor() as i32..=(p[2] + radius).floor() as i32 {
            for x in (p[0] - radius).floor() as i32..=(p[0] + radius).floor() as i32 {
                if w.shape_collides(
                    w.get(x, y, z),
                    [x, y, z],
                    [p[0] - radius, p[1], p[2] - radius],
                    [p[0] + radius, p[1] + height, p[2] + radius],
                ) {
                    return true;
                }
            }
        }
    }
    false
}
pub fn overlaps(a: &Actor, min: [f32; 3], max: [f32; 3]) -> bool {
    a.health > 0
        && a.pos[0] + a.radius() > min[0]
        && a.pos[0] - a.radius() < max[0]
        && a.pos[2] + a.radius() > min[2]
        && a.pos[2] - a.radius() < max[2]
        && a.pos[1] + a.height() > min[1]
        && a.pos[1] < max[1]
}
// Horizontal movement blocks approaching the player, but permits escape from old overlaps.
fn player_obstructs(w: &World, a: &Actor, next: [f32; 3]) -> bool {
    let p = w.player;
    let extent = a.radius() + 0.28;
    if next[1] >= p[1] + 1.75 || next[1] + a.height() <= p[1] {
        return false;
    }
    let depth = |v: [f32; 3]| (extent - (v[0] - p[0]).abs()).min(extent - (v[2] - p[2]).abs());
    depth(next) > 0. && depth(next) > depth(a.pos).max(0.)
}
impl World {
    pub fn actor_blocks_player(&self, next: [f32; 3]) -> bool {
        let current = [self.player[0], self.player[1], self.player[2]];
        self.actors.iter().any(|a| {
            if a.health == 0 || next[1] >= a.pos[1] + a.height() || next[1] + 1.75 <= a.pos[1] {
                return false;
            }
            let extent = a.radius() + 0.28;
            let depth = |p: [f32; 3]| {
                (extent - (p[0] - a.pos[0]).abs()).min(extent - (p[2] - a.pos[2]).abs())
            };
            depth(next) > 0. && depth(next) > depth(current).max(0.)
        })
    }
}
pub fn ray_box(eye: [f32; 3], dir: [f32; 3], min: [f32; 3], max: [f32; 3]) -> Option<f32> {
    let (mut near, mut far) = (0f32, 6f32);
    for i in 0..3 {
        if dir[i].abs() < 1e-7 {
            if eye[i] < min[i] || eye[i] > max[i] {
                return None;
            }
        } else {
            let a = (min[i] - eye[i]) / dir[i];
            let b = (max[i] - eye[i]) / dir[i];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
    }
    Some(near)
}
impl World {
    pub fn actor_target(&self, eye: [f32; 3], dir: [f32; 3], range: f32) -> Option<usize> {
        let block = self
            .ray(eye, dir)
            .and_then(|(p, _)| ray_box(eye, dir, p.map(|n| n as f32), p.map(|n| n as f32 + 1.)))
            .unwrap_or(range);
        let mut closest = range.min(block);
        let mut found = None;
        for (i, a) in self.actors.iter().enumerate() {
            if a.health == 0 {
                continue;
            }
            if let Some(t) = ray_box(
                eye,
                dir,
                [a.pos[0] - a.radius(), a.pos[1], a.pos[2] - a.radius()],
                [
                    a.pos[0] + a.radius(),
                    a.pos[1] + a.height(),
                    a.pos[2] + a.radius(),
                ],
            ) {
                if t < closest {
                    closest = t;
                    found = Some(i)
                }
            }
        }
        found
    }
    pub fn strike_legacy(&mut self, index: usize) -> Result<&'static str, &'static str> {
        self.hit_power(index, None, false)
    }
    fn hit_power(
        &mut self,
        index: usize,
        ranged: Option<u8>,
        critical: bool,
    ) -> Result<&'static str, &'static str> {
        let a = self.actors.get(index).ok_or("NO CREATURE")?;
        if a.health == 0 {
            return Err("NO CREATURE");
        }
        if a.kind == 2 {
            return Err("VILLAGER - PRESS B TO TRADE");
        }
        let tool = if ranged.is_some() {
            None
        } else {
            crate::tools::active(self).copied()
        };
        let base_damage = if let Some(power) = ranged {
            power
        } else if self.creative {
            100
        } else if let Some(t) = tool {
            t.damage
                .saturating_add(crate::enchant::melee_bonus(self))
                .saturating_add(crate::alchemy::strength_bonus(self))
        } else if self.tools[2] > 0 {
            3u8.saturating_add(crate::alchemy::strength_bonus(self))
        } else {
            1u8.saturating_add(crate::alchemy::strength_bonus(self))
        };
        let damage = if critical && ranged.is_none() && !self.creative {
            ((base_damage as u16 * 3 + 1) / 2).min(100) as u8
        } else {
            base_damage
        };
        let animal = matches!(a.kind, 4..=7 | 9 | 10);
        let (loot, count) = if a.kind == 4 {
            (29usize, 1u16)
        } else if animal {
            (30usize, 1u16)
        } else if self.bag.enabled && a.kind == 0 {
            (34usize, 1u16)
        } else if self.bag.enabled && a.kind == 1 {
            (35usize, 1u16)
        } else if a.kind == 0 {
            (6usize, 2u16)
        } else {
            (14usize, 1u16)
        };
        if !self.creative
            && !self.bag.enabled
            && a.health <= damage
            && self.inventory[loot] > STACK_MAX - count
        {
            return Err("BAG FULL");
        }
        if let Some(t) = tool {
            crate::tools::wear(
                self,
                if t.kind == crate::tools::Kind::Sword {
                    1
                } else {
                    2
                },
            );
        }
        let a = &mut self.actors[index];
        a.health = a.health.saturating_sub(damage);
        a.cooldown = if matches!(a.kind, 4..=7 | 9 | 10) {
            2.0
        } else {
            0.4
        };
        if !self.creative && !self.bag.enabled && self.tools[2] > 0 {
            self.tools[2] -= 1
        }
        self.dirty = true;
        if a.health == 0 {
            a.respawn = 60.;
            if !self.creative && !(self.life.enabled && matches!(a.kind, 3 | 4 | 6)) {
                self.inventory[loot] += count;
                if self.bag.enabled && a.kind == 1 {
                    self.inventory[36] += 1;
                }
                if self.bag.enabled && a.kind == 4 {
                    self.inventory[30] += 1;
                }
            }
            Ok(if self.bag.enabled && !self.creative && !animal {
                "MOB DEFEATED - LOOT ADDED"
            } else if self.creative {
                "CREATURE DEFEATED"
            } else if animal {
                "ANIMAL DEFEATED"
            } else if a.kind == 0 {
                "COLLECTED 2 LEAVES"
            } else {
                "COLLECTED 1 COAL"
            })
        } else {
            Ok("HIT")
        }
    }
    pub fn tick_actors(&mut self, dt: f32) -> bool {
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.05)
        } else {
            0.
        };
        self.tick_economy(dt);
        let threats: Vec<[f32; 3]> = self
            .actors
            .iter()
            .filter(|a| {
                a.health > 0
                    && if self.economy.enabled {
                        matches!(a.kind, 3 | 8)
                    } else {
                        matches!(a.kind, 0 | 1 | 3 | 8)
                    }
            })
            .map(|a| a.pos)
            .collect();
        let mut peers: Vec<_> = self
            .actors
            .iter()
            .enumerate()
            .filter(|(_, a)| a.health > 0)
            .map(|(j, a)| (j, a.pos, a.radius()))
            .collect();
        let mut adults = [None; MAX_ACTORS];
        for (slot, a) in adults.iter_mut().zip(&self.actors) {
            if a.health > 0 && a.young == 0 {
                *slot = Some((a.kind, a.pos));
            }
        }
        let mut list = std::mem::take(&mut self.actors);
        let mut hurt = false;
        let mut respawned = false;
        for (i, a) in list.iter_mut().enumerate() {
            if a.health == 0 {
                self.tags[i].clear();
                a.respawn = (a.respawn - dt).max(0.);
                if a.respawn == 0. {
                    if matches!(a.kind, 7 | 8) && (6004040..7004040).contains(&self.seed) {
                        let p = if a.kind == 8 {
                            [154.5 + (i.saturating_sub(11) % 6) as f32 * 7., 14., 96.5]
                        } else {
                            [101.5 + (i % 5) as f32 * 2., 14., 96.5]
                        };
                        if solid(self, p, a.radius(), a.height())
                            || crate::mobs::distance(
                                p,
                                [self.player[0], self.player[1], self.player[2]],
                            ) < 8.
                            || peers
                                .iter()
                                .any(|(_, b, _)| crate::mobs::distance(*b, p) < 1.)
                        {
                            a.respawn = 5.;
                            continue;
                        }
                        a.pos = p;
                    } else if self.life.enabled && matches!(a.kind, 0 | 1 | 3) {
                        if let Some(p) = safe_hostile_point(self, i, self.game_time as u64) {
                            a.pos = p;
                        } else {
                            a.respawn = 5.;
                            continue;
                        }
                    } else {
                        a.pos = point(self, i, self.game_time as u64);
                    }
                    a.young = 0;
                    a.rest = 0;
                    a.health = a.max_health();
                    a.vy = 0.;
                    a.cooldown = 1.
                }
                continue;
            }
            // Freeze distant navigation while retaining nearby combat and trader timers.
            if self.economy.enabled
                && (a.pos[0] - self.player[0]).powi(2) + (a.pos[2] - self.player[2]).powi(2)
                    > 48. * 48.
                && a.vy == 0.
            {
                a.cooldown = (a.cooldown - dt).max(0.);
                continue;
            }
            a.phase = (a.phase + dt * 0.7).rem_euclid(std::f32::consts::TAU);
            a.cooldown = (a.cooldown - dt).max(0.);
            if (a.kind == 3 || self.bag.enabled && a.kind == 1)
                && crate::realms::realm(self) != 1
                && !self.raining
                && (self.game_time < 300. || self.game_time >= 540.)
                && a.cooldown == 0.
            {
                let exposed = ((a.pos[1] + a.height()).ceil() as i32..Y)
                    .all(|y| self.get(a.pos[0] as i32, y, a.pos[2] as i32) == 0);
                if exposed {
                    a.health = a.health.saturating_sub(1);
                    a.cooldown = 2.;
                    if a.health == 0 {
                        a.respawn = 60.;
                        continue;
                    }
                }
            }
            let dx = self.player[0] - a.pos[0];
            let dz = self.player[2] - a.pos[2];
            let distance = (dx * dx + dz * dz).sqrt();
            let mut hostile = if self.bag.enabled {
                matches!(a.kind, 0 | 1 | 3 | 8)
                    && !self.creative
                    && distance < 25.
                    && self.visible(
                        [a.pos[0], a.pos[1] + a.height() * 0.8, a.pos[2]],
                        [self.player[0], self.player[1] + 0.9, self.player[2]],
                    )
            } else {
                matches!(a.kind, 1 | 3)
                    && !self.creative
                    && self.game_time >= 300.
                    && self.game_time < 540.
                    && distance < 14.
            };
            if self.economy.enabled && !self.creative && matches!(a.kind, 0 | 1 | 3 | 8) {
                let r = &mut self.routes[i];
                r.memory = (r.memory - dt).max(0.);
                if hostile {
                    r.last = [self.player[0], self.player[1], self.player[2]];
                    r.memory = 6.;
                }
                hostile |= r.memory > 0. && distance < 25.;
            }
            let (mut vx, mut vz) = if hostile && distance > 0.9 {
                (dx / distance * 2.15, dz / distance * 2.15)
            } else if distance > 1.5 {
                (a.phase.sin() * 1.15, a.phase.cos() * 1.15)
            } else {
                (0., 0.)
            };
            if hostile && distance <= 0.9 {
                vx = 0.;
                vz = 0.
            }
            if self.bag.enabled && hostile {
                if a.kind == 0 && distance < 2.5 {
                    vx = 0.;
                    vz = 0.;
                }
                if a.kind == 1 && distance < 10. {
                    let factor = if distance < 4. { -1. } else { 0. };
                    vx = dx / distance.max(0.01) * factor;
                    vz = dz / distance.max(0.01) * factor;
                }
            }
            if matches!(a.kind, 4..=7 | 9 | 10) && distance < 5. && a.cooldown > 0. {
                vx = -(dx / distance.max(0.01)) * 2.4;
                vz = -(dz / distance.max(0.01)) * 2.4;
            }
            let work_target = if a.kind == 2
                && self.economy.enabled
                && self.seed >= 3004040
                && !self.raining
                && (200.0..250.).contains(&self.game_time.rem_euclid(600.))
            {
                let q = if (6004040..7004040).contains(&self.seed) {
                    [96.5 + (i % 3) as f32 * 2., 14., 95.5]
                } else {
                    [
                        92.5 + (i % 4) as f32 * 2.,
                        14.,
                        if i < 4 { 92.5 } else { 100.5 },
                    ]
                };
                if solid(self, q, a.radius(), a.height()) {
                    None
                } else {
                    Some(q)
                }
            } else if a.kind == 2 && self.economy.enabled {
                self.work_target(i, a.pos)
            } else {
                None
            };
            let working = work_target.is_some()
                && !threats
                    .iter()
                    .any(|p| crate::mobs::distance(*p, a.pos) < 8.);
            if working {
                let p = work_target.unwrap();
                let d = (p[0] - a.pos[0]).hypot(p[2] - a.pos[2]);
                if d > 0.25 {
                    vx = (p[0] - a.pos[0]) / d * 1.5;
                    vz = (p[2] - a.pos[2]) / d * 1.5;
                } else {
                    vx = 0.;
                    vz = 0.;
                }
            }

            if self.bag.enabled && a.kind == 2 {
                if let Some(p) = threats
                    .iter()
                    .filter(|p| crate::mobs::distance(**p, a.pos) < 8.)
                    .min_by(|p, q| {
                        crate::mobs::distance(**p, a.pos)
                            .total_cmp(&crate::mobs::distance(**q, a.pos))
                    })
                {
                    let d = crate::mobs::distance(*p, a.pos).max(0.01);
                    vx = (a.pos[0] - p[0]) / d * 2.5;
                    vz = (a.pos[2] - p[2]) / d * 2.5;
                }
            }
            if self.economy.enabled {
                // Hold a heading for four seconds rather than orbit continuously around the player.
                if !working
                    && !hostile
                    && !(matches!(a.kind, 4..=7 | 9 | 10) && a.cooldown > 0.)
                    && !(a.kind == 2
                        && threats
                            .iter()
                            .any(|p| crate::mobs::distance(*p, a.pos) < 8.))
                {
                    let h = random(self.seed ^ (i as u64 * 7919) ^ (self.game_time / 4.) as u64);
                    let angle = (h % 6283) as f32 * 0.001;
                    if h & 4 == 0 {
                        vx = 0.;
                        vz = 0.;
                    } else {
                        vx = angle.sin() * if a.kind == 2 { 1.3 } else { 1.15 };
                        vz = angle.cos() * if a.kind == 2 { 1.3 } else { 1.15 };
                    }
                }
                // Animals follow visible food only after danger has passed. Keep a personal space radius.
                let mut goal = None;
                if matches!(a.kind, 4..=7 | 9 | 10) && a.cooldown <= 0. {
                    let food = self.bag.active().id;
                    let lure = (a.kind == 10 && food == crate::addons::active().herd.lure)
                        || matches!(
                            (a.kind, food),
                            (4 | 9, 66) | (5, 75 | 76 | 77) | (6, 88 | 78) | (7, 187 | 75)
                        );
                    if let Some(t) = threats
                        .iter()
                        .filter(|p| crate::mobs::distance(**p, a.pos) < 5.)
                        .min_by(|p, q| {
                            crate::mobs::distance(**p, a.pos)
                                .total_cmp(&crate::mobs::distance(**q, a.pos))
                        })
                    {
                        let d = crate::mobs::distance(*t, a.pos).max(0.1);
                        vx = 2.15 * (a.pos[0] - t[0]) / d;
                        vz = 2.15 * (a.pos[2] - t[2]) / d;
                    } else if lure
                        && distance < 10.
                        && (self.player[1] - a.pos[1]).abs() < 3.
                        && self.visible(
                            [a.pos[0], a.pos[1] + 0.65, a.pos[2]],
                            [self.player[0], self.player[1] + 0.8, self.player[2]],
                        )
                    {
                        if distance < 1.7 {
                            vx = 0.;
                            vz = 0.;
                        } else {
                            let speed = if a.kind == 10 {
                                crate::addons::active().herd.speed * 1.85
                            } else {
                                1.85
                            };
                            vx = dx / distance * speed;
                            vz = dz / distance * speed;
                            goal = Some([self.player[0], self.player[1], self.player[2]]);
                        }
                    } else if a.young > 0 {
                        if let Some((_, p)) = adults
                            .iter()
                            .flatten()
                            .filter(|(kind, _)| *kind == a.kind)
                            .min_by(|(_, p), (_, q)| {
                                crate::mobs::distance(*p, a.pos)
                                    .total_cmp(&crate::mobs::distance(*q, a.pos))
                            })
                        {
                            let d = crate::mobs::distance(*p, a.pos);
                            if d > 1.8 && d < 14. {
                                vx = (p[0] - a.pos[0]) * 1.65 / d;
                                vz = (p[2] - a.pos[2]) * 1.65 / d;
                                goal = Some(*p);
                            }
                        }
                    }
                }
                if a.kind == 2
                    && !working
                    && !threats
                        .iter()
                        .any(|p| crate::mobs::distance(*p, a.pos) < 8.)
                    && (self.raining || (300.0..540.0).contains(&self.game_time))
                {
                    if self.sheltered([a.pos[0], a.pos[1] + 1.8, a.pos[2]]) {
                        vx = 0.;
                        vz = 0.;
                    } else if let Some(b) = self
                        .objects
                        .iter()
                        .filter(|o| {
                            o.kind == 18
                                && (o.p[0] - a.pos[0] as i32).abs() < 16
                                && (o.p[2] - a.pos[2] as i32).abs() < 16
                                && self.sheltered([
                                    o.p[0] as f32 + 0.5,
                                    o.p[1] as f32 + 1.8,
                                    o.p[2] as f32 + 0.5,
                                ])
                        })
                        .min_by_key(|o| {
                            (o.p[0] - a.pos[0] as i32).abs() + (o.p[2] - a.pos[2] as i32).abs()
                        })
                    {
                        goal = Some([b.p[0] as f32 + 0.5, b.p[1] as f32, b.p[2] as f32 + 0.5]);
                        vx = 1.6;
                        vz = 0.;
                    }
                }
                let speed = (vx * vx + vz * vz).sqrt();
                if speed > 0.01 && !self.water_at(a.pos) {
                    let target = if let Some(g) = goal {
                        g
                    } else if working {
                        work_target.unwrap()
                    } else if hostile && !(a.kind == 1 && distance < 4.) {
                        self.routes[i].last
                    } else {
                        [
                            a.pos[0] + vx / speed * 5.,
                            a.pos[1],
                            a.pos[2] + vz / speed * 5.,
                        ]
                    };
                    let mut route = self.routes[i];
                    let v = crate::navigation::direction(self, a, &mut route, target, dt);
                    self.routes[i] = route;
                    vx = v[0] * speed;
                    vz = v[1] * speed;
                }
                if vx * vx + vz * vz > 0.0001 {
                    let target = (-vx).atan2(-vz);
                    a.yaw = turn_toward(a.yaw, target, dt);
                    let facing = (target - a.yaw).cos().max(0.);
                    vx *= facing;
                    vz *= facing;
                }
            }
            let oldpos = a.pos;
            // Axis separation slides along walls; stepping cannot climb through the player.
            if a.kind == 7
                && (vx.abs() + vz.abs()) > 0.3
                && a.vy == 0.
                && (a.phase * 9.).sin() > 0.6
                && solid(
                    self,
                    [a.pos[0], a.pos[1] - 0.06, a.pos[2]],
                    a.radius(),
                    0.05,
                )
            {
                a.vy = 3.5;
            }
            for (axis, velocity) in [(0, vx), (2, vz)] {
                if velocity == 0. {
                    continue;
                }
                let mut next = a.pos;
                next[axis] += velocity * dt;
                if player_obstructs(self, a, next)
                    || self.economy.enabled
                        && peers.iter().any(|(j, p, r)| {
                            if *j == i || next[1] >= p[1] + 2. || next[1] + a.height() <= p[1] {
                                return false;
                            }
                            let e = a.radius() + r;
                            let depth = |q: [f32; 3]| {
                                (e - (q[0] - p[0]).abs()).min(e - (q[2] - p[2]).abs())
                            };
                            depth(next) > 0. && depth(next) > depth(a.pos).max(0.)
                        })
                {
                    continue;
                }
                if self.bag.enabled
                    && a.vy == 0.
                    && solid(self, [a.pos[0], a.pos[1] - 0.1, a.pos[2]], a.radius(), 0.05)
                    && !solid(self, [next[0], next[1] - 3., next[2]], a.radius(), 3.)
                {
                    continue;
                }
                if !solid(self, next, a.radius(), a.height()) {
                    a.pos = next;
                } else {
                    next[1] += 1.01;
                    if !solid(self, next, a.radius(), a.height())
                        && !player_obstructs(self, a, next)
                        && solid(self, [next[0], next[1] - 0.08, next[2]], a.radius(), 0.01)
                    {
                        a.pos = next;
                    } else {
                        a.phase = (a.phase + dt * 3.).rem_euclid(std::f32::consts::TAU);
                    }
                }
            }
            let moved = ((a.pos[0] - oldpos[0]).powi(2) + (a.pos[2] - oldpos[2]).powi(2)).sqrt();
            if moved > 0.0001 {
                if !self.economy.enabled {
                    a.yaw = turn_toward(
                        a.yaw,
                        (-(a.pos[0] - oldpos[0])).atan2(-(a.pos[2] - oldpos[2])),
                        dt,
                    );
                }
                a.walk = (a.walk + moved * 5.).rem_euclid(std::f32::consts::TAU);
            }
            if moved <= 0.0001 {
                a.walk *= (1. - dt * 10.).max(0.);
            }
            a.vy = if self.bag.enabled && self.water_at([a.pos[0], a.pos[1] + 0.6, a.pos[2]]) {
                2.
            } else {
                (a.vy - 15. * dt).max(-20.)
            };
            let before = a.pos[1];
            a.pos[1] += a.vy * dt;
            if solid(self, a.pos, a.radius(), a.height()) {
                a.pos[1] = before;
                a.vy = 0.
            }
            if hostile
                && (!self.bag.enabled || matches!(a.kind, 3 | 8))
                && distance < 1.5
                && (self.player[1] - a.pos[1]).abs() < 1.6
                && a.cooldown == 0.
            {
                let eye = [a.pos[0], a.pos[1] + a.height() * 0.8, a.pos[2]];
                let toward = [
                    self.player[0] - eye[0],
                    self.player[1] + 0.8 - eye[1],
                    self.player[2] - eye[2],
                ];
                let len = (toward.iter().map(|n| n * n).sum::<f32>()).sqrt();
                let dir = toward.map(|n| n / len.max(0.001));
                let obstruction = self.ray(eye, dir).and_then(|(p, _)| {
                    ray_box(eye, dir, p.map(|n| n as f32), p.map(|n| n as f32 + 1.))
                });
                if obstruction.map(|d| d >= len).unwrap_or(true) {
                    hurt |= self.defend(if self.bag.enabled { 3 } else { 2 }, eye);
                    a.cooldown = 1.2;
                    if self.health == 0 {
                        self.return_home();
                        respawned = true;
                    }
                }
            }
            if let Some((_, p, _)) = peers.iter_mut().find(|(j, _, _)| *j == i) {
                *p = a.pos;
            }
        }

        if respawned && self.life.enabled {
            let old = self.player;
            for (dx, dz) in [
                (0., 0.),
                (1., 0.),
                (-1., 0.),
                (0., 1.),
                (0., -1.),
                (1., 1.),
                (-1., -1.),
            ] {
                let p = [old[0] + dx, old[1], old[2] + dz];
                if !self.blocked(p)
                    && !list.iter().any(|a| {
                        overlaps(
                            a,
                            [p[0] - 0.3, p[1], p[2] - 0.3],
                            [p[0] + 0.3, p[1] + 1.8, p[2] + 0.3],
                        )
                    })
                {
                    self.player[..3].copy_from_slice(&p);
                    break;
                }
            }
        }
        if respawned && !self.life.enabled {
            for a in &mut list {
                if (a.pos[0] - self.player[0]).powi(2) + (a.pos[2] - self.player[2]).powi(2) < 9. {
                    a.health = 0;
                    a.respawn = 3.;
                }
            }
        }
        if self.economy.enabled {
            for (i, a) in list.iter().enumerate() {
                let d = (self.player[0] - a.pos[0]).hypot(self.player[2] - a.pos[2]);
                let target = if d < 8. {
                    relative_head(
                        (-(self.player[0] - a.pos[0])).atan2(-(self.player[2] - a.pos[2])),
                        a.yaw,
                    )
                } else {
                    0.
                };
                let h = &mut self.routes[i].head;
                *h = (*h + (target - *h).clamp(-1.5 * dt, 1.5 * dt)).clamp(-0.6, 0.6);
            }
        }
        self.actors = list;
        hurt |= self.tick_mob_combat(dt);
        hurt
    }
}
pub fn encode(actors: &[Actor]) -> Vec<u8> {
    let mut bytes = vec![0; BYTES];
    bytes[0] = actors.len().min(MAX_ACTORS) as u8;
    for (i, a) in actors.iter().take(MAX_ACTORS).enumerate() {
        let p = 1 + i * 40;
        bytes[p] = a.kind;
        bytes[p + 1] = a.health;
        bytes[p + 2] = a.young;
        bytes[p + 3] = a.rest;
        for (j, v) in [
            a.pos[0], a.pos[1], a.pos[2], a.vy, a.phase, a.cooldown, a.respawn, a.yaw, a.walk,
        ]
        .iter()
        .enumerate()
        {
            bytes[p + 4 + j * 4..p + 8 + j * 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    bytes
}
pub fn decode(data: &[u8]) -> Result<Vec<Actor>, &'static str> {
    let stride = if data.len() == 193 {
        32
    } else if data.len() == BYTES || data.len() == 961 || data.len() == 481 {
        40
    } else {
        return Err("invalid actor bytes");
    };
    let cap = (data.len() - 1) / stride;
    if data[0] as usize > cap {
        return Err("invalid actor count");
    }
    let mut out = Vec::new();
    for i in 0..data[0] as usize {
        let p = 1 + i * stride;
        let mut v = [0f32; 9];
        for j in 0..(stride - 4) / 4 {
            v[j] = f32::from_le_bytes(data[p + 4 + j * 4..p + 8 + j * 4].try_into().unwrap());
            if !v[j].is_finite() {
                return Err("invalid actor float");
            }
        }
        let a = Actor {
            young: data[p + 2],
            rest: data[p + 3],
            kind: data[p],
            health: data[p + 1],
            pos: [v[0], v[1], v[2]],
            vy: v[3],
            phase: v[4],
            cooldown: v[5],
            respawn: v[6],
            yaw: v[7],
            walk: v[8],
        };
        if a.kind
            > if stride == 32 {
                1
            } else if cap >= 24 {
                10
            } else {
                6
            }
            || a.young > 120
            || a.rest > 90
            || ((a.young > 0 || a.rest > 0) && !matches!(a.kind, 4..=7 | 9 | 10))
            || a.health > a.max_health()
            || a.pos[0] < a.radius()
            || a.pos[0] > X as f32 - a.radius()
            || a.pos[2] < a.radius()
            || a.pos[2] > Z as f32 - a.radius()
            || a.pos[1] < 1.
            || a.pos[1] > Y as f32 + 16.
            || a.vy < -20.
            || a.vy > 10.
            || a.phase < 0.
            || a.phase > std::f32::consts::TAU
            || a.cooldown < 0.
            || a.cooldown > 3.
            || a.respawn < 0.
            || a.respawn > 60.
            || a.yaw.abs() > std::f32::consts::TAU
            || a.walk < 0.
            || a.walk > std::f32::consts::TAU
        {
            return Err("invalid actor state");
        }
        out.push(a);
    }
    Ok(out)
}
pub fn add_new_species(w: &mut World) {
    let new = initial(w);
    for a in new.into_iter().skip(6) {
        if w.actors.len() < MAX_ACTORS {
            w.actors.push(a);
        }
    }
}
impl World {
    pub fn trade_legacy(&mut self, i: usize, row: usize) -> Result<&'static str, &'static str> {
        let a = self.actors.get(i).ok_or("NO VILLAGER")?;
        if a.kind != 2 || a.health == 0 {
            return Err("NO VILLAGER");
        };
        if (a.pos[0] - self.player[0]).powi(2) + (a.pos[2] - self.player[2]).powi(2) > 16.
            || (a.pos[1] - self.player[1]).abs() > 2.
        {
            return Err("VILLAGER TOO FAR");
        };
        if a.cooldown > 0. {
            return Err("COME BACK IN A MOMENT");
        };
        let (cost, n, out, m) = match row {
            0 => (2, 8, 5, 1),
            1 => (12, 4, 14, 1),
            _ => (6, 4, 8, 2),
        };
        if self.inventory[cost] < n {
            return Err("NOT ENOUGH MATERIALS");
        };
        if !self.bag.enabled && self.inventory[out] > STACK_MAX - m {
            return Err("BAG FULL");
        };
        self.inventory[cost] -= n;
        self.inventory[out] += m;
        self.actors[i].cooldown = 2.;
        self.dirty = true;
        Ok("TRADE COMPLETE")
    }
}
pub fn self_test() -> Result<(), String> {
    let mut w = World::generate(4040);
    assert_eq!(w.actors.len(), 12);
    assert_eq!(decode(&encode(&w.actors)).unwrap(), w.actors);
    let mut bad = encode(&w.actors);
    bad[0] = (MAX_ACTORS + 1) as u8;
    assert!(decode(&bad).is_err());
    let mut nan = encode(&w.actors);
    nan[5..9].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(decode(&nan).is_err());
    let p = [48.5, 30., 57.5];
    w.player = [48.5, 30., 60.5, 0., 0.];
    w.actors = vec![Actor {
        young: 0,
        rest: 0,
        kind: 0,
        health: 4,
        pos: p,
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    }];
    let eye = [48.5, 30.5, 60.5];
    assert_eq!(w.actor_target(eye, [0., 0., -1.], 3.2), Some(0));
    w.set(48, 30, 59, 3);
    assert_eq!(w.actor_target(eye, [0., 0., -1.], 3.2), None);
    w.set(48, 30, 59, 0);
    for _ in 0..4 {
        w.strike(0).unwrap();
    }
    assert_eq!(w.actors[0].health, 0);
    assert_eq!(w.inventory[6], 2);
    assert!(w.strike(0).is_err());
    assert_eq!(w.inventory[6], 2);
    w.actors[0].kind = 1;
    w.actors[0].health = 1;
    w.inventory[14] = 999;
    assert!(w.strike(0).is_err());
    assert_eq!(w.actors[0].health, 1);
    w.inventory[14] = 0;
    w.tools[2] = 5;
    w.strike(0).unwrap();
    assert_eq!(w.tools[2], 4);
    assert_eq!(w.inventory[14], 1);
    w.actors[0].health = 8;
    w.actors[0].pos = [48.5, 30., 59.5];
    w.actors[0].cooldown = 0.;
    w.game_time = 150.;
    w.health = 20;
    w.tick_actors(0.01);
    assert_eq!(w.health, 20);
    w.game_time = 350.;
    w.actors[0].cooldown = 0.;
    assert!(w.tick_actors(0.01));
    assert_eq!(w.health, 18);
    w.creative = true;
    w.actors[0].cooldown = 0.;
    w.tick_actors(0.01);
    assert_eq!(w.health, 18);
    // Player and actor approach/retreat, dead actors, vertical separation and old overlap escape.
    let mut collision = World::generate(4040);
    collision.player = [48.5, 30., 60.5, 0., 0.];
    let mut body = w.actors[0].clone();
    body.pos = [48.5, 30., 59.5];
    body.health = 8;
    collision.actors = vec![body.clone()];
    assert!(collision.actor_blocks_player([48.5, 30., 60.05]));
    assert!(!collision.actor_blocks_player([48.5, 30., 61.]));
    assert!(!collision.actor_blocks_player([48.5, 33., 59.5]));
    assert!(player_obstructs(&collision, &body, [48.5, 30., 59.95]));
    collision.player[2] = 59.5;
    assert!(!collision.actor_blocks_player([48.5, 30., 59.8]));
    assert!(!player_obstructs(&collision, &body, [48.5, 30., 59.2]));
    collision.actors[0].health = 0;
    assert!(!collision.actor_blocks_player([48.5, 30., 59.5]));
    // Actual night chase on a flat floor stops at the player boundary without stepping onto them.
    for x in 44..53 {
        for z in 54..64 {
            for y in 29..34 {
                collision.set(x, y, z, if y == 29 { 3 } else { 0 });
            }
        }
    }
    collision.player = [48.5, 30., 60.5, 0., 0.];
    collision.game_time = 350.;
    body.pos = [48.5, 30., 57.5];
    body.vy = 0.;
    body.cooldown = 0.;
    collision.actors = vec![body];
    for _ in 0..120 {
        collision.tick_actors(0.025);
    }
    let a = &collision.actors[0];
    assert!((a.pos[2] - collision.player[2]).abs() >= a.radius() + 0.28 - 0.001);
    assert!(a.pos[1] <= 30.01);
    println!("BRICKRUST_PLAYER_ACTOR_COLLISION_ESCAPE_NIGHT_CHASE_PASS");
    let mut edge = World::generate(4040);
    edge.actors[0].pos = [0.36, 20., 0.36];
    assert_eq!(decode(&encode(&edge.actors)).unwrap(), edge.actors);
    let mut trade = World::generate(4040);
    trade.player = [48.5, 30., 60.5, 0., 0.];
    trade.actors[6].pos = [48.5, 30., 58.5];
    trade.actors[6].cooldown = 0.;
    trade.inventory[2] = 8;
    assert!(trade.strike(6).is_err());
    trade.trade(6, 0).unwrap();
    assert_eq!(trade.inventory[2], 0);
    assert_eq!(trade.inventory[5], 1);
    assert!(trade.trade(6, 0).is_err());
    trade.actors[6].cooldown = 0.;
    let inv = trade.inventory;
    assert!(trade.trade(6, 0).is_err());
    assert_eq!(trade.inventory, inv);
    let specimen = trade.actors[6].clone();
    for kind in 2..=6 {
        let mut a = specimen.clone();
        a.kind = kind;
        a.health = a.max_health();
        trade.actors = vec![a];
        assert_eq!(decode(&encode(&trade.actors)).unwrap(), trade.actors);
    }
    println!("BRICKRUST_SPECIES7_CODEC_VILLAGER_PROTECTION_TRADE_TRANSACTION_PASS");
    let mut stable = World::generate(4040);
    stable.creative = true;
    for n in 0..12000 {
        stable.tick(0.05);
        stable.tick_actors(0.05);
        if n % 100 == 0 {
            assert!(stable.actors.len() <= MAX_ACTORS);
            assert_eq!(decode(&encode(&stable.actors)).unwrap(), stable.actors)
        }
    }
    println!("BRICKRUST_ACTOR_TEN_MINUTE_SIMULATION_BOUNDARY_SAVE_PASS");
    println!("BRICKRUST_ACTOR_LIMIT_RAY_OCCLUSION_COMBAT_LOOT_CODEC_PASS");
    Ok(())
}

impl World {
    pub fn strike(&mut self, i: usize) -> Result<&'static str, &'static str> {
        self.strike_ex(i, None, false)
    }
    pub fn strike_power(
        &mut self,
        i: usize,
        ranged: Option<u8>,
    ) -> Result<&'static str, &'static str> {
        self.strike_ex(i, ranged, false)
    }
    pub fn strike_ex(
        &mut self,
        i: usize,
        ranged: Option<u8>,
        critical: bool,
    ) -> Result<&'static str, &'static str> {
        let p = self.actors.get(i).ok_or("NO CREATURE")?.pos;
        let kind = self.actors[i].kind;
        let drop_pos = [p[0], p[1] + 0.7, p[2]];
        let origin = [self.player[0], self.player[1], self.player[2]];
        let message = self.loot_transaction(drop_pos, |w| {
            let before_inv = w.inventory;
            let message = w.hit_power(i, ranged, critical)?;
            if w.actors[i].health > 0 {
                let kb = if critical && ranged.is_none() { 0.95 } else { 0.65 };
                crate::forge::apply_knockback(w, i, origin, kb);
            }
            let looting = if ranged.is_none() {
                crate::enchant::looting_level(w)
            } else {
                0
            };
            let ap = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
            let on_fire = w.get(ap[0], ap[1], ap[2]) == crate::transport_env::FIRE
                || w.get(ap[0], ap[1] - 1, ap[2]) == crate::nether_combat::CAMPFIRE;
            if !w.creative && w.life.enabled && w.actors[i].health == 0 {
                w.gear
                    .earn(if matches!(kind, 4..=7 | 9 | 10) { 2 } else { 5 });
            }
            if !w.creative && w.actors[i].health == 0 {
                // Fire-cooked drops + Looting bonus on legacy inventory drops (e.g. Pig/Cow/Hostiles)
                if on_fire && w.inventory[30] > before_inv[30] {
                    let delta = w.inventory[30] - before_inv[30];
                    w.inventory[30] = before_inv[30];
                    let cooked_stack = crate::bag::Stack {
                        id: 74,
                        count: delta.saturating_add(looting).min(64),
                        wear: 0,
                    };
                    if w.life.enabled {
                        w.life.spawn(
                            cooked_stack,
                            drop_pos,
                            [0., 2., 0.],
                            0.5,
                            crate::world_life::LOOT_LIMIT,
                        )?;
                    } else if w.bag.enabled {
                        let _ = w.bag.add(cooked_stack);
                    }
                } else if looting > 0 {
                    for id in 1..64 {
                        if w.inventory[id] > before_inv[id] {
                            w.inventory[id] = w.inventory[id].saturating_add(looting);
                        }
                    }
                }
            }
            if w.life.enabled && !w.creative && w.actors[i].health == 0 && matches!(kind, 3 | 4 | 6)
            {
                let jeb = kind == 4 && w.tags[i] == "jeb_";
                let before_len = w.life.drops.len();
                w.species_loot(kind, drop_pos)?;
                for d in &mut w.life.drops[before_len..] {
                    if jeb && d.stack.id == 29 {
                        d.stack.id = crate::art_pack::RAINBOW_WOOL_ITEM;
                    }
                    if on_fire && crate::nether_combat::is_campfire_food(d.stack.id) {
                        if let Some(cooked_id) = crate::containers::smelt(d.stack.id) {
                            d.stack.id = cooked_id;
                        }
                    }
                    if looting > 0 {
                        d.stack.count = d
                            .stack
                            .count
                            .saturating_add(looting)
                            .min(crate::bag::limit(d.stack.id));
                    }
                }
            }
            Ok(message)
        })?;
        Ok(
            if self.life.enabled && !self.creative && self.actors[i].health == 0 {
                if critical && ranged.is_none() {
                    "CRITICAL - CREATURE DEFEATED"
                } else {
                    "CREATURE DEFEATED - LOOT DROPPED"
                }
            } else if critical && ranged.is_none() && !self.creative {
                "CRITICAL HIT"
            } else {
                message
            },
        )
    }
    pub fn trade(&mut self, i: usize, row: usize) -> Result<&'static str, &'static str> {
        if self.economy.enabled {
            self.economy_trade(i, row)
        } else {
            self.bag_transaction(|w| w.trade_legacy(i, row))
        }
    }
}
