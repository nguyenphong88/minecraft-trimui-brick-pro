//! BrickRust 0.43: Environment & Transport — Falling Sand & Gravel gravity, Fire &
//! fire spread/extinguish + screen burn overlay, Rails / Powered Rails / Detector Rails,
//! ridable Minecarts & Oak Boats, and Fishing Rod + Raw/Cooked Cod persisted in BRKTRN01 (save v37).
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    redstone::{self, DIRS},
    world::{World, X, Y, Z},
};
use std::{io, path::Path};

pub const FIRE: u8 = 146;
pub const RAIL: u8 = 147;
pub const POWERED_RAIL_OFF: u8 = 148;
pub const POWERED_RAIL_ON: u8 = 149;
pub const DETECTOR_RAIL: u8 = 150;
pub const GRAVEL: u8 = 151;

pub const ITEM_RAIL: u16 = 254;
pub const ITEM_POWERED_RAIL: u16 = 255;
pub const ITEM_DETECTOR_RAIL: u16 = 256;
pub const ITEM_MINECART: u16 = 257;
pub const ITEM_BOAT: u16 = 258;
pub const ITEM_FISHING_ROD: u16 = 259;
pub const ITEM_RAW_COD: u16 = 260;
pub const ITEM_COOKED_COD: u16 = 261;
pub const ITEM_GRAVEL: u16 = 262;

pub const VEHICLE_MINECART: u8 = 1;
pub const VEHICLE_BOAT: u8 = 2;
pub const MAX_VEHICLES: usize = 16;
const MAGIC: &[u8; 8] = b"BRKTRN01";

#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    pub kind: u8,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub rider: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bobber {
    pub pos: [f32; 3],
    pub wait: f32,
    pub bite: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transport {
    pub vehicles: Vec<Vehicle>,
    pub burn_timer: f32,
    pub burn_accum: f32,
    pub tick_counter: u32,
    pub catches: u32,
    pub bobber: Option<Bobber>,
}

impl Transport {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.vehicles.len() > MAX_VEHICLES
            || !self.burn_timer.is_finite()
            || !(0.0..=15.0).contains(&self.burn_timer)
        {
            return Err("invalid transport state");
        }
        for v in &self.vehicles {
            if !matches!(v.kind, VEHICLE_MINECART | VEHICLE_BOAT)
                || !v.yaw.is_finite()
                || v.pos.iter().chain(v.vel.iter()).any(|f| !f.is_finite())
            {
                return Err("invalid vehicle");
            }
        }
        Ok(())
    }

    pub fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        let start = out.len();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.burn_timer.to_le_bytes());
        out.extend_from_slice(&self.tick_counter.to_le_bytes());
        out.extend_from_slice(&self.catches.to_le_bytes());
        out.push(self.vehicles.len() as u8);
        for v in &self.vehicles {
            out.push(v.kind);
            out.push(v.rider as u8);
            for f in v.pos {
                out.extend_from_slice(&f.to_le_bytes());
            }
            for f in v.vel {
                out.extend_from_slice(&f.to_le_bytes());
            }
            out.extend_from_slice(&v.yaw.to_le_bytes());
        }
        let body_len = (out.len() - start) as u32;
        out.extend_from_slice(&body_len.to_le_bytes());
        Ok(())
    }

    pub fn decode(data: &[u8], end: usize) -> io::Result<(Self, usize)> {
        let bad = || io::Error::other("invalid transport record");
        let len_start = end.checked_sub(4).ok_or_else(bad)?;
        let body_len = u32::from_le_bytes(data[len_start..end].try_into().unwrap()) as usize;
        let start = len_start.checked_sub(body_len).ok_or_else(bad)?;
        let raw = data.get(start..len_start).ok_or_else(bad)?;
        if raw.len() < 21 || !raw.starts_with(MAGIC) {
            return Err(bad());
        }
        let f32_at = |o: usize| f32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
        let u32_at = |o: usize| u32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
        let burn_timer = f32_at(8);
        let tick_counter = u32_at(12);
        let catches = u32_at(16);
        let n = raw[20] as usize;
        if n > MAX_VEHICLES || raw.len() != 21 + n * 30 {
            return Err(bad());
        }
        let mut vehicles = Vec::with_capacity(n);
        let mut pos = 21usize;
        for _ in 0..n {
            let kind = raw[pos];
            let rider = raw[pos + 1] != 0;
            let p = [f32_at(pos + 2), f32_at(pos + 6), f32_at(pos + 10)];
            let vel = [f32_at(pos + 14), f32_at(pos + 18), f32_at(pos + 22)];
            let yaw = f32_at(pos + 26);
            pos += 30;
            vehicles.push(Vehicle {
                kind,
                pos: p,
                vel,
                yaw,
                rider,
            });
        }
        let out = Self {
            vehicles,
            burn_timer,
            burn_accum: 0.,
            tick_counter,
            catches,
            bobber: None,
        };
        out.validate().map_err(io::Error::other)?;
        Ok((out, start))
    }
}

pub fn recipes() -> [Recipe; 6] {
    [
        Recipe {
            name: "16 RAILS",
            cost: &[(37, 6), (15, 1)],
            output: Output::Item(ITEM_RAIL, 16),
            bench: true,
        },
        Recipe {
            name: "6 POWERED RAILS",
            cost: &[(85, 6), (15, 1), (redstone::ITEM_DUST as u8, 1)],
            output: Output::Item(ITEM_POWERED_RAIL, 6),
            bench: true,
        },
        Recipe {
            name: "6 DETECTOR RAILS",
            cost: &[(37, 6), (redstone::ITEM_PLATE as u8, 1), (redstone::ITEM_DUST as u8, 1)],
            output: Output::Item(ITEM_DETECTOR_RAIL, 6),
            bench: true,
        },
        Recipe {
            name: "MINECART",
            cost: &[(37, 5)],
            output: Output::Item(ITEM_MINECART, 1),
            bench: true,
        },
        Recipe {
            name: "OAK BOAT",
            cost: &[(8, 5)],
            output: Output::Item(ITEM_BOAT, 1),
            bench: true,
        },
        Recipe {
            name: "FISHING ROD",
            cost: &[(15, 3), (68, 2)],
            output: Output::Item(ITEM_FISHING_ROD, 1),
            bench: true,
        },
    ]
}

pub fn is_rail(id: u8) -> bool {
    matches!(id, RAIL | POWERED_RAIL_OFF | POWERED_RAIL_ON | DETECTOR_RAIL)
}

pub fn is_falling_block(id: u8) -> bool {
    matches!(id, 4 | GRAVEL)
}

pub fn is_flammable(id: u8) -> bool {
    matches!(id, 5 | 6 | 8 | 29 | 50 | 58 | 59 | 62 | 106 | 134)
}

/// True if any Minecart is currently resting over Detector Rail `p`.
pub fn detector_active(w: &World, p: [i32; 3]) -> bool {
    if w.get(p[0], p[1], p[2]) != DETECTOR_RAIL {
        return false;
    }
    w.transport.vehicles.iter().any(|v| {
        v.kind == VEHICLE_MINECART
            && (v.pos[0] - (p[0] as f32 + 0.5)).abs() <= 0.65
            && (v.pos[2] - (p[2] as f32 + 0.5)).abs() <= 0.65
            && (v.pos[1] - p[1] as f32).abs() <= 0.6
    })
}

/// Returns true if the player is currently mounted inside a Minecart or Oak Boat.
pub fn is_riding(w: &World) -> bool {
    w.transport.vehicles.iter().any(|v| v.rider)
}

/// Drop unsupported Sand (4) and Gravel (151) blocks cleanly downward under gravity.
/// Returns list of dirty chunk coordinates.
pub fn settle_gravity_near(w: &mut World, origin: [i32; 3], radius: i32) -> Vec<[i32; 2]> {
    let mut chunks = Vec::new();
    let x0 = (origin[0] - radius).max(0);
    let x1 = (origin[0] + radius).min(X - 1);
    let z0 = (origin[2] - radius).max(0);
    let z1 = (origin[2] + radius).min(Z - 1);
    let y0 = (origin[1] - 10).max(2);
    let y1 = (origin[1] + 10).min(Y - 1);
    for z in z0..=z1 {
        for x in x0..=x1 {
            for y in y0..=y1 {
                let b = w.get(x, y, z);
                if !is_falling_block(b) {
                    continue;
                }
                let below = w.get(x, y - 1, z);
                if below == 0 || crate::water::is(below) || matches!(below, FIRE | 21 | 22) {
                    w.set(x, y, z, 0);
                    w.set(x, y - 1, z, b);
                    let c = [x / 16, z / 16];
                    if !chunks.contains(&c) {
                        chunks.push(c);
                    }
                    w.dirty = true;
                }
            }
        }
    }
    chunks
}

/// Ignite Fire (146) at air cell `target` with Flint & Steel (222).
pub fn ignite(w: &mut World, target: [i32; 3]) -> Result<&'static str, &'static str> {
    if !World::inside(target[0], target[1], target[2]) || target[1] < 1 {
        return Err("CANNOT IGNITE HERE");
    }
    if w.get(target[0], target[1], target[2]) != 0 {
        return Err("SPACE OCCUPIED");
    }
    let below = w.get(target[0], target[1] - 1, target[2]);
    let adj_flammable = DIRS.iter().any(|&d| {
        let q = [target[0] + d[0], target[1] + d[1], target[2] + d[2]];
        World::inside(q[0], q[1], q[2]) && is_flammable(w.get(q[0], q[1], q[2]))
    });
    if !crate::content::solid(below) && !adj_flammable {
        return Err("NEED SOLID OR FLAMMABLE BLOCK");
    }
    w.set(target[0], target[1], target[2], FIRE);
    w.dirty = true;
    Ok("FIRE LIT")
}

/// Place Minecart on Rail or Boat on Water, mount/dismount nearby Vehicle, or cast/reel Fishing Rod.
pub fn use_action(
    w: &mut World,
    target_block: Option<([i32; 3], [i32; 3])>,
) -> Option<(String, Vec<[i32; 2]>)> {
    // 1. Dismount if already riding
    if let Some(idx) = w.transport.vehicles.iter().position(|v| v.rider) {
        let vpos = w.transport.vehicles[idx].pos;
        w.transport.vehicles[idx].rider = false;
        w.player[0] = vpos[0];
        w.player[1] = vpos[1] + 0.65;
        w.player[2] = vpos[2];
        w.dirty = true;
        return Some(("DISMOUNTED".into(), vec![]));
    }

    let held = if w.bag.enabled { w.bag.active().id } else { 0 };

    // 2. Fishing Rod cast / reel!
    if held == ITEM_FISHING_ROD {
        if let Some(bob) = w.transport.bobber.take() {
            if bob.bite > 0.0 {
                // Caught a fish (+ occasional treasure every 4th catch)!
                w.transport.catches = w.transport.catches.wrapping_add(1);
                let bonus = if w.transport.catches % 4 == 0 {
                    Some([69u16, 35, 68, 229][(w.transport.catches / 4) as usize % 4])
                } else {
                    None
                };
                if w.bag.enabled {
                    let _ = w.bag.add(Stack { id: ITEM_RAW_COD, count: 1, wear: 0 });
                    if let Some(bid) = bonus {
                        let _ = w.bag.add(Stack { id: bid, count: 1, wear: 0 });
                    }
                    if !w.creative {
                        let idx = w.bag.hotbar as usize;
                        let enc = w.enchants.slots[idx];
                        if !w.enchants.should_skip_wear(enc) {
                            w.bag.slots[idx].wear = w.bag.slots[idx].wear.saturating_sub(1);
                            if w.bag.slots[idx].wear == 0 {
                                w.bag.slots[idx] = Stack::default();
                            }
                        }
                    }
                    w.sync_bag();
                }
                if !w.creative {
                    w.gear.earn(2);
                }
                w.dirty = true;
                return Some((
                    if let Some(bid) = bonus {
                        format!("CAUGHT RAW COD + {}", crate::bag::name(bid))
                    } else {
                        "CAUGHT RAW COD +2 XP".into()
                    },
                    vec![],
                ));
            } else {
                return Some(("REELED IN EARLY".into(), vec![]));
            }
        }
        // Cast bobber onto water along aim ray up to 10 blocks
        let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
        let dir = crate::world::direction(w.player[3], w.player[4]);
        for step in 2..=32 {
            let d = step as f32 * 0.32;
            let px = eye[0] + dir[0] * d;
            let py = eye[1] + dir[1] * d;
            let pz = eye[2] + dir[2] * d;
            let [bx, by, bz] = [px.floor() as i32, py.floor() as i32, pz.floor() as i32];
            if !World::inside(bx, by, bz) {
                break;
            }
            let b = w.get(bx, by, bz);
            if crate::water::is(b) {
                let wait = 2.0 + ((w.transport.tick_counter.wrapping_mul(17) % 21) as f32) * 0.1;
                w.transport.bobber = Some(Bobber {
                    pos: [px, by as f32 + 0.88, pz],
                    wait,
                    bite: 0.,
                });
                return Some(("FISHING LINE CAST".into(), vec![]));
            }
            if crate::content::solid(b) {
                break;
            }
        }
        return Some(("AIM AT WATER TO FISH".into(), vec![]));
    }

    // 3. Place Minecart on Rail or Oak Boat on Water
    if held == ITEM_MINECART {
        if let Some((p, _)) = target_block {
            if is_rail(w.get(p[0], p[1], p[2])) && w.transport.vehicles.len() < MAX_VEHICLES {
                w.transport.vehicles.push(Vehicle {
                    kind: VEHICLE_MINECART,
                    pos: [p[0] as f32 + 0.5, p[1] as f32 + 0.12, p[2] as f32 + 0.5],
                    vel: [0.; 3],
                    yaw: w.player[3],
                    rider: false,
                });
                if !w.creative && w.bag.enabled {
                    let _ = w.bag.take(ITEM_MINECART, 1);
                    w.sync_bag();
                }
                let (chunks, _) = redstone::update_near(w, p);
                w.dirty = true;
                return Some(("MINECART PLACED".into(), chunks));
            }
        }
    }
    if held == ITEM_BOAT {
        let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
        let dir = crate::world::direction(w.player[3], w.player[4]);
        for step in 2..=18 {
            let d = step as f32 * 0.3;
            let [bx, by, bz] = [
                (eye[0] + dir[0] * d).floor() as i32,
                (eye[1] + dir[1] * d).floor() as i32,
                (eye[2] + dir[2] * d).floor() as i32,
            ];
            if World::inside(bx, by, bz) && crate::water::is(w.get(bx, by, bz)) {
                if w.transport.vehicles.len() < MAX_VEHICLES {
                    w.transport.vehicles.push(Vehicle {
                        kind: VEHICLE_BOAT,
                        pos: [bx as f32 + 0.5, by as f32 + 0.45, bz as f32 + 0.5],
                        vel: [0.; 3],
                        yaw: w.player[3],
                        rider: false,
                    });
                    if !w.creative && w.bag.enabled {
                        let _ = w.bag.take(ITEM_BOAT, 1);
                        w.sync_bag();
                    }
                    w.dirty = true;
                    return Some(("OAK BOAT LAUNCHED".into(), vec![]));
                }
            }
        }
    }

    // 4. Mount nearest vehicle within 3.2 blocks
    let pp = [w.player[0], w.player[1], w.player[2]];
    if let Some((idx, _)) = w
        .transport
        .vehicles
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            let dx = v.pos[0] - pp[0];
            let dy = v.pos[1] - pp[1];
            let dz = v.pos[2] - pp[2];
            dx * dx + dy * dy + dz * dz <= 3.2 * 3.2
        })
        .min_by(|(_, a), (_, b)| {
            let da = (a.pos[0] - pp[0]).powi(2) + (a.pos[2] - pp[2]).powi(2);
            let db = (b.pos[0] - pp[0]).powi(2) + (b.pos[2] - pp[2]).powi(2);
            da.total_cmp(&db)
        })
    {
        w.transport.vehicles[idx].rider = true;
        let kind = w.transport.vehicles[idx].kind;
        w.dirty = true;
        return Some((
            if kind == VEHICLE_MINECART {
                "RIDING MINECART".into()
            } else {
                "SAILING OAK BOAT".into()
            },
            vec![],
        ));
    }

    // 5. Flint & Steel (222) ignites Fire (146) on non-TNT/non-Obsidian surfaces
    if held == 222 {
        if let Some((p, adj)) = target_block {
            let b = w.get(p[0], p[1], p[2]);
            if b != redstone::TNT && b != 56 {
                if let Ok(msg) = ignite(w, adj) {
                    return Some((msg.into(), vec![[adj[0] / 16, adj[2] / 16]]));
                }
            }
        }
    }

    None
}

/// Update Powered Rails ON/OFF from Redstone power in `redstone::update_near`.
pub fn update_rails(
    w: &mut World,
    power: &std::collections::HashMap<[i32; 3], u8>,
    origin: [i32; 3],
    chunks: &mut Vec<[i32; 2]>,
) {
    for dy in -6..=6 {
        let y = origin[1] + dy;
        if y < 1 || y >= Y {
            continue;
        }
        for dz in -20..=20 {
            let z = origin[2] + dz;
            if z < 0 || z >= Z {
                continue;
            }
            for dx in -20..=20 {
                let x = origin[0] + dx;
                if x < 0 || x >= X {
                    continue;
                }
                let b = w.get(x, y, z);
                if matches!(b, POWERED_RAIL_OFF | POWERED_RAIL_ON) {
                    let on = redstone::received_power(power, [x, y, z]) > 0;
                    let target = if on { POWERED_RAIL_ON } else { POWERED_RAIL_OFF };
                    if b != target {
                        w.set(x, y, z, target);
                        let c = [x / 16, z / 16];
                        if !chunks.contains(&c) {
                            chunks.push(c);
                        }
                    }
                }
            }
        }
    }
}

/// 20Hz simulation step for Gravity, Fire burn/spread/extinguish, Minecart & Boat riding, and Fishing Bobber.
pub fn tick_20hz(w: &mut World, move_fwd: f32, move_side: f32, jump: bool) -> (Vec<[i32; 2]>, Option<&'static str>) {
    let mut chunks = Vec::new();
    let mut toast: Option<&'static str> = None;
    w.transport.tick_counter = w.transport.tick_counter.wrapping_add(1);
    let tc = w.transport.tick_counter;
    let origin = [
        w.player[0].floor() as i32,
        w.player[1].floor() as i32,
        w.player[2].floor() as i32,
    ];

    // 1. Falling Sand & Gravel gravity (every 2 ticks = 10Hz smooth fall!)
    if tc % 2 == 0 {
        for c in settle_gravity_near(w, origin, 10) {
            if !chunks.contains(&c) {
                chunks.push(c);
            }
        }
    }

    // 2. Player Fire burning & Water/Fire-Resist extinguish
    let in_fire = w.get(origin[0], origin[1], origin[2]) == FIRE
        || w.get(origin[0], origin[1] + 1, origin[2]) == FIRE;
    let in_water = w.water_at([w.player[0], w.player[1] + 0.5, w.player[2]]);
    if in_water || crate::alchemy::fire_immune(w) {
        w.transport.burn_timer = 0.;
        w.transport.burn_accum = 0.;
    } else if in_fire && !w.creative {
        w.transport.burn_timer = w.transport.burn_timer.max(6.0);
    }
    if w.transport.burn_timer > 0. {
        w.transport.burn_timer = (w.transport.burn_timer - 0.05).max(0.);
        w.transport.burn_accum += 0.05;
        if w.transport.burn_accum >= 1.0 {
            w.transport.burn_accum -= 1.0;
            if !w.creative && !crate::alchemy::fire_immune(w) {
                w.defend(1, [w.player[0], w.player[1], w.player[2]]);
            }
        }
    } else {
        w.transport.burn_accum = 0.;
    }

    // 3. Fire spread, rain/water extinguish, and mob fire damage (every 20 ticks = 1.0s)
    if tc % 20 == 0 {
        let mut fires = Vec::new();
        for dy in -4..=5 {
            let y = origin[1] + dy;
            if y < 1 || y >= Y {
                continue;
            }
            for dz in -12..=12 {
                let z = origin[2] + dz;
                if z < 0 || z >= Z {
                    continue;
                }
                for dx in -12..=12 {
                    let x = origin[0] + dx;
                    if x < 0 || x >= X {
                        continue;
                    }
                    if w.get(x, y, z) == FIRE {
                        fires.push([x, y, z]);
                    }
                }
            }
        }
        for fp in fires {
            let water_adj = DIRS.iter().any(|&d| {
                let q = [fp[0] + d[0], fp[1] + d[1], fp[2] + d[2]];
                World::inside(q[0], q[1], q[2]) && crate::water::is(w.get(q[0], q[1], q[2]))
            });
            let exposed_rain = w.raining && ((fp[1] + 1)..Y).all(|yy| w.get(fp[0], yy, fp[2]) == 0);
            if water_adj || exposed_rain {
                w.set(fp[0], fp[1], fp[2], 0);
                let c = [fp[0] / 16, fp[2] / 16];
                if !chunks.contains(&c) {
                    chunks.push(c);
                }
                continue;
            }
            // Spread to one adjacent flammable block deterministically
            let h = (fp[0] as u32)
                .wrapping_mul(73)
                .wrapping_add((fp[2] as u32).wrapping_mul(137))
                .wrapping_add(tc);
            let dir = DIRS[(h as usize) % 6];
            let np = [fp[0] + dir[0], fp[1] + dir[1], fp[2] + dir[2]];
            if World::inside(np[0], np[1], np[2]) && np[1] >= 1 && is_flammable(w.get(np[0], np[1], np[2])) {
                let above = [np[0], np[1] + 1, np[2]];
                if World::inside(above[0], above[1], above[2]) && w.get(above[0], above[1], above[2]) == 0 {
                    w.set(above[0], above[1], above[2], FIRE);
                    let c = [above[0] / 16, above[2] / 16];
                    if !chunks.contains(&c) {
                        chunks.push(c);
                    }
                } else if h % 3 == 0 {
                    w.set(np[0], np[1], np[2], FIRE);
                    let c = [np[0] / 16, np[2] / 16];
                    if !chunks.contains(&c) {
                        chunks.push(c);
                    }
                }
            } else if w.get(fp[0], fp[1] - 1, fp[2]) != 67 && h % 7 == 0 {
                // Non-netherrack fire eventually burns out
                w.set(fp[0], fp[1], fp[2], 0);
                let c = [fp[0] / 16, fp[2] / 16];
                if !chunks.contains(&c) {
                    chunks.push(c);
                }
            }
        }
        // Damage mobs standing in fire
        for i in 0..w.actors.len() {
            if w.actors[i].health == 0 {
                continue;
            }
            let ap = [
                w.actors[i].pos[0].floor() as i32,
                w.actors[i].pos[1].floor() as i32,
                w.actors[i].pos[2].floor() as i32,
            ];
            if World::inside(ap[0], ap[1], ap[2]) && w.get(ap[0], ap[1], ap[2]) == FIRE {
                w.actors[i].health = w.actors[i].health.saturating_sub(1);
                if w.actors[i].health == 0 {
                    w.actors[i].respawn = 60.;
                }
            }
        }
    }

    // 4. Minecart & Oak Boat Physics
    let mut detector_updates: Vec<[i32; 3]> = Vec::new();
    let p_yaw = w.player[3];
    for idx in 0..w.transport.vehicles.len() {
        let v = w.transport.vehicles[idx].clone();
        let mut next = v.clone();
        if next.rider && jump {
            next.rider = false;
            w.player[1] = next.pos[1] + 0.85;
            w.transport.vehicles[idx] = next;
            toast = Some("DISMOUNTED");
            continue;
        }
        if next.kind == VEHICLE_MINECART {
            let cell = [
                next.pos[0].floor() as i32,
                next.pos[1].floor() as i32,
                next.pos[2].floor() as i32,
            ];
            let rb = if World::inside(cell[0], cell[1], cell[2]) {
                w.get(cell[0], cell[1], cell[2])
            } else {
                0
            };
            if is_rail(rb) {
                if next.rider && move_fwd.abs() > 0.1 {
                    let dir = crate::world::direction(p_yaw, 0.);
                    next.vel[0] += dir[0] * move_fwd * 0.45;
                    next.vel[2] += dir[2] * move_fwd * 0.45;
                }
                // Powered Rail ON boosts velocity along track; OFF brakes!
                if rb == POWERED_RAIL_ON {
                    let sp = next.vel[0].hypot(next.vel[2]);
                    if sp < 0.05 {
                        // Launch toward an adjacent rail neighbor
                        for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                            if is_rail(w.get(cell[0] + dx, cell[1], cell[2] + dz)) {
                                next.vel[0] = dx as f32 * 4.5;
                                next.vel[2] = dz as f32 * 4.5;
                                break;
                            }
                        }
                    } else {
                        let boost = (sp + 1.2).min(8.0) / sp;
                        next.vel[0] *= boost;
                        next.vel[2] *= boost;
                    }
                } else if rb == POWERED_RAIL_OFF {
                    next.vel[0] *= 0.35;
                    next.vel[2] *= 0.35;
                } else {
                    next.vel[0] *= 0.96;
                    next.vel[2] *= 0.96;
                }
                // Follow rail axis / turn smoothly at corners
                let nx = next.pos[0] + next.vel[0] * 0.05;
                let nz = next.pos[2] + next.vel[2] * 0.05;
                let ncell = [nx.floor() as i32, cell[1], nz.floor() as i32];
                if ncell != cell && !is_rail(w.get(ncell[0], ncell[1], ncell[2])) {
                    // Check perpendicular rail for a smooth 90-degree corner turn
                    let sp = next.vel[0].hypot(next.vel[2]);
                    let mut turned = false;
                    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                        let cand = [cell[0] + dx, cell[1], cell[2] + dz];
                        if is_rail(w.get(cand[0], cand[1], cand[2]))
                            && (dx as f32 * next.vel[0] + dz as f32 * next.vel[2]) >= -0.01
                        {
                            next.vel[0] = dx as f32 * sp;
                            next.vel[2] = dz as f32 * sp;
                            next.pos[0] = cell[0] as f32 + 0.5 + dx as f32 * 0.08;
                            next.pos[2] = cell[2] as f32 + 0.5 + dz as f32 * 0.08;
                            turned = true;
                            break;
                        }
                    }
                    if !turned {
                        next.vel[0] = 0.;
                        next.vel[2] = 0.;
                    }
                } else {
                    next.pos[0] = nx;
                    next.pos[2] = nz;
                }
                next.pos[1] = cell[1] as f32 + 0.12;
                if next.vel[0].hypot(next.vel[2]) > 0.05 {
                    next.yaw = next.vel[0].atan2(next.vel[2]);
                }
                let new_cell = [next.pos[0].floor() as i32, cell[1], next.pos[2].floor() as i32];
                if rb == DETECTOR_RAIL || w.get(new_cell[0], new_cell[1], new_cell[2]) == DETECTOR_RAIL {
                    detector_updates.push(cell);
                    if new_cell != cell {
                        detector_updates.push(new_cell);
                    }
                }
            } else {
                next.vel[0] *= 0.7;
                next.vel[2] *= 0.7;
            }
        } else {
            // Oak Boat: high-speed smooth water sailing!
            if next.rider {
                let fwd = crate::world::direction(p_yaw, 0.);
                let right = [p_yaw.cos(), 0., p_yaw.sin()];
                let accel = 1.15;
                next.vel[0] += (fwd[0] * move_fwd + right[0] * move_side) * accel;
                next.vel[2] += (fwd[2] * move_fwd + right[2] * move_side) * accel;
                let sp = next.vel[0].hypot(next.vel[2]);
                if sp > 7.5 {
                    next.vel[0] *= 7.5 / sp;
                    next.vel[2] *= 7.5 / sp;
                }
                next.yaw = p_yaw;
            }
            next.vel[0] *= 0.88;
            next.vel[2] *= 0.88;
            let nx = next.pos[0] + next.vel[0] * 0.05;
            let nz = next.pos[2] + next.vel[2] * 0.05;
            let [bx, by, bz] = [nx.floor() as i32, (next.pos[1] - 0.25).floor() as i32, nz.floor() as i32];
            if World::inside(bx, by, bz) && !crate::content::solid(w.get(bx, by + 1, bz)) {
                next.pos[0] = nx;
                next.pos[2] = nz;
                if crate::water::is(w.get(bx, by, bz)) {
                    next.pos[1] = by as f32 + 0.45;
                }
            } else {
                next.vel[0] = 0.;
                next.vel[2] = 0.;
            }
        }
        if next.rider {
            w.player[0] = next.pos[0];
            w.player[1] = next.pos[1] + 0.15;
            w.player[2] = next.pos[2];
        }
        w.transport.vehicles[idx] = next;
    }
    for dp in detector_updates {
        let (chs, _) = redstone::update_near(w, dp);
        for c in chs {
            if !chunks.contains(&c) {
                chunks.push(c);
            }
        }
    }

    // 5. Fishing Bobber timer
    if let Some(bob) = &mut w.transport.bobber {
        if bob.wait > 0. {
            bob.wait = (bob.wait - 0.05).max(0.);
            if bob.wait == 0. {
                bob.bite = 2.5;
                toast = Some("BITE - PRESS B TO REEL");
            }
        } else if bob.bite > 0. {
            bob.bite = (bob.bite - 0.05).max(0.);
            if bob.bite == 0. {
                w.transport.bobber = None;
                toast = Some("FISH GOT AWAY");
            }
        }
    }

    (chunks, toast)
}

/// Generate a 16x16 animated Fire flame tile for block 146 (tile 496 at x=0, y=496).
pub fn fire_frame(frame: usize) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    let f = frame % 16;
    for y in 0..16usize {
        for x in 0..16usize {
            let sway = ((y + f) % 4) as i32 - 1;
            let wave = ((x as i32 + sway) * 3 + (y as i32) * 2 + f as i32 * 5) % 11;
            let height = 14 - ((x * 5 + f * 3) % 7);
            let i = (y * 16 + x) * 4;
            if y < 16 - height && wave < 5 {
                out[i..i + 4].copy_from_slice(&[0, 0, 0, 0]);
            } else if y >= 12 || (y >= 9 && (4..=11).contains(&x)) {
                out[i..i + 4].copy_from_slice(&[255, 246, 126, 255]);
            } else if y >= 6 {
                out[i..i + 4].copy_from_slice(&[255, 148, 22, 255]);
            } else if wave >= 4 {
                out[i..i + 4].copy_from_slice(&[232, 62, 14, 255]);
            } else {
                out[i..i + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    out
}

/// Paint block tiles at row y=496 (496..=501: Fire, Rail, Powered Off/On, Detector, Gravel)
/// and 9 item icons at row y=480, x=96..240 (items 254..=262).
pub fn paint(p: &mut [u8]) {
    let put = |buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]| {
        let k = 4 * ((ty + y) * 256 + tx + x);
        if k + 4 <= buf.len() {
            buf[k..k + 4].copy_from_slice(&c);
        }
    };

    // 496: Initial Fire frame
    let ff = fire_frame(0);
    for y in 0..16 {
        for x in 0..16 {
            let s = (y * 16 + x) * 4;
            put(p, 0, 496, x, y, [ff[s], ff[s + 1], ff[s + 2], ff[s + 3]]);
        }
    }

    // 497 (Rail), 498 (Powered Off), 499 (Powered On), 500 (Detector Rail)
    for (slot, kind) in [(1usize, 0), (2, 1), (3, 2), (4, 3)] {
        for y in 0..16 {
            for x in 0..16 {
                let rail_bar = x == 2 || x == 3 || x == 12 || x == 13;
                let tie = y == 2 || y == 6 || y == 10 || y == 14;
                let center_strip = (x == 7 || x == 8) && (2..=13).contains(&y);
                let pad = (5..=10).contains(&x) && (5..=10).contains(&y);
                let c = if kind == 3 && pad {
                    if x == 7 || x == 8 || y == 7 || y == 8 {
                        [188, 42, 36, 255]
                    } else {
                        [134, 138, 146, 255]
                    }
                } else if (kind == 1 || kind == 2) && center_strip {
                    if kind == 2 { [255, 52, 36, 255] } else { [112, 26, 26, 255] }
                } else if rail_bar {
                    if kind == 1 || kind == 2 {
                        if x == 2 || x == 12 { [252, 212, 66, 255] } else { [198, 148, 28, 255] }
                    } else if x == 2 || x == 12 {
                        [204, 212, 222, 255]
                    } else {
                        [132, 140, 152, 255]
                    }
                } else if tie && (1..=14).contains(&x) {
                    [138, 96, 50, 255]
                } else {
                    [0, 0, 0, 0]
                };
                put(p, slot * 16, 496, x, y, c);
            }
        }
    }

    // 501: Gravel block (speckled gray/brown pebbles)
    for y in 0..16 {
        for x in 0..16 {
            let n = ((x * 37 + y * 59 + x * y * 13) % 17) as u8;
            let c = if n < 4 {
                [92, 88, 86, 255]
            } else if n < 9 {
                [128, 124, 120, 255]
            } else if n < 14 {
                [152, 146, 140, 255]
            } else {
                [108, 98, 92, 255]
            };
            put(p, 5 * 16, 496, x, y, c);
            // Also copy into item 262 icon (x=224, y=480)
            put(p, 14 * 16, 480, x, y, c);
        }
    }

    // Item icons at row y=480, slots 6..=13 (items 254..=261)
    for slot in 6..=13 {
        for y in 0..16 {
            for x in 0..16 {
                put(p, slot * 16, 480, x, y, [0, 0, 0, 0]);
            }
        }
    }
    // 254 (slot 6), 255 (slot 7), 256 (slot 8): copy rail tiles 497, 499, 500
    for (dst_slot, src_slot) in [(6usize, 1usize), (7, 3), (8, 4)] {
        for y in 0..16 {
            for x in 0..16 {
                let s = 4 * ((496 + y) * 256 + src_slot * 16 + x);
                let c = [p[s], p[s + 1], p[s + 2], p[s + 3]];
                put(p, dst_slot * 16, 480, x, y, c);
            }
        }
    }
    for y in 0..16i32 {
        for x in 0..16i32 {
            let px = x as usize;
            let py = y as usize;
            // 257 (slot 9, x=144): Minecart icon
            let tub = (2..=13).contains(&x) && (5..=11).contains(&y);
            let inside = (4..=11).contains(&x) && (6..=8).contains(&y);
            let wheel = (y == 12 || y == 13) && ((4..=5).contains(&x) || (10..=11).contains(&x));
            if wheel {
                put(p, 9 * 16, 480, px, py, [46, 50, 56, 255]);
            } else if inside {
                put(p, 9 * 16, 480, px, py, [56, 60, 68, 255]);
            } else if tub {
                put(p, 9 * 16, 480, px, py, if x == 2 || x == 13 || y == 11 { [86, 92, 102, 255] } else { [156, 164, 176, 255] });
            }

            // 258 (slot 10, x=160): Oak Boat icon
            let hull = (2..=13).contains(&x) && (7..=12).contains(&y)
                && !((x == 2 || x == 13) && y >= 11);
            let oar = (y == 5 || y == 6) && (x == 5 || x == 10);
            if oar {
                put(p, 10 * 16, 480, px, py, [196, 154, 96, 255]);
            } else if hull {
                let rim = y == 7 || x == 2 || x == 13 || y == 12;
                let cavity = (4..=11).contains(&x) && (8..=9).contains(&y);
                put(p, 10 * 16, 480, px, py, if cavity { [112, 74, 38, 255] } else if rim { [126, 84, 42, 255] } else { [178, 130, 72, 255] });
            }

            // 259 (slot 11, x=176): Fishing Rod icon
            let rod = (x + y == 15) && (3..=12).contains(&x);
            let line = x == 12 && (4..=11).contains(&y);
            let hook = (y == 12 && (11..=12).contains(&x)) || (y == 11 && x == 10);
            if hook {
                put(p, 11 * 16, 480, px, py, [224, 56, 46, 255]);
            } else if line {
                put(p, 11 * 16, 480, px, py, [232, 238, 246, 255]);
            } else if rod {
                put(p, 11 * 16, 480, px, py, [154, 104, 52, 255]);
            }

            // 260 (slot 12, x=192): Raw Cod & 261 (slot 13, x=208): Cooked Cod
            let body = (x - 8).pow(2) + (y - 8).pow(2) * 3 <= 30;
            let tail = (x == 2 || x == 3) && (6..=10).contains(&y);
            let eye = x == 11 && y == 7;
            if eye {
                put(p, 12 * 16, 480, px, py, [24, 28, 36, 255]);
                put(p, 13 * 16, 480, px, py, [24, 28, 36, 255]);
            } else if body || tail {
                let raw_c = if y < 8 { [164, 186, 206, 255] } else { [218, 208, 192, 255] };
                let cook_c = if y < 8 { [176, 118, 56, 255] } else { [226, 178, 108, 255] };
                put(p, 12 * 16, 480, px, py, raw_c);
                put(p, 13 * 16, 480, px, py, cook_c);
            }
        }
    }
}

/// Visual demo for v0.43 screenshot: Rails + Powered Rail + Detector Rail + Minecart,
/// Water channel with Oak Boat & cast Fishing Bobber, Gravel pile, and lit Fire!
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.bag.slots.fill(Stack::default());
    for (i, (id, n)) in [
        (ITEM_FISHING_ROD, 1),
        (ITEM_RAIL, 16),
        (ITEM_POWERED_RAIL, 6),
        (ITEM_DETECTOR_RAIL, 6),
        (ITEM_MINECART, 1),
        (ITEM_BOAT, 1),
        (ITEM_RAW_COD, 4),
        (ITEM_COOKED_COD, 4),
        (ITEM_GRAVEL, 16),
    ]
    .into_iter()
    .enumerate()
    {
        w.bag.slots[i] = Stack {
            id,
            count: n,
            wear: crate::registry::initial_wear(id),
        };
    }
    w.bag.hotbar = 0;
    w.sync_bag();
    // Rail track with Powered Rail ON, Detector Rail + Minecart, and Redstone Lamp
    w.set(57, 10, 57, redstone::TORCH);
    w.set(58, 10, 57, POWERED_RAIL_OFF);
    w.set(59, 10, 57, RAIL);
    w.set(60, 10, 57, DETECTOR_RAIL);
    w.set(60, 10, 56, redstone::LAMP_OFF);
    w.set(61, 10, 57, RAIL);
    w.transport.vehicles.push(Vehicle {
        kind: VEHICLE_MINECART,
        pos: [60.5, 10.12, 57.5],
        vel: [0.; 3],
        yaw: 1.57,
        rider: false,
    });
    // Water pool with Oak Boat & Fishing Bobber
    for z in 54..=56 {
        for x in 61..=64 {
            w.set(x, 9, z, 23);
        }
    }
    w.transport.vehicles.push(Vehicle {
        kind: VEHICLE_BOAT,
        pos: [62.5, 9.45, 55.5],
        vel: [0.; 3],
        yaw: 0.4,
        rider: false,
    });
    w.transport.bobber = Some(Bobber {
        pos: [61.4, 9.88, 55.6],
        wait: 0.,
        bite: 1.8,
    });
    // Gravel + Fire on Ember Rock (67)
    w.set(58, 10, 55, GRAVEL);
    w.set(59, 10, 55, 67);
    w.set(59, 11, 55, FIRE);
    let _ = redstone::update_near(&mut w, [60, 10, 57]);
    w.actors.clear();
    w.player = [60.3, 10.6, 60.8, 0., -0.25];
    w.game_time = 120.0;
    w
}

/// Comprehensive ARM64 contract test for v0.43 Environment & Transport:
/// Falling Sand & Gravel gravity, Fire ignite/spread/burn/rain-extinguish,
/// Rails + Powered Rail boost + Detector Rail power + Minecart & Oak Boat riding,
/// Fishing Rod cast/bite/catch + Furnace cooking Raw Cod -> Cooked Cod, and Save v37 (BRKTRN01).
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 63.5, 0., 0.];
    w.set(61, 10, 63, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    for (id, count) in [
        (37, 24),
        (15, 12),
        (85, 12),
        (redstone::ITEM_DUST, 6),
        (redstone::ITEM_PLATE, 4),
        (8, 12),
        (68, 6),
    ] {
        w.bag.add(Stack { id, count, wear: 0 }).unwrap();
    }
    w.sync_bag();

    // 1. Craft all 6 transport & fishing recipes in Survival
    for name in [
        "16 RAILS",
        "6 POWERED RAILS",
        "6 DETECTOR RAILS",
        "MINECART",
        "OAK BOAT",
        "FISHING ROD",
    ] {
        let idx = crate::content::RECIPES
            .iter()
            .position(|r| r.name == name)
            .expect(name);
        assert!(crate::content::CRAFT_BOOK.contains(&idx), "missing from CRAFT_BOOK: {}", name);
        w.craft(idx).unwrap();
    }
    assert_eq!(w.bag.total(ITEM_RAIL), 16);
    assert_eq!(w.bag.total(ITEM_POWERED_RAIL), 6);
    assert_eq!(w.bag.total(ITEM_DETECTOR_RAIL), 6);
    assert_eq!(w.bag.total(ITEM_MINECART), 1);
    assert_eq!(w.bag.total(ITEM_BOAT), 1);
    assert_eq!(w.bag.total(ITEM_FISHING_ROD), 1);

    // 2. Falling Sand (4) & Gravel (151) gravity
    w.set(55, 13, 55, 4);
    w.set(56, 13, 55, GRAVEL);
    for _ in 0..8 {
        let _ = tick_20hz(&mut w, 0., 0., false);
    }
    assert_eq!(w.get(55, 13, 55), 0);
    assert_eq!(w.get(55, 10, 55), 4);
    assert_eq!(w.get(56, 13, 55), 0);
    assert_eq!(w.get(56, 10, 55), GRAVEL);

    // 3. Fire ignite, spread to flammable Planks, player burning, and Rain/Water extinguish
    w.set(58, 10, 55, 8); // Planks
    ignite(&mut w, [58, 11, 55]).unwrap();
    assert_eq!(w.get(58, 11, 55), FIRE);
    w.player = [58.5, 11.0, 55.5, 0., 0.];
    let _ = tick_20hz(&mut w, 0., 0., false);
    assert!(w.transport.burn_timer >= 5.5, "standing in fire must ignite player");
    w.raining = true;
    w.player = [60.5, 10., 63.5, 0., 0.];
    for _ in 0..25 {
        let _ = tick_20hz(&mut w, 0., 0., false);
    }
    assert_eq!(w.get(58, 11, 55), 0, "rain must extinguish exposed fire");
    w.raining = false;

    // 4. Rails + Powered Rail boost + Detector Rail triggers Redstone Lamp + Minecart riding
    w.set(57, 10, 58, redstone::TORCH);
    w.set(58, 10, 58, POWERED_RAIL_OFF);
    w.set(59, 10, 58, RAIL);
    w.set(60, 10, 58, DETECTOR_RAIL);
    w.set(60, 10, 57, redstone::LAMP_OFF);
    w.set(61, 10, 58, RAIL);
    let _ = redstone::update_near(&mut w, [59, 10, 58]);
    assert_eq!(w.get(58, 10, 58), POWERED_RAIL_ON);
    // Place Minecart on Powered Rail -> launches along track -> triggers Detector Rail!
    w.transport.vehicles.push(Vehicle {
        kind: VEHICLE_MINECART,
        pos: [58.5, 10.12, 58.5],
        vel: [0.; 3],
        yaw: 0.,
        rider: true,
    });
    let mut lamp_lit = false;
    for _ in 0..20 {
        let _ = tick_20hz(&mut w, 0., 0., false);
        if w.get(60, 10, 57) == redstone::LAMP_ON {
            lamp_lit = true;
            break;
        }
    }
    assert!(lamp_lit, "Minecart boosted by Powered Rail must trigger Detector Rail & Lamp!");
    // Dismount cleanly via jump
    let _ = tick_20hz(&mut w, 0., 0., true);
    assert!(!is_riding(&w));

    // 5. Oak Boat sails across water
    for x in 63..=68 {
        w.set(x, 9, 58, 23);
    }
    w.transport.vehicles.push(Vehicle {
        kind: VEHICLE_BOAT,
        pos: [63.5, 9.45, 58.5],
        vel: [0.; 3],
        yaw: 1.57,
        rider: true,
    });
    w.player = [63.5, 9.6, 58.5, std::f32::consts::FRAC_PI_2, 0.];
    for _ in 0..10 {
        let _ = tick_20hz(&mut w, 1.0, 0., false);
    }
    assert!(w.transport.vehicles[1].pos[0] > 64.5, "Oak Boat must sail forward across water");
    w.transport.vehicles[1].rider = false;

    // 6. Fishing Rod cast -> bite -> catch Raw Cod + Furnace cooks Raw Cod -> Cooked Cod
    let rod_slot = w.bag.slots.iter().position(|s| s.id == ITEM_FISHING_ROD).unwrap();
    if rod_slot >= 9 {
        w.bag.slots.swap(0, rod_slot);
        w.bag.hotbar = 0;
    } else {
        w.bag.hotbar = rod_slot as u8;
    }
    w.sync_bag();
    w.transport.bobber = Some(Bobber {
        pos: [64.5, 9.88, 58.5],
        wait: 0.05,
        bite: 0.,
    });
    let (_, bite_msg) = tick_20hz(&mut w, 0., 0., false);
    assert_eq!(bite_msg, Some("BITE - PRESS B TO REEL"));
    let (catch_msg, _) = use_action(&mut w, None).unwrap();
    assert!(catch_msg.contains("CAUGHT RAW COD"));
    assert_eq!(w.bag.total(ITEM_RAW_COD), 1);
    assert_eq!(crate::containers::smelt(ITEM_RAW_COD), Some(ITEM_COOKED_COD));
    assert!(crate::survival::food_profile(ITEM_COOKED_COD).is_some());

    // 7. Save v37 roundtrip & BRKTRN01 corruption guard
    let path = dir.join("transport-v37.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.transport.vehicles.len(), 2);
    assert_eq!(reopened.transport.catches, 1);
    let mut raw = Vec::new();
    w.transport.encode(&mut raw)?;
    raw[0] = b'Z';
    assert!(Transport::decode(&raw, raw.len()).is_err());

    println!("V043_GRAVITY_FIRE_RAILS_POWERED_DETECTOR_MINECART_BOAT_FISHING_SAVE37_PASS");
    Ok(())
}
