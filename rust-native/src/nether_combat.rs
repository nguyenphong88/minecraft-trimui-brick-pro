//! BrickRust 0.44: Deep Nether & Combat Depth — Ancient Debris & Netherite Smithing Upgrade,
//! Respawn Anchor, Campfire cooking, Crossbow, Loyalty Trident, Mace fall-smash, Totem of Undying,
//! Looting / Silk Touch / Fortune enchants, Fire-cooked mob drops, persisted in BRKNTH01 (save v38).
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    world::World,
};
use std::{collections::BTreeMap, io, path::Path};

pub const ANCIENT_DEBRIS: u8 = 152;
pub const RESPAWN_ANCHOR: u8 = 153;
pub const CAMPFIRE: u8 = 154;

pub const ITEM_ANCIENT_DEBRIS: u16 = 263;
pub const ITEM_NETHERITE_SCRAP: u16 = 264;
pub const ITEM_NETHERITE_INGOT: u16 = 265;
pub const ITEM_NETHERITE_SWORD: u16 = 266;
pub const ITEM_NETHERITE_PICK: u16 = 267;
pub const ITEM_CROSSBOW: u16 = 268;
pub const ITEM_RESPAWN_ANCHOR: u16 = 269;
pub const ITEM_CAMPFIRE: u16 = 270;
pub const ITEM_TOTEM: u16 = 271;
pub const ITEM_TRIDENT: u16 = 272;
pub const ITEM_MACE: u16 = 273;

pub const PROJ_BOLT: u8 = 1;
pub const PROJ_TRIDENT: u8 = 2;

const MAX_STATIONS: usize = 32;
const MAGIC: &[u8; 8] = b"BRKNTH01";

#[derive(Clone, Debug, PartialEq)]
pub struct Projectile {
    pub kind: u8,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub damage: u8,
    pub life: f32,
    pub returning: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetherCombat {
    pub anchors: BTreeMap<[i32; 3], u8>,
    pub campfires: BTreeMap<[i32; 3], [(u16, u16); 4]>,
    pub crossbow_loaded: bool,
    pub totem_saves: u32,
    pub totem_flash: f32,
    pub projectiles: Vec<Projectile>,
}

impl NetherCombat {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.anchors.len() > MAX_STATIONS || self.campfires.len() > MAX_STATIONS {
            return Err("too many nether/combat stations");
        }
        for (&p, &chg) in &self.anchors {
            if !World::inside(p[0], p[1], p[2]) || chg > 4 {
                return Err("invalid respawn anchor");
            }
        }
        for (&p, slots) in &self.campfires {
            if !World::inside(p[0], p[1], p[2]) {
                return Err("invalid campfire pos");
            }
            for &(id, ticks) in slots {
                if id != 0 && ticks > 200 {
                    return Err("invalid campfire timer");
                }
            }
        }
        Ok(())
    }

    pub fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        let start = out.len();
        out.extend_from_slice(MAGIC);
        out.push(self.crossbow_loaded as u8);
        out.extend_from_slice(&self.totem_saves.to_le_bytes());
        out.push(self.anchors.len() as u8);
        for (&p, &chg) in &self.anchors {
            for c in p {
                out.extend_from_slice(&(c as u16).to_le_bytes());
            }
            out.push(chg);
        }
        out.push(self.campfires.len() as u8);
        for (&p, slots) in &self.campfires {
            for c in p {
                out.extend_from_slice(&(c as u16).to_le_bytes());
            }
            for &(id, ticks) in slots {
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&ticks.to_le_bytes());
            }
        }
        let body_len = (out.len() - start) as u32;
        out.extend_from_slice(&body_len.to_le_bytes());
        Ok(())
    }

    pub fn decode(data: &[u8], end: usize) -> io::Result<(Self, usize)> {
        let bad = || io::Error::other("invalid nether_combat record");
        let len_start = end.checked_sub(4).ok_or_else(bad)?;
        let body_len = u32::from_le_bytes(data[len_start..end].try_into().unwrap()) as usize;
        let start = len_start.checked_sub(body_len).ok_or_else(bad)?;
        let raw = data.get(start..len_start).ok_or_else(bad)?;
        if raw.len() < 15 || !raw.starts_with(MAGIC) {
            return Err(bad());
        }
        let crossbow_loaded = match raw[8] {
            0 => false,
            1 => true,
            _ => return Err(bad()),
        };
        let totem_saves = u32::from_le_bytes(raw[9..13].try_into().unwrap());
        let mut o = 13usize;
        let na = raw[o] as usize;
        o += 1;
        if na > MAX_STATIONS || o + na * 7 + 1 > raw.len() {
            return Err(bad());
        }
        let mut anchors = BTreeMap::new();
        for _ in 0..na {
            let x = u16::from_le_bytes(raw[o..o + 2].try_into().unwrap()) as i32;
            let y = u16::from_le_bytes(raw[o + 2..o + 4].try_into().unwrap()) as i32;
            let z = u16::from_le_bytes(raw[o + 4..o + 6].try_into().unwrap()) as i32;
            let chg = raw[o + 6];
            o += 7;
            anchors.insert([x, y, z], chg);
        }
        let nc = raw[o] as usize;
        o += 1;
        if nc > MAX_STATIONS || o + nc * 22 != raw.len() {
            return Err(bad());
        }
        let mut campfires = BTreeMap::new();
        for _ in 0..nc {
            let x = u16::from_le_bytes(raw[o..o + 2].try_into().unwrap()) as i32;
            let y = u16::from_le_bytes(raw[o + 2..o + 4].try_into().unwrap()) as i32;
            let z = u16::from_le_bytes(raw[o + 4..o + 6].try_into().unwrap()) as i32;
            o += 6;
            let mut slots = [(0u16, 0u16); 4];
            for s in &mut slots {
                let id = u16::from_le_bytes(raw[o..o + 2].try_into().unwrap());
                let ticks = u16::from_le_bytes(raw[o + 2..o + 4].try_into().unwrap());
                o += 4;
                *s = (id, ticks);
            }
            campfires.insert([x, y, z], slots);
        }
        let out = Self {
            anchors,
            campfires,
            crossbow_loaded,
            totem_saves,
            totem_flash: 0.,
            projectiles: Vec::new(),
        };
        out.validate().map_err(io::Error::other)?;
        Ok((out, start))
    }
}

pub fn recipes() -> [Recipe; 7] {
    [
        Recipe {
            name: "NETHERITE INGOT",
            cost: &[(ITEM_NETHERITE_SCRAP, 4), (85, 4)],
            output: Output::Item(ITEM_NETHERITE_INGOT, 1),
            bench: true,
        },
        Recipe {
            name: "RESPAWN ANCHOR",
            cost: &[(56, 6), (75, 3)],
            output: Output::Item(ITEM_RESPAWN_ANCHOR, 1),
            bench: true,
        },
        Recipe {
            name: "CAMPFIRE",
            cost: &[(5, 3), (15, 3), (14, 1)],
            output: Output::Item(ITEM_CAMPFIRE, 1),
            bench: true,
        },
        Recipe {
            name: "CROSSBOW",
            cost: &[(15, 3), (68, 2), (37, 1)],
            output: Output::Item(ITEM_CROSSBOW, 1),
            bench: true,
        },
        Recipe {
            name: "TRIDENT",
            cost: &[(86, 3), (37, 2)],
            output: Output::Item(ITEM_TRIDENT, 1),
            bench: true,
        },
        Recipe {
            name: "MACE",
            cost: &[(ITEM_NETHERITE_INGOT, 1), (15, 2)],
            output: Output::Item(ITEM_MACE, 1),
            bench: true,
        },
        Recipe {
            name: "TOTEM OF UNDYING",
            cost: &[(85, 4), (39, 1)],
            output: Output::Item(ITEM_TOTEM, 1),
            bench: true,
        },
    ]
}

pub fn is_campfire_food(id: u16) -> bool {
    matches!(id, 30 | 73 | 76 | 93 | 95 | 193 | 198 | 260)
}

pub fn on_remove(w: &mut World, p: [i32; 3], id: u8) {
    if id == RESPAWN_ANCHOR {
        w.nether.anchors.remove(&p);
    } else if id == CAMPFIRE {
        w.nether.campfires.remove(&p);
    }
}

/// Upgrade held Diamond Sword (122) or Diamond Pickaxe (120) with 1 Netherite Ingot (265)
/// at a Smithing Table (block 47), preserving existing enchantment!
pub fn smithing_upgrade(w: &mut World) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let idx = w.bag.hotbar as usize;
    let cur = w.bag.slots[idx];
    let target = match cur.id {
        122 => ITEM_NETHERITE_SWORD,
        120 => ITEM_NETHERITE_PICK,
        _ => return Err("HOLD DIAMOND SWORD OR PICKAXE"),
    };
    if !w.creative {
        if w.bag.total(ITEM_NETHERITE_INGOT) < 1 {
            return Err("NEED 1 NETHERITE INGOT");
        }
        w.bag.take(ITEM_NETHERITE_INGOT, 1)?;
    }
    w.bag.slots[idx] = Stack {
        id: target,
        count: 1,
        wear: crate::registry::initial_wear(target),
    };
    // Existing enchantment in w.enchants.slots[idx] is preserved automatically!
    w.sync_bag();
    w.dirty = true;
    Ok(if target == ITEM_NETHERITE_SWORD {
        "UPGRADED TO NETHERITE SWORD"
    } else {
        "UPGRADED TO NETHERITE PICKAXE"
    })
}

/// Mace falling smash bonus: +3 damage per block fallen (up to +24) when vy < -1.5.
pub fn mace_smash_bonus(w: &World, vy: f32) -> u8 {
    if !w.bag.enabled || w.bag.active().id != ITEM_MACE || vy >= -1.5 {
        return 0;
    }
    (((-vy) - 1.5) * 2.5).round().clamp(3.0, 24.0) as u8
}

/// Intercept fatal damage (health == 0) when a Totem of Undying (271) is in the hotbar.
pub fn try_totem_save(w: &mut World) -> bool {
    if w.creative || !w.bag.enabled || w.health > 0 {
        return false;
    }
    let Some(slot) = (0..9).find(|&i| w.bag.slots[i].id == ITEM_TOTEM && w.bag.slots[i].count > 0)
    else {
        return false;
    };
    w.bag.slots[slot].count -= 1;
    if w.bag.slots[slot].count == 0 {
        w.bag.slots[slot] = Stack::default();
    }
    w.health = 8;
    w.effects.regen = w.effects.regen.max(5.0);
    w.effects.fire_res = w.effects.fire_res.max(15.0);
    w.transport.burn_timer = 0.0;
    w.nether.totem_saves = w.nether.totem_saves.saturating_add(1);
    w.nether.totem_flash = 1.5;
    w.sync_bag();
    w.dirty = true;
    println!("TOTEM_OF_UNDYING_ACTIVATED saves={}", w.nether.totem_saves);
    true
}

/// B-interact handler for Smithing Table (47), Respawn Anchor (153), Campfire (154),
/// Crossbow (268), and Loyalty Trident (272).
pub fn interact(
    w: &mut World,
    hit: Option<([i32; 3], [i32; 3])>,
) -> Option<(String, Vec<[i32; 2]>)> {
    let held = if w.bag.enabled { w.bag.active().id } else { 0 };

    if let Some((p, _)) = hit {
        let b = w.get(p[0], p[1], p[2]);
        // 1. Smithing Table (47): upgrade Diamond Sword/Pick with Netherite Ingot
        if b == 47 && matches!(held, 120 | 122) {
            return Some((
                smithing_upgrade(w).unwrap_or_else(|e| e).into(),
                vec![],
            ));
        }
        // 2. Respawn Anchor (153): charge with Glowstone (75), set Nether spawn, or explode outside Nether
        if b == RESPAWN_ANCHOR {
            let cur = w.nether.anchors.get(&p).copied().unwrap_or(0);
            if held == 75 {
                if cur >= 4 {
                    return Some(("ANCHOR FULL - 4/4 CHARGES".into(), vec![]));
                }
                if !w.creative && w.bag.take(75, 1).is_err() {
                    return Some(("NEED GLOWSTONE".into(), vec![]));
                }
                w.sync_bag();
                if w.nether.anchors.len() < MAX_STATIONS || w.nether.anchors.contains_key(&p) {
                    w.nether.anchors.insert(p, cur + 1);
                }
                w.dirty = true;
                return Some((format!("ANCHOR CHARGED {}/4", cur + 1), vec![]));
            }
            if cur == 0 {
                return Some(("CHARGE ANCHOR WITH GLOWSTONE".into(), vec![]));
            }
            if crate::gates::kind(w.seed) == 1 {
                w.spawn = [p[0] as f32 + 0.5, (p[1] + 1) as f32, p[2] as f32 + 0.5];
                w.dirty = true;
                return Some((format!("NETHER RESPAWN SET - {}/4", cur), vec![]));
            } else {
                // Bedrock parity: activating a charged Respawn Anchor outside Nether explodes!
                w.nether.anchors.remove(&p);
                w.set(p[0], p[1], p[2], 0);
                w.explode([p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5]);
                let mut chunks = Vec::new();
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        chunks.push([(p[0] / 16 + dx).max(0), (p[2] / 16 + dz).max(0)]);
                    }
                }
                return Some(("ANCHOR EXPLODED - NETHER ONLY".into(), chunks));
            }
        }
        // 3. Campfire (154): place raw cookable food onto up to 4 cooking slots
        if b == CAMPFIRE {
            if is_campfire_food(held) {
                let slots = w.nether.campfires.entry(p).or_insert([(0, 0); 4]);
                if let Some(empty) = slots.iter_mut().find(|s| s.0 == 0) {
                    *empty = (held, 100); // 100 ticks = 5 seconds
                    if !w.creative {
                        let _ = w.bag.take(held, 1);
                        w.sync_bag();
                    }
                    w.dirty = true;
                    return Some(("COOKING ON CAMPFIRE".into(), vec![]));
                }
                return Some(("CAMPFIRE FULL - 4/4 SLOTS".into(), vec![]));
            }
            let active = w
                .nether
                .campfires
                .get(&p)
                .map(|s| s.iter().filter(|x| x.0 != 0).count())
                .unwrap_or(0);
            return Some((format!("CAMPFIRE COOKING {}/4", active), vec![]));
        }
    }

    // 4. Crossbow (268): load bolt or fire high-velocity bolt
    if held == ITEM_CROSSBOW {
        if !w.nether.crossbow_loaded {
            if !w.creative && w.bag.take(36, 1).is_err() {
                return Some(("NEED ARROWS FOR CROSSBOW".into(), vec![]));
            }
            w.nether.crossbow_loaded = true;
            w.sync_bag();
            w.dirty = true;
            return Some(("CROSSBOW LOADED".into(), vec![]));
        }
        if w.nether.projectiles.len() >= 12 {
            return Some(("WAIT FOR BOLTS".into(), vec![]));
        }
        w.nether.crossbow_loaded = false;
        let dir = crate::world::direction(w.player[3], w.player[4]);
        w.nether.projectiles.push(Projectile {
            kind: PROJ_BOLT,
            pos: [w.player[0], w.player[1] + 1.54, w.player[2]],
            vel: dir.map(|v| v * 34.0),
            damage: 11,
            life: 3.0,
            returning: false,
        });
        if !w.creative {
            let idx = w.bag.hotbar as usize;
            let enc = w.enchants.slots[idx];
            if !w.enchants.should_skip_wear(enc) {
                w.bag.slots[idx].wear = w.bag.slots[idx].wear.saturating_sub(1);
                if w.bag.slots[idx].wear == 0 {
                    w.bag.slots[idx] = Stack::default();
                }
            }
            w.sync_bag();
        }
        w.dirty = true;
        return Some(("CROSSBOW FIRED".into(), vec![]));
    }

    // 5. Loyalty Trident (272): throw ranged trident projectile that returns automatically
    if held == ITEM_TRIDENT {
        if w.nether.projectiles.iter().any(|p| p.kind == PROJ_TRIDENT) {
            return Some(("TRIDENT RETURNING".into(), vec![]));
        }
        let dir = crate::world::direction(w.player[3], w.player[4]);
        w.nether.projectiles.push(Projectile {
            kind: PROJ_TRIDENT,
            pos: [w.player[0], w.player[1] + 1.54, w.player[2]],
            vel: dir.map(|v| v * 26.0),
            damage: 10,
            life: 2.5,
            returning: false,
        });
        if !w.creative {
            let idx = w.bag.hotbar as usize;
            let enc = w.enchants.slots[idx];
            if !w.enchants.should_skip_wear(enc) {
                w.bag.slots[idx].wear = w.bag.slots[idx].wear.saturating_sub(1);
                if w.bag.slots[idx].wear == 0 {
                    w.bag.slots[idx] = Stack::default();
                }
            }
            w.sync_bag();
        }
        w.dirty = true;
        return Some(("TRIDENT THROWN".into(), vec![]));
    }

    None
}

/// 20Hz simulation for Campfire cooking, Crossbow bolts & Loyalty Tridents, and Totem flash decay.
pub fn tick_20hz(w: &mut World) -> (Vec<[i32; 2]>, Option<String>) {
    let mut toast: Option<String> = None;
    w.nether.totem_flash = (w.nether.totem_flash - 0.05).max(0.0);

    // 1. Campfire cooking ticks
    let mut cooked_drops: Vec<([i32; 3], u16)> = Vec::new();
    let camp_keys: Vec<[i32; 3]> = w.nether.campfires.keys().copied().collect();
    for p in camp_keys {
        if w.get(p[0], p[1], p[2]) != CAMPFIRE {
            w.nether.campfires.remove(&p);
            continue;
        }
        if let Some(slots) = w.nether.campfires.get_mut(&p) {
            for s in slots.iter_mut() {
                if s.0 != 0 {
                    if s.1 <= 1 {
                        if let Some(out_id) = crate::containers::smelt(s.0) {
                            cooked_drops.push((p, out_id));
                        }
                        *s = (0, 0);
                    } else {
                        s.1 -= 1;
                    }
                }
            }
        }
    }
    for (p, out_id) in cooked_drops {
        let st = Stack {
            id: out_id,
            count: 1,
            wear: 0,
        };
        if w.life.enabled {
            let _ = w.life.spawn(
                st,
                [p[0] as f32 + 0.5, p[1] as f32 + 0.7, p[2] as f32 + 0.5],
                [0., 2.4, 0.],
                0.2,
                crate::world_life::LOOT_LIMIT,
            );
        } else if w.bag.enabled {
            let _ = w.bag.add(st);
            w.sync_bag();
        }
        toast = Some(format!("COOKED {}", crate::bag::name(out_id)));
        w.dirty = true;
    }

    // 2. Crossbow bolts & Loyalty Tridents
    if !w.nether.projectiles.is_empty() {
        let mut list = std::mem::take(&mut w.nether.projectiles);
        let mut keep = Vec::new();
        for mut pr in list.drain(..) {
            pr.life -= 0.05;
            if pr.life <= 0.0 {
                continue;
            }
            if pr.returning {
                let target = [w.player[0], w.player[1] + 1.2, w.player[2]];
                let dx = target[0] - pr.pos[0];
                let dy = target[1] - pr.pos[1];
                let dz = target[2] - pr.pos[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist < 1.1 {
                    toast = Some("TRIDENT RETURNED".into());
                    continue;
                }
                let sp = 24.0 / dist;
                pr.vel = [dx * sp, dy * sp, dz * sp];
                pr.pos[0] += pr.vel[0] * 0.05;
                pr.pos[1] += pr.vel[1] * 0.05;
                pr.pos[2] += pr.vel[2] * 0.05;
                keep.push(pr);
                continue;
            }
            pr.vel[1] -= if pr.kind == PROJ_BOLT { 3.2 } else { 7.5 } * 0.05;
            let mut struck = false;
            for _ in 0..4 {
                pr.pos[0] += pr.vel[0] * 0.0125;
                pr.pos[1] += pr.vel[1] * 0.0125;
                pr.pos[2] += pr.vel[2] * 0.0125;
                let cell = [
                    pr.pos[0].floor() as i32,
                    pr.pos[1].floor() as i32,
                    pr.pos[2].floor() as i32,
                ];
                if !World::inside(cell[0], cell[1], cell[2])
                    || crate::content::solid(w.get(cell[0], cell[1], cell[2]))
                {
                    struck = true;
                    break;
                }
                if let Some(idx) = w.actors.iter().position(|a| {
                    a.health > 0
                        && (a.pos[0] - pr.pos[0]).abs() < a.radius() + 0.35
                        && (a.pos[2] - pr.pos[2]).abs() < a.radius() + 0.35
                        && pr.pos[1] >= a.pos[1]
                        && pr.pos[1] <= a.pos[1] + a.height() + 0.2
                }) {
                    let _ = w.strike_ex(idx, Some(pr.damage), false);
                    w.gear.marked = 0.25;
                    toast = Some(if pr.kind == PROJ_BOLT {
                        "BOLT HIT".into()
                    } else {
                        "TRIDENT HIT".into()
                    });
                    struck = true;
                    break;
                }
            }
            if struck {
                if pr.kind == PROJ_TRIDENT {
                    pr.returning = true;
                    pr.life = 2.0;
                    keep.push(pr);
                }
            } else {
                keep.push(pr);
            }
        }
        w.nether.projectiles = keep;
    }

    (vec![], toast)
}

/// Paint atlas textures for v0.44:
/// - Row y=496, slots 6..=10 (tiles 502..=506): Ancient Debris, Respawn Anchor side/top, Campfire logs/flame
/// - Row y=496, slots 11..=15 (x=176..256): Netherite Scrap (264), Netherite Ingot (265), Netherite Sword (266), Netherite Pick (267), Crossbow (268)
/// - Row y=464, slots 12..=14 (x=192..240): Totem of Undying (271), Trident (272), Mace (273)
pub fn paint(p: &mut [u8]) {
    let put = |buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]| {
        let k = 4 * ((ty + y) * 256 + tx + x);
        if k + 4 <= buf.len() {
            buf[k..k + 4].copy_from_slice(&c);
        }
    };

    // 502 (x=96, y=496): Ancient Debris (spiral bronze/cinnamon bands in dark brown)
    for y in 0..16 {
        for x in 0..16 {
            let d = (x as i32 - 8).abs().max((y as i32 - 8).abs());
            let c = if d == 7 || d == 4 || d == 1 {
                [124, 96, 82, 255]
            } else if d == 6 || d == 3 {
                [84, 62, 54, 255]
            } else {
                [62, 46, 42, 255]
            };
            put(p, 96, 496, x, y, c);
        }
    }

    // 503 (x=112, y=496): Respawn Anchor side (obsidian + crying purple & gold band)
    for y in 0..16 {
        for x in 0..16 {
            let c = if (3..=5).contains(&y) {
                if (x + y) % 3 == 0 {
                    [246, 206, 78, 255]
                } else {
                    [156, 62, 232, 255]
                }
            } else if (x * 7 + y * 11) % 13 == 0 {
                [138, 54, 212, 255]
            } else {
                [30, 22, 44, 255]
            };
            put(p, 112, 496, x, y, c);
        }
    }

    // 504 (x=128, y=496): Respawn Anchor top (glowing golden-purple charge portal)
    for y in 0..16 {
        for x in 0..16 {
            let rim = x <= 1 || x >= 14 || y <= 1 || y >= 14;
            let mid = (4..=11).contains(&x) && (4..=11).contains(&y);
            let c = if rim {
                [30, 22, 44, 255]
            } else if mid {
                if (x + y) % 2 == 0 {
                    [255, 216, 76, 255]
                } else {
                    [198, 96, 255, 255]
                }
            } else {
                [122, 42, 188, 255]
            };
            put(p, 128, 496, x, y, c);
        }
    }

    // 505 (x=144, y=496): Campfire logs & glowing embers
    for y in 0..16 {
        for x in 0..16 {
            let c = if (5..=10).contains(&x) && (5..=10).contains(&y) {
                if (x + y) % 2 == 0 {
                    [255, 168, 28, 255]
                } else {
                    [232, 76, 18, 255]
                }
            } else if y % 4 < 2 {
                [118, 76, 40, 255]
            } else {
                [84, 52, 26, 255]
            };
            put(p, 144, 496, x, y, c);
        }
    }

    // 506 (x=160, y=496): Campfire icon/side glow
    for y in 0..16 {
        for x in 0..16 {
            let c = if y >= 10 {
                if x % 3 == 0 { [88, 56, 28, 255] } else { [124, 80, 42, 255] }
            } else if (4..=11).contains(&x) && y >= 3 {
                if y >= 7 { [255, 224, 86, 255] } else { [255, 118, 22, 255] }
            } else {
                [0, 0, 0, 0]
            };
            put(p, 160, 496, x, y, c);
        }
    }

    // Clear pure item icon slots first
    for &(tx, ty) in &[
        (176usize, 496usize),
        (192, 496),
        (208, 496),
        (224, 496),
        (240, 496),
        (192, 464),
        (208, 464),
        (224, 464),
    ] {
        for y in 0..16 {
            for x in 0..16 {
                put(p, tx, ty, x, y, [0, 0, 0, 0]);
            }
        }
    }

    for y in 0..16i32 {
        for x in 0..16i32 {
            let (px, py) = (x as usize, y as usize);
            // 264 (176, 496): Netherite Scrap (curved metallic dark bronze plate)
            if (x - 8).pow(2) + (y - 8).pow(2) <= 28 && !(x < 6 && y < 6) {
                let c = if (x + y) % 4 == 0 { [134, 102, 86, 255] } else { [78, 58, 52, 255] };
                put(p, 176, 496, px, py, c);
            }
            // 265 (192, 496): Netherite Ingot (sleek dark charcoal-purple bar with highlight)
            if (2..=13).contains(&x) && (5..=11).contains(&y) && !(x == 2 && y == 5) && !(x == 13 && y == 11) {
                let c = if y == 6 && (4..=11).contains(&x) {
                    [116, 104, 118, 255]
                } else if y == 11 || x == 13 {
                    [44, 38, 46, 255]
                } else {
                    [72, 64, 74, 255]
                };
                put(p, 192, 496, px, py, c);
            }
            // 266 (208, 496): Netherite Sword
            let diag = x + y;
            if (14..=16).contains(&diag) && x >= 5 && y <= 10 {
                let c = if diag == 15 { [108, 96, 112, 255] } else { [64, 56, 68, 255] };
                put(p, 208, 496, px, py, c);
            } else if (x == 4 && y == 10) || (x == 6 && y == 12) || (x == 5 && y == 11) {
                put(p, 208, 496, px, py, [156, 134, 92, 255]); // Gold/bronze guard
            } else if (x == 3 && y == 12) || (x == 2 && y == 13) {
                put(p, 208, 496, px, py, [96, 64, 36, 255]); // Handle
            }
            // 267 (224, 496): Netherite Pickaxe
            if x + y == 15 && (2..=11).contains(&x) {
                put(p, 224, 496, px, py, [112, 74, 38, 255]);
            }
            if ((y == 2 || y == 3) && (5..=12).contains(&x)) || ((x == 12 || x == 13) && (3..=10).contains(&y)) {
                put(p, 224, 496, px, py, if x == 12 || y == 2 { [112, 100, 116, 255] } else { [66, 58, 70, 255] });
            }
            // 268 (240, 496): Crossbow
            if x + y == 15 && (3..=12).contains(&x) {
                put(p, 240, 496, px, py, [132, 86, 44, 255]);
            }
            if (y == 4 && (4..=11).contains(&x)) || (x == 11 && (4..=11).contains(&y)) {
                put(p, 240, 496, px, py, [176, 184, 196, 255]);
            }
            if (x == 6 && y == 6) || (x == 9 && y == 9) {
                put(p, 240, 496, px, py, [236, 236, 240, 255]); // Bowstring
            }
            // 271 (192, 464): Totem of Undying (golden winged idol with emerald eyes!)
            let head = (5..=10).contains(&x) && (2..=6).contains(&y);
            let body = (6..=9).contains(&x) && (7..=13).contains(&y);
            let wings = (2..=13).contains(&x) && (6..=8).contains(&y);
            if (x == 6 || x == 9) && y == 4 {
                put(p, 192, 464, px, py, [42, 226, 98, 255]); // Emerald eyes
            } else if head || body || wings {
                let c = if y == 2 || x == 5 || x == 2 {
                    [255, 228, 96, 255]
                } else {
                    [218, 172, 42, 255]
                };
                put(p, 192, 464, px, py, c);
            }
            // 272 (208, 464): Trident (sea-cyan 3-pronged spear)
            if x + y == 15 && (2..=12).contains(&x) {
                put(p, 208, 464, px, py, [74, 184, 168, 255]);
            }
            if (x == 10 && (2..=5).contains(&y)) || (y == 5 && (10..=13).contains(&x)) || (x == 13 && (2..=4).contains(&y)) {
                put(p, 208, 464, px, py, [126, 238, 222, 255]);
            }
            // 273 (224, 464): Mace (heavy steel cube head on breeze-rod handle)
            if x + y == 15 && (2..=9).contains(&x) {
                put(p, 224, 464, px, py, [184, 174, 212, 255]);
            }
            if (8..=13).contains(&x) && (2..=7).contains(&y) {
                let rim = x == 8 || x == 13 || y == 2 || y == 7;
                put(p, 224, 464, px, py, if rim { [54, 62, 74, 255] } else { [126, 138, 156, 255] });
            }
        }
    }
}

/// Visual demo for v0.44 screenshot: Ancient Debris, charged Respawn Anchor,
/// burning Campfire with cooking food, Smithing Table, and hotbar with Netherite/Combat gear!
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.bag.slots.fill(Stack::default());
    for (i, (id, n)) in [
        (ITEM_NETHERITE_SWORD, 1),
        (ITEM_NETHERITE_PICK, 1),
        (ITEM_CROSSBOW, 1),
        (ITEM_TRIDENT, 1),
        (ITEM_MACE, 1),
        (ITEM_TOTEM, 1),
        (ITEM_NETHERITE_INGOT, 4),
        (ITEM_RESPAWN_ANCHOR, 1),
        (ITEM_CAMPFIRE, 1),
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
    w.enchants.slots[0] = crate::enchant::Enchant {
        kind: crate::enchant::LOOTING,
        level: 3,
    };
    w.nether.crossbow_loaded = true;
    w.sync_bag();
    // Place showcase stations in front of player
    w.set(58, 10, 56, ANCIENT_DEBRIS);
    w.set(59, 10, 56, 47); // Smithing Table
    w.set(60, 10, 56, RESPAWN_ANCHOR);
    w.nether.anchors.insert([60, 10, 56], 4);
    w.set(61, 10, 56, CAMPFIRE);
    w.nether
        .campfires
        .insert([61, 10, 56], [(30, 60), (260, 40), (0, 0), (0, 0)]);
    w.set(62, 10, 56, ANCIENT_DEBRIS);
    // Throw a Trident hovering in midair for dynamic action framing
    w.nether.projectiles.push(Projectile {
        kind: PROJ_TRIDENT,
        pos: [60.5, 11.7, 56.8],
        vel: [0., 0., -10.],
        damage: 10,
        life: 2.0,
        returning: false,
    });
    w.actors.clear();
    w.player = [60.2, 10.4, 60.2, 0., -0.18];
    w.game_time = 120.0;
    w
}

/// Comprehensive ARM64 contract test for v0.44 Deep Nether & Combat Depth.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 63.5, 0., 0.];
    w.set(61, 10, 63, 9); // Workbench
    w.set(62, 10, 63, 47); // Smithing Table
    w.bag.slots.fill(Stack::default());
    for (id, count) in [
        (ITEM_NETHERITE_SCRAP, 12),
        (85, 20), // Gold
        (56, 8),  // Obsidian
        (75, 8),  // Glowstone
        (5, 6),   // Wood
        (15, 12), // Sticks
        (14, 4),  // Coal
        (68, 4),  // String
        (37, 6),  // Iron
        (86, 6),  // Diamond
        (39, 2),  // Emerald
        (36, 8),  // Arrows
        (30, 4),  // Raw Meat
    ] {
        w.bag.add(Stack { id, count, wear: 0 }).unwrap();
    }
    w.sync_bag();

    // 1. Ancient Debris smelting -> Netherite Scrap + Craft all 7 recipes
    assert_eq!(crate::containers::smelt(ITEM_ANCIENT_DEBRIS), Some(ITEM_NETHERITE_SCRAP));
    for name in [
        "NETHERITE INGOT",
        "NETHERITE INGOT",
        "RESPAWN ANCHOR",
        "CAMPFIRE",
        "CROSSBOW",
        "TRIDENT",
        "MACE",
        "TOTEM OF UNDYING",
    ] {
        let idx = crate::content::RECIPES
            .iter()
            .position(|r| r.name == name)
            .expect(name);
        assert!(crate::content::CRAFT_BOOK.contains(&idx));
        w.craft(idx).unwrap();
    }
    assert!(w.bag.total(ITEM_NETHERITE_INGOT) >= 1);
    assert_eq!(w.bag.total(ITEM_RESPAWN_ANCHOR), 1);
    assert_eq!(w.bag.total(ITEM_CAMPFIRE), 1);
    assert_eq!(w.bag.total(ITEM_CROSSBOW), 1);
    assert_eq!(w.bag.total(ITEM_TRIDENT), 1);
    assert_eq!(w.bag.total(ITEM_MACE), 1);
    assert_eq!(w.bag.total(ITEM_TOTEM), 1);

    // 2. Smithing Table upgrade: Enchanted Diamond Sword -> Netherite Sword preserving enchantment!
    w.bag.slots[0] = crate::gear::full(122); // Diamond Sword
    w.enchants.slots[0] = crate::enchant::Enchant {
        kind: crate::enchant::LOOTING,
        level: 3,
    };
    w.bag.hotbar = 0;
    w.sync_bag();
    let (smsg, _) = interact(&mut w, Some(([62, 10, 63], [62, 11, 63]))).unwrap();
    assert_eq!(smsg, "UPGRADED TO NETHERITE SWORD");
    assert_eq!(w.bag.slots[0].id, ITEM_NETHERITE_SWORD);
    assert_eq!(w.enchants.slots[0].kind, crate::enchant::LOOTING);
    assert_eq!(w.enchants.slots[0].level, 3);

    // 3. Respawn Anchor: charge with Glowstone in Nether -> sets spawn
    w.seed = crate::realms::seed(27); // Nether dimension (kind == 1)
    assert_eq!(crate::gates::kind(w.seed), 1);
    w.set(59, 10, 61, RESPAWN_ANCHOR);
    let gs = w.bag.slots.iter().position(|s| s.id == 75).unwrap();
    w.bag.slots.swap(1, gs);
    w.bag.hotbar = 1;
    w.sync_bag();
    let (cmsg, _) = interact(&mut w, Some(([59, 10, 61], [59, 11, 61]))).unwrap();
    assert_eq!(cmsg, "ANCHOR CHARGED 1/4");
    w.bag.hotbar = 0; // Hold sword, activate anchor -> sets spawn
    w.sync_bag();
    let (rmsg, _) = interact(&mut w, Some(([59, 10, 61], [59, 11, 61]))).unwrap();
    assert!(rmsg.starts_with("NETHER RESPAWN SET"));
    assert_eq!(w.spawn, [59.5, 11.0, 61.5]);

    // 4. Campfire cooking: place Raw Meat (30) -> cooks into Cooked Meat (74) after 100 ticks
    w.set(58, 10, 61, CAMPFIRE);
    let ms = w.bag.slots.iter().position(|s| s.id == 30).unwrap();
    w.bag.slots.swap(2, ms);
    w.bag.hotbar = 2;
    w.sync_bag();
    let (fmsg, _) = interact(&mut w, Some(([58, 10, 61], [58, 11, 61]))).unwrap();
    assert_eq!(fmsg, "COOKING ON CAMPFIRE");
    let mut cooked = false;
    for _ in 0..105 {
        let (_, t) = tick_20hz(&mut w);
        if t.as_deref().is_some_and(|s| s.starts_with("COOKED")) {
            cooked = true;
            break;
        }
    }
    assert!(cooked, "Campfire must finish cooking food in 100 ticks");
    assert!(w.life.drops.iter().any(|d| d.stack.id == 74));

    // 5. Crossbow load & fire + Loyalty Trident throw & hit + Mace fall-smash
    let cb = w.bag.slots.iter().position(|s| s.id == ITEM_CROSSBOW).unwrap();
    w.bag.slots.swap(3, cb);
    w.bag.hotbar = 3;
    w.sync_bag();
    assert_eq!(interact(&mut w, None).unwrap().0, "CROSSBOW LOADED");
    assert!(w.nether.crossbow_loaded);
    w.actors.push(crate::actors::Actor {
        young: 0,
        rest: 0,
        kind: 3, // Zombie (20 HP)
        health: 20,
        pos: [60.5, 10.0, 60.5],
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    });
    w.player = [60.5, 10.0, 63.5, 0., 0.];
    assert_eq!(interact(&mut w, None).unwrap().0, "CROSSBOW FIRED");
    for _ in 0..10 {
        let _ = tick_20hz(&mut w);
    }
    assert!(w.actors[0].health < 20, "Crossbow bolt must damage target mob");

    // Loyalty Trident throw -> hits & returns
    let tr = w.bag.slots.iter().position(|s| s.id == ITEM_TRIDENT).unwrap();
    w.bag.slots.swap(4, tr);
    w.bag.hotbar = 4;
    w.sync_bag();
    assert_eq!(interact(&mut w, None).unwrap().0, "TRIDENT THROWN");
    let mut returned = false;
    for _ in 0..30 {
        let (_, t) = tick_20hz(&mut w);
        if t.as_deref() == Some("TRIDENT RETURNED") {
            returned = true;
            break;
        }
    }
    assert!(returned, "Loyalty Trident must return to player");

    // Mace smash bonus
    let mc = w.bag.slots.iter().position(|s| s.id == ITEM_MACE).unwrap();
    w.bag.slots.swap(5, mc);
    w.bag.hotbar = 5;
    w.sync_bag();
    assert!(mace_smash_bonus(&w, -8.0) >= 15, "Mace smash must add heavy fall bonus");

    // 6. Totem of Undying saves player from fatal damage
    let tt = w.bag.slots.iter().position(|s| s.id == ITEM_TOTEM).unwrap();
    w.bag.slots.swap(6, tt);
    w.sync_bag();
    w.health = 2;
    w.defend(10, [60.5, 10.0, 60.5]);
    assert_eq!(w.health, 8, "Totem of Undying must restore 8 HP on fatal hit");
    assert_eq!(w.nether.totem_saves, 1);
    assert!(w.effects.regen > 0. && w.effects.fire_res > 0.);

    // 7. Looting + Fire-cooked animal drops
    w.actors.push(crate::actors::Actor {
        young: 0,
        rest: 0,
        kind: 5, // Pig (10 HP)
        health: 4,
        pos: [60.5, 10.0, 62.0],
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    });
    w.set(60, 10, 62, crate::transport_env::FIRE);
    w.bag.hotbar = 0; // Looting III Netherite Sword
    w.sync_bag();
    let pig_idx = w.actors.len() - 1;
    w.strike_ex(pig_idx, None, false).unwrap();
    assert!(
        w.life.drops.iter().any(|d| d.stack.id == 74 && d.stack.count >= 4),
        "Fire-cooked + Looting III kill must drop >=4 Cooked Meat (74)"
    );

    // 8. Silk Touch & Fortune mining
    w.bag.slots[7] = crate::gear::full(ITEM_NETHERITE_PICK);
    w.enchants.slots[7] = crate::enchant::Enchant {
        kind: crate::enchant::SILK_TOUCH,
        level: 1,
    };
    w.bag.hotbar = 7;
    w.sync_bag();
    w.set(57, 10, 61, 3); // Stone
    w.mine([57, 10, 61]).unwrap();
    assert!(w.life.drops.iter().any(|d| d.stack.id == 3), "Silk Touch must drop intact Stone (3)");
    w.enchants.slots[7] = crate::enchant::Enchant {
        kind: crate::enchant::FORTUNE,
        level: 3,
    };
    w.set(57, 10, 61, 64); // Diamond Ore
    w.mine([57, 10, 61]).unwrap();
    assert!(
        w.life.drops.iter().any(|d| d.stack.id == 86 && d.stack.count >= 4),
        "Fortune III on Diamond Ore must drop >=4 Diamonds"
    );

    // 9. Save v38 roundtrip & BRKNTH01 corruption guard
    let path = dir.join("nether-v38.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.nether.anchors.get(&[59, 10, 61]), Some(&1));
    assert_eq!(reopened.nether.totem_saves, 1);
    let mut raw = Vec::new();
    w.nether.encode(&mut raw)?;
    raw[0] = b'X';
    assert!(NetherCombat::decode(&raw, raw.len()).is_err());

    println!("V044_NETHERITE_SMITHING_ANCHOR_CAMPFIRE_CROSSBOW_TRIDENT_MACE_TOTEM_LOOTING_SILK_FORTUNE_SAVE38_PASS");
    Ok(())
}
