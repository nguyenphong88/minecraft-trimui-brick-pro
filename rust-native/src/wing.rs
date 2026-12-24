//! Emberwing, a copper wyvern defending the central island.
// Only life and defeat persist. A reload always gives a fresh warning interval.
use crate::{gates, gear, tools, world::World};
type V = [f32; 3];
pub const MAX: u8 = 126;
#[derive(Clone)]
pub struct Wing {
    pub hp: u8,
    pub pos: V,
    pub yaw: f32,
    pub t: f32,
    pub mark: V,
    pub flash: f32,
    pub fall: f32,
    start: V,
    side: f32,
    origin: V,
    pub landed: bool,
}
impl Default for Wing {
    fn default() -> Self {
        Self {
            hp: MAX,
            pos: [256.5, 17.4, 249.],
            yaw: 0.,
            t: 0.,
            mark: [256.5, 14., 258.],
            flash: 0.,
            fall: 0.,
            start: [0.; 3],
            side: 1.,
            origin: [0.; 3],
            landed: false,
        }
    }
}
fn mix(a: V, b: V, t: f32) -> V {
    let u = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u * u * (3. - 2. * u))
}
pub fn active(w: &World) -> bool {
    gates::kind(w.seed) == 2 && w.wing.hp > 0
}
fn dist(a: V, b: V) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}
impl Wing {
    pub fn head(&self) -> V {
        let [x, y, z] = self.pos;
        [x + 2.1 * self.yaw.sin(), y + 0.39, z + 2.1 * self.yaw.cos()]
    }
    pub fn warning(&self) -> bool {
        self.t >= 3. && self.t < 5. && self.hp > 0
    }
    pub fn furious(&self) -> bool {
        self.hp <= MAX / 2
    }
    pub fn radius(&self) -> f32 {
        if self.furious() {
            3.4
        } else {
            2.35
        }
    }
    pub fn contact(&self, p: V) -> u8 {
        if self.hp == 0 {
            return 0;
        }
        let h = self.head();
        if dist(p, h) < 1.04 && (p[1] - h[1]).abs() < 0.86 {
            return 2;
        }
        if dist(p, self.pos) < 1.68 && (p[1] - self.pos[1]).abs() < 1.05 {
            return 1;
        }
        0
    }
}
pub fn sight(w: &World, eye: V, aim: V) -> u8 {
    if !active(w) {
        return 0;
    }
    for n in 0..=32 {
        let p: V = std::array::from_fn(|i| eye[i] + aim[i] * (n as f32 / 10.));
        if crate::content::solid(w.get(
            p[0].floor() as i32,
            p[1].floor() as i32,
            p[2].floor() as i32,
        )) {
            break;
        }
        let hit = w.wing.contact(p);
        if hit > 0 {
            return hit;
        }
    }
    0
}
pub fn strike(w: &mut World, zone: u8, arrow: Option<u8>) -> &'static str {
    if zone == 0 || !active(w) {
        return "";
    }
    let power = if let Some(p) = arrow {
        p
    } else {
        let damage = tools::active(w).map(|t| t.damage).unwrap_or(2);
        tools::wear(w, 1);
        damage
    };
    let amount = power + if zone == 2 { 4 } else { 0 };
    w.wing.hp = w.wing.hp.saturating_sub(amount);
    w.wing.flash = 0.2;
    w.dirty = true;
    if w.wing.hp == 0 {
        w.wing.fall = 1.5;
        w.gear.earn(120);
        println!("EMBERWING_DOWN xp=120");
        "EMBERWING DOWN   +120 XP"
    } else if zone == 2 {
        "CREST HIT +4"
    } else {
        "EMBERWING HIT"
    }
}
pub fn tick(w: &mut World, dt: f32) -> Option<&'static str> {
    if gates::kind(w.seed) != 2 {
        return None;
    }
    let [x, y, z, _, _] = w.player;
    let a = &mut w.wing;
    a.flash = (a.flash - dt).max(0.);
    if a.hp == 0 {
        a.fall = (a.fall - dt).max(0.);
        return None;
    }
    let player = [x, y, z];
    if dist(player, [256.5, 14., 256.5]) > 32. || !(10.0..=30.).contains(&y) {
        *a = Wing {
            hp: a.hp,
            ..Default::default()
        };
        return None;
    }
    let before = a.t;
    a.t += dt * if a.furious() { 1.23 } else { 1. };
    let mut cue = None;
    if a.t < 3. {
        let u = a.t * 0.93;
        a.pos = [
            256.5 + a.side * 7.5 * u.sin(),
            17.4 + 1.85 * u.sin(),
            256.5 - 7.5 * u.cos(),
        ];
        a.yaw = (x - a.pos[0]).atan2(z - a.pos[2]);
    } else {
        if before < 3. {
            a.mark = player;
            a.origin = a.pos;
            a.yaw = (x - a.pos[0]).atan2(z - a.pos[2]);
            a.start = [x - 2.65 * a.yaw.sin(), y + 1.4, z - 2.65 * a.yaw.cos()];
            cue = Some(if a.furious() {
                "FIRE BURST - RUN"
            } else {
                "DIVE - MOVE OR GUARD"
            });
        }
        let t = a.t;
        a.landed = (5.0..7.6).contains(&t);
        a.pos = if t < 4.1 {
            mix(
                a.origin,
                [a.origin[0], a.origin[1] + 1.1, a.origin[2]],
                (t - 3.) / 1.1,
            )
        } else if t < 5. {
            mix(
                [a.origin[0], a.origin[1] + 1.1, a.origin[2]],
                a.start,
                (t - 4.1) / 0.9,
            )
        } else if t < 7.6 {
            a.start
        } else {
            mix(a.start, [256.5, 17.4, 249.], (t - 7.6) / 1.6)
        };
        if t >= 9.2 {
            a.t = 0.;
            a.side *= -1.;
        }
        if before < 5.
            && t >= 5.
            && dist(player, a.mark) < a.radius()
            && (y - a.mark[1]).abs() < 2.6
        {
            let source = a.pos;
            let dmg = if a.furious() { 6 } else { 4 };
            let covered = (1..10).any(|i| {
                let p = mix(source, [x, y + 1.2, z], i as f32 * 0.1);
                crate::content::solid(w.get(p[0] as i32, p[1] as i32, p[2] as i32))
            });
            if covered {
                return Some("IN COVER");
            }
            if w.defend(dmg, source) {
                if w.health == 0 {
                    w.return_home();
                    w.wing = Wing {
                        hp: w.wing.hp,
                        ..Default::default()
                    };
                    return Some("RESPAWN");
                }
                return Some("HIT - STRIKE NOW");
            }
            return Some("STRIKE NOW");
        }
    }
    cue
}
pub fn test(d: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::realms::generate(30);
    crate::lobby::ready(&mut w, false)?;
    w.creative = false;
    w.health = 20;
    w.bag.hotbar = 0;
    w.bag.slots[0] = gear::full(gear::BOW);
    w.bag.slots[1] = crate::bag::Stack {
        id: 36,
        count: 32,
        wear: 0,
    };
    w.sync_bag();
    let [x, y, z, _, _] = w.player;
    w.wing.pos = [x, y + 1.2, z - 7.];
    w.player[4] = 0.04;
    for _ in 0..21 {
        w.bow(true, 0.05).unwrap();
    }
    assert!(w.bow(false, 0.05).unwrap());
    for _ in 0..10 {
        w.tick_shots(0.05);
    }
    assert_eq!(w.wing.hp, MAX - 13);
    assert!(w.gear.shots.is_empty());
    let p = d.join("combat.bin");
    w.save(&p)?;
    w = World::load(&p)?;
    assert_eq!(w.wing.hp, MAX - 13);
    for _ in 0..102 {
        tick(&mut w, 0.05);
    }
    assert_eq!(w.health, 16);
    assert!(w.wing.landed);
    w.bag.slots[0] = gear::full(112);
    w.sync_bag();
    let a = &w.wing;
    let zone = sight(&w, [x, y + 1.62, z], [-a.yaw.sin(), 0., -a.yaw.cos()]);
    assert_eq!(zone, 2);
    strike(&mut w, zone, None);
    let xp = w.gear.xp;
    while !w.wing.furious() {
        strike(&mut w, zone, None);
    }
    let hp = w.health;
    for _ in 0..150 {
        tick(&mut w, 0.05);
        if w.wing.warning() {
            w.player[0] = x + 6.;
        }
    }
    assert_eq!(w.health, hp);
    w.player[0] = x;
    for _ in 0..180 {
        tick(&mut w, 0.05);
        if w.health < hp {
            break;
        }
    }
    assert_eq!(w.health, hp - 6);
    while w.wing.hp > 0 {
        strike(&mut w, 2, None);
    }
    strike(&mut w, 2, None);
    assert_eq!(w.gear.xp, xp + 120);
    w.save(&p)?;
    let v = World::load(&p)?;
    assert_eq!(v.wing.hp, 0);
    assert_eq!(v.gear.xp, xp + 120);
    println!("V036_ARROW_CREST_MELEE_2_PHASES_DODGE_SAVE_DEFEAT_ONCE_PASS");
    Ok(())
}
