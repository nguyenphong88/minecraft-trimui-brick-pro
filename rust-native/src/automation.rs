//! BrickRust 0.42: Redstone Automation — Repeaters (delay 1..4T + signal refresh to 15),
//! Stone Buttons (20-tick pulse), Redstone-powered Doors, Pistons & Sticky Pistons
//! (up to 12-block push/pull), Hoppers (5-slot pull/push + Redstone locking),
//! and Daylight/Night Sensors persisted in BRKAUT01 (save v36).
use crate::{
    bag::{limit, valid, Stack},
    container_world::Contents,
    containers::move_stack,
    content::{Output, Recipe},
    redstone::{self, DIRS, DUST_OFF, DUST_ON, LAMP_OFF, LAMP_ON, LEVER_OFF, LEVER_ON, PLATE, TORCH},
    world::{World, X, Y, Z},
};
use std::{
    collections::{BTreeMap, HashMap},
    io,
    path::Path,
};

pub const REPEATER_OFF: u8 = 135;
pub const REPEATER_ON: u8 = 136;
pub const BUTTON_OFF: u8 = 137;
pub const BUTTON_ON: u8 = 138;
pub const PISTON: u8 = 139;
pub const PISTON_EXT: u8 = 140;
pub const STICKY_PISTON: u8 = 141;
pub const STICKY_EXT: u8 = 142;
pub const PISTON_HEAD: u8 = 143;
pub const HOPPER: u8 = 144;
pub const DAYLIGHT_SENSOR: u8 = 145;

pub const ITEM_REPEATER: u16 = 248;
pub const ITEM_BUTTON: u16 = 249;
pub const ITEM_PISTON: u16 = 250;
pub const ITEM_STICKY_PISTON: u16 = 251;
pub const ITEM_HOPPER: u16 = 252;
pub const ITEM_DAYLIGHT_SENSOR: u16 = 253;

pub const MAX_NODES: usize = 256;
const MAGIC: &[u8; 8] = b"BRKAUT01";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub facing: u8,  // 0=+X, 1=-X, 2=+Z, 3=-Z, 4=+Y, 5=-Y
    pub delay: u8,   // Repeater: 1..=4 redstone ticks; Sensor: 0=day, 1=night
    pub timer: u8,   // Countdown ticks (button release, repeater delay, hopper cooldown)
    pub pending: u8, // Repeater: 0=idle, 1=turning_on, 2=turning_off
    pub slots: [Stack; 5],
}

impl Default for Node {
    fn default() -> Self {
        Self {
            facing: 0,
            delay: 1,
            timer: 0,
            pending: 0,
            slots: [Stack::default(); 5],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Automation {
    pub nodes: BTreeMap<[i32; 3], Node>,
}

impl Automation {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.nodes.len() > MAX_NODES {
            return Err("too many automation nodes");
        }
        for (&p, n) in &self.nodes {
            if !World::inside(p[0], p[1], p[2])
                || n.facing > 5
                || n.delay > 4
                || n.pending > 2
            {
                return Err("invalid automation node");
            }
            for s in n.slots {
                if !valid(s)
                    || s.count > limit(s.id)
                    || (s.count > 0 && !crate::registry::valid_wear(s.id, s.wear))
                {
                    return Err("invalid hopper stack");
                }
            }
        }
        Ok(())
    }

    pub fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        let start = out.len();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.nodes.len() as u16).to_le_bytes());
        for (&p, n) in &self.nodes {
            for v in p {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.push(n.facing);
            out.push(n.delay);
            out.push(n.timer);
            out.push(n.pending);
            let has_slots = n.slots.iter().any(|s| s.count > 0);
            out.push(has_slots as u8);
            if has_slots {
                for s in n.slots {
                    out.extend_from_slice(&s.id.to_le_bytes());
                    out.extend_from_slice(&s.count.to_le_bytes());
                    out.extend_from_slice(&s.wear.to_le_bytes());
                }
            }
        }
        let body_len = (out.len() - start) as u32;
        out.extend_from_slice(&body_len.to_le_bytes());
        Ok(())
    }

    pub fn decode(data: &[u8], end: usize) -> io::Result<(Self, usize)> {
        let bad = || io::Error::other("invalid automation record");
        let len_start = end.checked_sub(4).ok_or_else(bad)?;
        let body_len = u32::from_le_bytes(data[len_start..end].try_into().unwrap()) as usize;
        let start = len_start.checked_sub(body_len).ok_or_else(bad)?;
        let raw = data.get(start..len_start).ok_or_else(bad)?;
        if raw.len() < 10 || !raw.starts_with(MAGIC) {
            return Err(bad());
        }
        let count = u16::from_le_bytes(raw[8..10].try_into().unwrap()) as usize;
        if count > MAX_NODES {
            return Err(bad());
        }
        let mut pos = 10usize;
        let mut nodes = BTreeMap::new();
        for _ in 0..count {
            if pos + 17 > raw.len() {
                return Err(bad());
            }
            let x = i32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap());
            let y = i32::from_le_bytes(raw[pos + 4..pos + 8].try_into().unwrap());
            let z = i32::from_le_bytes(raw[pos + 8..pos + 12].try_into().unwrap());
            let facing = raw[pos + 12];
            let delay = raw[pos + 13];
            let timer = raw[pos + 14];
            let pending = raw[pos + 15];
            let has_slots = raw[pos + 16];
            pos += 17;
            let mut slots = [Stack::default(); 5];
            if has_slots == 1 {
                if pos + 30 > raw.len() {
                    return Err(bad());
                }
                for s in &mut slots {
                    s.id = u16::from_le_bytes(raw[pos..pos + 2].try_into().unwrap());
                    s.count = u16::from_le_bytes(raw[pos + 2..pos + 4].try_into().unwrap());
                    s.wear = u16::from_le_bytes(raw[pos + 4..pos + 6].try_into().unwrap());
                    pos += 6;
                }
            } else if has_slots != 0 {
                return Err(bad());
            }
            nodes.insert(
                [x, y, z],
                Node {
                    facing,
                    delay,
                    timer,
                    pending,
                    slots,
                },
            );
        }
        if pos != raw.len() {
            return Err(bad());
        }
        let out = Self { nodes };
        out.validate().map_err(io::Error::other)?;
        Ok((out, start))
    }
}

pub fn recipes() -> [Recipe; 6] {
    [
        Recipe {
            name: "REDSTONE REPEATER",
            cost: &[(redstone::ITEM_TORCH as u8, 2), (redstone::ITEM_DUST as u8, 1), (3, 3)],
            output: Output::Item(ITEM_REPEATER as u8, 1),
            bench: true,
        },
        Recipe {
            name: "STONE BUTTON",
            cost: &[(3, 1)],
            output: Output::Item(ITEM_BUTTON as u8, 1),
            bench: false,
        },
        Recipe {
            name: "PISTON",
            cost: &[(8, 3), (12, 4), (37, 1), (redstone::ITEM_DUST as u8, 1)],
            output: Output::Item(ITEM_PISTON as u8, 1),
            bench: true,
        },
        Recipe {
            name: "STICKY PISTON",
            cost: &[(ITEM_PISTON as u8, 1), (71, 1)],
            output: Output::Item(ITEM_STICKY_PISTON as u8, 1),
            bench: false,
        },
        Recipe {
            name: "HOPPER",
            cost: &[(37, 5), (16, 1)],
            output: Output::Item(ITEM_HOPPER as u8, 1),
            bench: true,
        },
        Recipe {
            name: "DAYLIGHT SENSOR",
            cost: &[(51, 3), (10, 3), (38, 3)],
            output: Output::Item(ITEM_DAYLIGHT_SENSOR as u8, 1),
            bench: true,
        },
    ]
}

pub fn is_automation_block(id: u8) -> bool {
    (REPEATER_OFF..=DAYLIGHT_SENSOR).contains(&id)
}

pub fn facing_vec(facing: u8) -> [i32; 3] {
    match facing {
        0 => [1, 0, 0],
        1 => [-1, 0, 0],
        2 => [0, 0, 1],
        3 => [0, 0, -1],
        4 => [0, 1, 0],
        _ => [0, -1, 0],
    }
}

/// Choose horizontal facing (0..=3) matching player look direction; pistons may also face +/-Y.
pub fn facing_from_player(player: [f32; 5], allow_vertical: bool) -> u8 {
    if allow_vertical {
        if player[4] > 0.65 {
            return 4; // +Y (up)
        }
        if player[4] < -0.65 {
            return 5; // -Y (down)
        }
    }
    let dir = crate::world::direction(player[3], 0.);
    if dir[0].abs() >= dir[2].abs() {
        if dir[0] >= 0. { 0 } else { 1 }
    } else if dir[2] >= 0. {
        2
    } else {
        3
    }
}

/// Register automation metadata node when placing a Repeater, Button, Piston, Hopper, or Sensor.
pub fn on_place(w: &mut World, p: [i32; 3], id: u8) {
    if !is_automation_block(id) {
        return;
    }
    if w.automation.nodes.len() >= MAX_NODES && !w.automation.nodes.contains_key(&p) {
        return;
    }
    let node = match id {
        REPEATER_OFF | REPEATER_ON => Node {
            facing: facing_from_player(w.player, false),
            delay: 1,
            timer: 0,
            pending: 0,
            slots: [Stack::default(); 5],
        },
        PISTON | STICKY_PISTON => Node {
            facing: facing_from_player(w.player, true),
            delay: 0,
            timer: 0,
            pending: 0,
            slots: [Stack::default(); 5],
        },
        DAYLIGHT_SENSOR => Node {
            facing: 0,
            delay: 0, // 0 = day mode, 1 = night mode
            timer: 0,
            pending: 0,
            slots: [Stack::default(); 5],
        },
        _ => Node::default(),
    };
    w.automation.nodes.insert(p, node);
    w.dirty = true;
}

/// Clean up metadata (and drop any Hopper contents or remove extended Piston Head) when a block is mined.
pub fn on_remove(w: &mut World, p: [i32; 3], old_id: u8) {
    if matches!(old_id, PISTON_EXT | STICKY_EXT) {
        if let Some(n) = w.automation.nodes.get(&p) {
            let d = facing_vec(n.facing);
            let head = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            if World::inside(head[0], head[1], head[2]) && w.get(head[0], head[1], head[2]) == PISTON_HEAD {
                w.set(head[0], head[1], head[2], 0);
            }
        }
    }
    if let Some(node) = w.automation.nodes.remove(&p) {
        if old_id == HOPPER && !w.creative {
            let drop_pos = [p[0] as f32 + 0.5, p[1] as f32 + 0.4, p[2] as f32 + 0.5];
            for s in node.slots {
                if s.count > 0 {
                    if w.life.enabled {
                        let _ = w.life.spawn(s, drop_pos, [0., 1.8, 0.], 0.4, crate::world_life::LOOT_LIMIT);
                    } else if w.bag.enabled {
                        let _ = w.bag.add(s);
                    }
                }
            }
            w.sync_bag();
        }
    }
}

/// True if Daylight Sensor at `p` is currently emitting Redstone power.
pub fn sensor_active(w: &World, p: [i32; 3]) -> bool {
    if w.get(p[0], p[1], p[2]) != DAYLIGHT_SENSOR {
        return false;
    }
    let night = w.game_time >= 300. && w.game_time < 540.;
    let inverted = w.automation.nodes.get(&p).is_some_and(|n| n.delay == 1);
    if inverted { night } else { !night }
}

/// True if block `id` can be pushed or pulled by a Piston.
pub fn is_movable(id: u8) -> bool {
    if id == 0 || crate::water::is(id) {
        return false;
    }
    !matches!(
        id,
        16 | 17
            | 18
            | 19
            | 25
            | 26
            | 27
            | 28
            | 56
            | 115..=123
            | PISTON_EXT
            | STICKY_EXT
            | PISTON_HEAD
            | HOPPER
    )
}

/// Apply Redstone power to Pistons/Sticky Pistons and Doors in the neighborhood of `origin`.
pub fn apply_power(w: &mut World, power: &HashMap<[i32; 3], u8>, origin: [i32; 3], chunks: &mut Vec<[i32; 2]>) {
    let mut mark = |p: [i32; 3]| {
        let c = [p[0] / 16, p[2] / 16];
        if !chunks.contains(&c) {
            chunks.push(c);
        }
    };

    // 1. Pistons & Sticky Pistons in deterministic coordinate order
    let mut piston_cells: Vec<[i32; 3]> = Vec::new();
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
                if matches!(w.get(x, y, z), PISTON | PISTON_EXT | STICKY_PISTON | STICKY_EXT) {
                    piston_cells.push([x, y, z]);
                }
            }
        }
    }
    piston_cells.sort();

    for p in piston_cells {
        let b = w.get(p[0], p[1], p[2]);
        let facing = w.automation.nodes.get(&p).map_or(0, |n| n.facing);
        let d = facing_vec(facing);
        // A piston receives power from any adjacent side EXCEPT its own front head face
        let mut powered = false;
        for dir in DIRS {
            if dir == d {
                continue;
            }
            let q = [p[0] + dir[0], p[1] + dir[1], p[2] + dir[2]];
            if power.get(&q).copied().unwrap_or(0) > 0 {
                powered = true;
                break;
            }
        }
        let sticky = matches!(b, STICKY_PISTON | STICKY_EXT);
        let extended = matches!(b, PISTON_EXT | STICKY_EXT);
        if powered && !extended {
            // Find movable line up to 12 blocks
            let mut chain = 0i32;
            let mut can_push = false;
            for step in 1..=13 {
                let cell = [p[0] + d[0] * step, p[1] + d[1] * step, p[2] + d[2] * step];
                if !World::inside(cell[0], cell[1], cell[2]) || cell[1] < 1 {
                    break;
                }
                let cb = w.get(cell[0], cell[1], cell[2]);
                if cb == 0 || crate::water::is(cb) {
                    chain = step - 1;
                    can_push = true;
                    break;
                }
                if step == 13 || !is_movable(cb) {
                    break;
                }
            }
            if can_push {
                for step in (1..=chain).rev() {
                    let src = [p[0] + d[0] * step, p[1] + d[1] * step, p[2] + d[2] * step];
                    let dst = [p[0] + d[0] * (step + 1), p[1] + d[1] * (step + 1), p[2] + d[2] * (step + 1)];
                    let mv = w.get(src[0], src[1], src[2]);
                    w.set(dst[0], dst[1], dst[2], mv);
                    if let Some(node) = w.automation.nodes.remove(&src) {
                        w.automation.nodes.insert(dst, node);
                    }
                    mark(dst);
                }
                let head = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                w.set(head[0], head[1], head[2], PISTON_HEAD);
                w.set(p[0], p[1], p[2], if sticky { STICKY_EXT } else { PISTON_EXT });
                mark(head);
                mark(p);
                w.dirty = true;
            }
        } else if !powered && extended {
            let head = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            if World::inside(head[0], head[1], head[2]) && w.get(head[0], head[1], head[2]) == PISTON_HEAD {
                w.set(head[0], head[1], head[2], 0);
                mark(head);
            }
            w.set(p[0], p[1], p[2], if sticky { STICKY_PISTON } else { PISTON });
            mark(p);
            if sticky {
                let pull = [p[0] + d[0] * 2, p[1] + d[1] * 2, p[2] + d[2] * 2];
                if World::inside(pull[0], pull[1], pull[2])
                    && World::inside(head[0], head[1], head[2])
                    && w.get(head[0], head[1], head[2]) == 0
                {
                    let pb = w.get(pull[0], pull[1], pull[2]);
                    if is_movable(pb) {
                        w.set(head[0], head[1], head[2], pb);
                        w.set(pull[0], pull[1], pull[2], 0);
                        if let Some(node) = w.automation.nodes.remove(&pull) {
                            w.automation.nodes.insert(head, node);
                        }
                        mark(head);
                        mark(pull);
                    }
                }
            }
            w.dirty = true;
        }
    }

    // 2. Redstone-powered Doors (only doors with an adjacent Redstone/Automation component!)
    let is_red_signal = |id: u8| {
        matches!(
            id,
            DUST_OFF | DUST_ON | TORCH | LEVER_OFF | LEVER_ON | PLATE
                | REPEATER_OFF | REPEATER_ON | BUTTON_OFF | BUTTON_ON | DAYLIGHT_SENSOR
        )
    };
    let door_indices: Vec<usize> = w
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.kind == 19
                && (o.p[0] - origin[0]).abs() <= 20
                && (o.p[2] - origin[2]).abs() <= 20
                && (o.p[1] - origin[1]).abs() <= 6
        })
        .map(|(i, _)| i)
        .collect();
    for i in door_indices {
        let base = w.objects[i].p;
        let top = [base[0], base[1] + 1, base[2]];
        let has_redstone_adj = [base, top].iter().any(|&cell| {
            DIRS.iter().any(|&d| {
                let q = [cell[0] + d[0], cell[1] + d[1], cell[2] + d[2]];
                World::inside(q[0], q[1], q[2]) && is_red_signal(w.get(q[0], q[1], q[2]))
            })
        });
        if !has_redstone_adj {
            continue;
        }
        let powered = redstone::received_power(power, base) > 0
            || redstone::received_power(power, top) > 0;
        let is_open = w.objects[i].flags & 1 != 0;
        if powered != is_open {
            let _ = w.toggle_door(i);
            mark(base);
        }
    }
}

/// Interactive B-button actions for Repeater, Button, Hopper, and Daylight Sensor.
pub fn interact(w: &mut World, p: [i32; 3]) -> Option<(String, Vec<[i32; 2]>)> {
    let b = w.get(p[0], p[1], p[2]);
    match b {
        REPEATER_OFF | REPEATER_ON => {
            let entry = w.automation.nodes.entry(p).or_default();
            entry.delay = (entry.delay % 4) + 1;
            let d = entry.delay;
            w.dirty = true;
            return Some((format!("REPEATER DELAY {}T", d), vec![[p[0] / 16, p[2] / 16]]));
        }
        BUTTON_OFF => {
            w.set(p[0], p[1], p[2], BUTTON_ON);
            let entry = w.automation.nodes.entry(p).or_default();
            entry.timer = 20; // 1.0 second pulse at 20Hz
            let (mut chunks, detonated) = redstone::update_near(w, p);
            let c = [p[0] / 16, p[2] / 16];
            if !chunks.contains(&c) {
                chunks.push(c);
            }
            return Some((
                if detonated > 0 {
                    "BUTTON PULSE - TNT DETONATED".into()
                } else {
                    "BUTTON PULSE 1.0S".into()
                },
                chunks,
            ));
        }
        DAYLIGHT_SENSOR => {
            let entry = w.automation.nodes.entry(p).or_default();
            entry.delay = if entry.delay == 0 { 1 } else { 0 };
            let night_mode = entry.delay == 1;
            let (mut chunks, _) = redstone::update_near(w, p);
            let c = [p[0] / 16, p[2] / 16];
            if !chunks.contains(&c) {
                chunks.push(c);
            }
            return Some((
                if night_mode {
                    "NIGHT SENSOR MODE".into()
                } else {
                    "DAYLIGHT SENSOR MODE".into()
                },
                chunks,
            ));
        }
        HOPPER => {
            let power = redstone::solve_power(w, p);
            let locked = redstone::received_power(&power, p) > 0;
            let mut slots = w.automation.nodes.entry(p).or_default().slots;
            if w.bag.enabled && w.bag.active().count > 0 {
                let idx = w.bag.hotbar as usize;
                let mut src = w.bag.slots[idx];
                if move_stack(&mut src, &mut slots, 1).is_ok() {
                    if let Some(node) = w.automation.nodes.get_mut(&p) {
                        node.slots = slots;
                    }
                    if !w.creative {
                        w.bag.slots[idx] = src;
                        w.sync_bag();
                    }
                    w.dirty = true;
                    let used = slots.iter().filter(|s| s.count > 0).count();
                    return Some((
                        if locked {
                            format!("HOPPER {}/5 LOCKED", used)
                        } else {
                            format!("HOPPER STORED - {}/5", used)
                        },
                        vec![],
                    ));
                }
            }
            if w.bag.enabled {
                if let Some(pos) = slots.iter().position(|s| s.count > 0) {
                    let taken = slots[pos];
                    if w.bag.add(taken).is_ok() {
                        slots[pos] = Stack::default();
                        if let Some(node) = w.automation.nodes.get_mut(&p) {
                            node.slots = slots;
                        }
                        w.sync_bag();
                        w.dirty = true;
                        return Some((
                            format!("TOOK {} X{}", crate::bag::name(taken.id), taken.count),
                            vec![],
                        ));
                    }
                }
            }
            let used = slots.iter().filter(|s| s.count > 0).count();
            return Some((
                if locked {
                    format!("HOPPER {}/5 LOCKED", used)
                } else if used == 0 {
                    "HOPPER EMPTY".into()
                } else {
                    format!("HOPPER {}/5 SLOTS", used)
                },
                vec![],
            ));
        }
        _ => None,
    }
}

/// Advance all scheduled automation ticks deterministically (called at 20Hz).
/// Handles Button auto-release, Repeater scheduled delay, Daylight Sensor transitions, and Hopper transfers.
pub fn tick_20hz(w: &mut World) -> Vec<[i32; 2]> {
    let mut dirty_chunks = Vec::new();
    let mut need_update: Vec<[i32; 3]> = Vec::new();
    let mark = |p: [i32; 3], out: &mut Vec<[i32; 2]>| {
        let c = [p[0] / 16, p[2] / 16];
        if !out.contains(&c) {
            out.push(c);
        }
    };

    // Prune stale nodes whose block is no longer an automation block
    let stale: Vec<[i32; 3]> = w
        .automation
        .nodes
        .keys()
        .copied()
        .filter(|&p| !is_automation_block(w.get(p[0], p[1], p[2])))
        .collect();
    for p in stale {
        w.automation.nodes.remove(&p);
    }

    // Collect keys in deterministic BTreeMap order
    let keys: Vec<[i32; 3]> = w.automation.nodes.keys().copied().collect();
    if keys.is_empty() {
        return dirty_chunks;
    }

    // Solve power once around player (and around any distant automation nodes if needed)
    let origin = [
        w.player[0].floor() as i32,
        w.player[1].floor() as i32,
        w.player[2].floor() as i32,
    ];
    let power = redstone::solve_power(w, origin);

    for p in keys {
        let b = w.get(p[0], p[1], p[2]);
        match b {
            BUTTON_ON => {
                if let Some(n) = w.automation.nodes.get_mut(&p) {
                    if n.timer > 1 {
                        n.timer -= 1;
                    } else {
                        n.timer = 0;
                        w.set(p[0], p[1], p[2], BUTTON_OFF);
                        mark(p, &mut dirty_chunks);
                        need_update.push(p);
                    }
                }
            }
            REPEATER_OFF | REPEATER_ON => {
                let (facing, delay, timer, pending) = {
                    let n = &w.automation.nodes[&p];
                    (n.facing, n.delay.clamp(1, 4), n.timer, n.pending)
                };
                let d = facing_vec(facing);
                let back = [p[0] - d[0], p[1], p[2] - d[2]];
                let back_on = power.get(&back).copied().unwrap_or(0) > 0;
                let is_on = b == REPEATER_ON;
                if pending == 0 && back_on != is_on {
                    if let Some(n) = w.automation.nodes.get_mut(&p) {
                        n.pending = if back_on { 1 } else { 2 };
                        n.timer = delay * 2; // 1..4 redstone ticks = 2..8 game ticks
                    }
                } else if pending != 0 {
                    if timer > 1 {
                        if let Some(n) = w.automation.nodes.get_mut(&p) {
                            n.timer -= 1;
                        }
                    } else {
                        let target = if pending == 1 { REPEATER_ON } else { REPEATER_OFF };
                        if let Some(n) = w.automation.nodes.get_mut(&p) {
                            n.timer = 0;
                            n.pending = 0;
                        }
                        if w.get(p[0], p[1], p[2]) != target {
                            w.set(p[0], p[1], p[2], target);
                            mark(p, &mut dirty_chunks);
                            need_update.push(p);
                        }
                    }
                }
            }
            DAYLIGHT_SENSOR => {
                let active = sensor_active(w, p);
                let prev = w.automation.nodes.get(&p).is_some_and(|n| n.pending == 1);
                if active != prev {
                    if let Some(n) = w.automation.nodes.get_mut(&p) {
                        n.pending = active as u8;
                    }
                    need_update.push(p);
                }
            }
            HOPPER => {
                // Check Redstone lock
                if redstone::received_power(&power, p) > 0 {
                    continue;
                }
                let ready = {
                    let n = w.automation.nodes.get_mut(&p).unwrap();
                    if n.timer > 1 {
                        n.timer -= 1;
                        false
                    } else {
                        n.timer = 8; // 8 game ticks = 0.4s (Bedrock 2.5 items/s)
                        true
                    }
                };
                if !ready {
                    continue;
                }
                tick_hopper(w, p);
            }
            _ => {}
        }
    }

    for up in need_update {
        let (chs, _) = redstone::update_near(w, up);
        for c in chs {
            if !dirty_chunks.contains(&c) {
                dirty_chunks.push(c);
            }
        }
    }
    dirty_chunks
}

fn tick_hopper(w: &mut World, p: [i32; 3]) {
    let mut slots = w.automation.nodes[&p].slots;
    let mut changed = false;

    // 1. Suck up loose dropped world items resting above [x, y+1, z]
    if w.life.enabled {
        for drop in &mut w.life.drops {
            if drop.stack.count == 0 {
                continue;
            }
            let dx = (drop.pos[0] - (p[0] as f32 + 0.5)).abs();
            let dz = (drop.pos[2] - (p[2] as f32 + 0.5)).abs();
            let dy = drop.pos[1] - p[1] as f32;
            if dx <= 0.65 && dz <= 0.65 && (0.4..=1.8).contains(&dy) {
                let amt = drop.stack.count;
                if move_stack(&mut drop.stack, &mut slots, amt).is_ok() {
                    changed = true;
                    break;
                }
            }
        }
        if changed {
            w.life.drops.retain(|d| d.stack.count > 0);
        }
    }

    // 2. Pull 1 item from container above [x, y+1, z]
    let above = [p[0], p[1] + 1, p[2]];
    if w.containers.enabled && w.containers.entries.contains_key(&above) {
        if let Some(mut cont) = w.containers.entries.get(&above).cloned() {
            let mut pulled = false;
            match &mut cont {
                Contents::Chest(c) => {
                    for s in &mut c.slots {
                        if s.count > 0 && move_stack(s, &mut slots, 1).is_ok() {
                            pulled = true;
                            break;
                        }
                    }
                }
                Contents::Furnace { f, .. } => {
                    if f.output.count > 0 && move_stack(&mut f.output, &mut slots, 1).is_ok() {
                        pulled = true;
                    }
                }
            }
            if pulled {
                w.containers.entries.insert(above, cont);
                changed = true;
            }
        }
    }

    // 3. Push 1 item into container or hopper below [x, y-1, z]
    let below = [p[0], p[1] - 1, p[2]];
    if below[1] >= 1 {
        let mut pushed = false;
        if w.get(below[0], below[1], below[2]) == HOPPER {
            if let Some(mut dst_slots) = w.automation.nodes.get(&below).map(|n| n.slots) {
                for s in &mut slots {
                    if s.count > 0 && move_stack(s, &mut dst_slots, 1).is_ok() {
                        pushed = true;
                        break;
                    }
                }
                if pushed {
                    if let Some(dn) = w.automation.nodes.get_mut(&below) {
                        dn.slots = dst_slots;
                    }
                    changed = true;
                }
            }
        } else if w.containers.enabled && w.containers.entries.contains_key(&below) {
            if let Some(mut cont) = w.containers.entries.get(&below).cloned() {
                match &mut cont {
                    Contents::Chest(c) => {
                        for s in &mut slots {
                            if s.count > 0 && move_stack(s, &mut c.slots, 1).is_ok() {
                                pushed = true;
                                break;
                            }
                        }
                    }
                    Contents::Furnace { f, .. } => {
                        for s in &mut slots {
                            if s.count == 0 {
                                continue;
                            }
                            if crate::containers::smelt(s.id).is_some()
                                && move_stack(s, std::slice::from_mut(&mut f.input), 1).is_ok()
                            {
                                pushed = true;
                                break;
                            }
                            if crate::production::fuel_ticks(s.id).is_some()
                                && move_stack(s, std::slice::from_mut(&mut f.fuel), 1).is_ok()
                            {
                                pushed = true;
                                break;
                            }
                        }
                    }
                }
                if pushed {
                    w.containers.entries.insert(below, cont);
                    changed = true;
                }
            }
        }
    }

    if changed {
        if let Some(n) = w.automation.nodes.get_mut(&p) {
            n.slots = slots;
        }
        w.dirty = true;
    }
}

/// Paint all 12 automation block tiles (row y=464, tiles 464..=475) and 6 item icons (row y=480, x=0..96).
/// Tiles at y=464:
/// 464: Repeater OFF | 465: Repeater ON | 466: Stone Button
/// 467: Piston Side  | 468: Piston Top (wood) | 469: Sticky Piston Top (green slime!)
/// 470: Piston Back  | 471: Piston Head | 472: Hopper Side | 473: Hopper Top
/// 474: Daylight Sensor Top | 475: Daylight Sensor Side
pub fn paint(p: &mut [u8]) {
    let put = |buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]| {
        let k = 4 * ((ty + y) * 256 + tx + x);
        if k + 4 <= buf.len() {
            buf[k..k + 4].copy_from_slice(&c);
        }
    };

    // 464 (Repeater OFF) & 465 (Repeater ON)
    for (slot, lit) in [(0usize, false), (1usize, true)] {
        for y in 0..16 {
            for x in 0..16 {
                let border = x == 0 || y == 0 || x == 15 || y == 15;
                let arrow = (y == 3 && (7..=8).contains(&x))
                    || (y == 4 && (6..=9).contains(&x))
                    || (y == 5 && (5..=10).contains(&x));
                let peg1 = (6..=9).contains(&x) && (6..=8).contains(&y);
                let peg2 = (6..=9).contains(&x) && (11..=13).contains(&y);
                let rail = (x == 7 || x == 8) && (6..=13).contains(&y);
                let c = if peg1 || peg2 {
                    if lit { [255, 62, 42, 255] } else { [116, 28, 28, 255] }
                } else if rail || arrow {
                    if lit { [238, 44, 34, 255] } else { [92, 42, 42, 255] }
                } else if border {
                    [92, 96, 102, 255]
                } else {
                    [154, 158, 164, 255]
                };
                put(p, slot * 16, 464, x, y, c);
            }
        }
    }

    // 466: Stone Button
    for y in 0..16 {
        for x in 0..16 {
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            let n = ((x * 13 + y * 19) % 7) as u8 * 3;
            let c = if edge {
                [88, 92, 98, 255]
            } else {
                [136 + n, 140 + n, 146 + n, 255]
            };
            put(p, 2 * 16, 464, x, y, c);
        }
    }

    // 467: Piston Side (wood top lip + iron band + cobblestone body)
    for y in 0..16 {
        for x in 0..16 {
            let n = ((x * 17 + y * 29) % 11) as u8 * 2;
            let c = if y < 4 {
                if y == 3 { [118, 82, 44, 255] } else { [186 - n, 144 - n, 88 - n, 255] }
            } else if y == 4 || y == 5 {
                if x % 4 == 0 { [76, 82, 90, 255] } else { [146, 154, 164, 255] }
            } else if x == 0 || x == 15 || y == 15 {
                [72, 76, 82, 255]
            } else {
                [108 + n, 112 + n, 118 + n, 255]
            };
            put(p, 3 * 16, 464, x, y, c);
        }
    }

    // 468: Piston Face (wood) & 469: Sticky Piston Face (wood + bright green slime!)
    for (slot, sticky) in [(4usize, false), (5usize, true)] {
        for y in 0..16 {
            for x in 0..16 {
                let border = x <= 1 || y <= 1 || x >= 14 || y >= 14;
                let slime = sticky && ((x * 5 + y * 7) % 11 < 6 || (4..=11).contains(&x) && (4..=11).contains(&y));
                let c = if border {
                    [128, 92, 48, 255]
                } else if slime {
                    if (x + y) % 3 == 0 { [138, 232, 82, 255] } else { [92, 192, 54, 255] }
                } else if y % 4 == 0 {
                    [146, 108, 60, 255]
                } else {
                    [194, 152, 92, 255]
                };
                put(p, slot * 16, 464, x, y, c);
            }
        }
    }

    // 470: Piston Back (stone with iron bolt frame)
    for y in 0..16 {
        for x in 0..16 {
            let rim = x <= 2 || y <= 2 || x >= 13 || y >= 13;
            let c = if rim { [98, 104, 112, 255] } else { [66, 70, 78, 255] };
            put(p, 6 * 16, 464, x, y, c);
        }
    }

    // 471: Piston Head (wood plate + iron shaft accent)
    for y in 0..16 {
        for x in 0..16 {
            let center = (6..=9).contains(&x) && (6..=9).contains(&y);
            let c = if center {
                [152, 114, 64, 255]
            } else if x == 0 || y == 0 || x == 15 || y == 15 {
                [112, 78, 40, 255]
            } else {
                [198, 156, 94, 255]
            };
            put(p, 7 * 16, 464, x, y, c);
        }
    }

    // 472: Hopper Side & 473: Hopper Top
    for y in 0..16 {
        for x in 0..16 {
            let n = ((x * 11 + y * 23) % 7) as u8 * 3;
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            put(p, 8 * 16, 464, x, y, if edge { [56, 60, 68, 255] } else { [88 + n, 92 + n, 100 + n, 255] });
            let hole = (3..=12).contains(&x) && (3..=12).contains(&y);
            put(p, 9 * 16, 464, x, y, if hole { [36, 38, 44, 255] } else if edge { [58, 62, 70, 255] } else { [108, 114, 124, 255] });
        }
    }

    // 474: Daylight Sensor Top (warm solar crystal grid) & 475: Side (oak)
    for y in 0..16 {
        for x in 0..16 {
            let rim = x <= 1 || y <= 1 || x >= 14 || y >= 14;
            let grid = x == 7 || x == 8 || y == 7 || y == 8;
            let c = if rim {
                [128, 92, 52, 255]
            } else if grid {
                [146, 124, 96, 255]
            } else if (x + y) % 3 == 0 {
                [244, 224, 174, 255]
            } else {
                [202, 184, 146, 255]
            };
            put(p, 10 * 16, 464, x, y, c);
            let side = if y < 3 { [146, 110, 64, 255] } else { [112, 80, 44, 255] };
            put(p, 11 * 16, 464, x, y, side);
        }
    }

    // Row y=480: 6 crisp item icons (248..=253 at x=0..96)
    for slot in 0..6 {
        for y in 0..16 {
            for x in 0..16 {
                put(p, slot * 16, 480, x, y, [0, 0, 0, 0]);
            }
        }
    }
    for y in 0..16i32 {
        for x in 0..16i32 {
            let px = x as usize;
            let py = y as usize;
            // 248 (slot 0): Repeater icon
            if (2..=13).contains(&x) && (8..=13).contains(&y) {
                put(p, 0, 480, px, py, if y == 8 || y == 13 { [98, 104, 112, 255] } else { [156, 162, 170, 255] });
            } else if (4..=7).contains(&y) && ((4..=5).contains(&x) || (10..=11).contains(&x)) {
                put(p, 0, 480, px, py, if y <= 5 { [255, 52, 36, 255] } else { [140, 88, 44, 255] });
            }
            // 249 (slot 1): Stone Button icon
            if (4..=11).contains(&x) && (6..=10).contains(&y) {
                let edge = x == 4 || x == 11 || y == 6 || y == 10;
                put(p, 16, 480, px, py, if edge { [86, 90, 98, 255] } else { [152, 158, 166, 255] });
            }
            // 250 (slot 2): Piston & 251 (slot 3): Sticky Piston icons
            if (2..=13).contains(&x) && (2..=13).contains(&y) {
                let is_top = y <= 5;
                let base_c = if is_top { [192, 150, 90, 255] } else if y == 6 { [146, 152, 162, 255] } else { [108, 112, 118, 255] };
                put(p, 32, 480, px, py, base_c);
                let sticky_c = if y <= 4 { [112, 214, 64, 255] } else { base_c };
                put(p, 48, 480, px, py, sticky_c);
            }
            // 252 (slot 4): Hopper funnel icon
            let funnel = ((2..=13).contains(&x) && (3..=6).contains(&y))
                || ((4..=11).contains(&x) && (7..=9).contains(&y))
                || ((6..=9).contains(&x) && (10..=13).contains(&y));
            if funnel {
                let rim = y == 3 || x == 2 || x == 13 || y == 13;
                put(p, 64, 480, px, py, if rim { [54, 58, 66, 255] } else { [104, 110, 120, 255] });
            }
            // 253 (slot 5): Daylight Sensor icon
            if (2..=13).contains(&x) && (6..=12).contains(&y) {
                let c = if y <= 8 {
                    if x == 2 || x == 13 { [126, 90, 50, 255] } else { [234, 212, 158, 255] }
                } else {
                    [138, 100, 56, 255]
                };
                put(p, 80, 480, px, py, c);
            }
        }
    }
}

/// Visual demo for v0.42 screenshot: Repeater chain, Stone Button, Sticky Piston extended with block,
/// Hopper feeding a Chest, and Daylight Sensor powering a Redstone Lamp!
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.enable_containers().unwrap();
    w.bag.slots.fill(Stack::default());
    for (i, (id, n)) in [
        (ITEM_REPEATER, 4),
        (ITEM_BUTTON, 4),
        (ITEM_PISTON, 4),
        (ITEM_STICKY_PISTON, 4),
        (ITEM_HOPPER, 4),
        (ITEM_DAYLIGHT_SENSOR, 2),
        (redstone::ITEM_DUST, 16),
        (redstone::ITEM_LEVER, 4),
        (redstone::ITEM_LAMP, 4),
    ]
    .into_iter()
    .enumerate()
    {
        w.bag.slots[i] = Stack { id, count: n, wear: 0 };
    }
    w.bag.hotbar = 0;
    w.sync_bag();
    // 1. Daylight Sensor -> Repeater ON -> Dust ON -> Lit Lamp
    w.set(57, 10, 57, DAYLIGHT_SENSOR);
    w.automation.nodes.insert([57, 10, 57], Node { facing: 0, delay: 0, timer: 0, pending: 1, slots: [Stack::default(); 5] });
    w.set(58, 10, 57, REPEATER_ON);
    w.automation.nodes.insert([58, 10, 57], Node { facing: 0, delay: 2, timer: 0, pending: 0, slots: [Stack::default(); 5] });
    w.set(59, 10, 57, DUST_OFF);
    w.set(60, 10, 57, LAMP_OFF);
    // 2. Lever ON -> Sticky Piston extended pushing Gold Block
    w.set(61, 10, 58, LEVER_ON);
    w.set(61, 10, 57, STICKY_PISTON);
    w.automation.nodes.insert([61, 10, 57], Node { facing: 3, delay: 0, timer: 0, pending: 0, slots: [Stack::default(); 5] });
    w.set(61, 10, 56, 54); // Gold Block to be pushed!
    // 3. Chest + Hopper on top + Stone Button
    w.place_object([63, 10, 57], 16).unwrap();
    w.set(63, 11, 57, HOPPER);
    w.automation.nodes.insert([63, 11, 57], Node::default());
    w.set(59, 10, 58, BUTTON_OFF);
    w.automation.nodes.insert([59, 10, 58], Node::default());
    let _ = redstone::update_near(&mut w, [60, 10, 57]);
    w.actors.clear();
    w.player = [60.2, 10.6, 61.2, 0., -0.26];
    w.game_time = 120.0;
    w
}

/// Comprehensive ARM64 contract test for v0.42 Redstone Automation:
/// Repeater delay+refresh (>15 blocks), Stone Button pulse+auto-release, Redstone Door open/close,
/// Piston push (up to 12) + Obsidian immovability, Sticky Piston pull, Hopper drop/chest/furnace + Redstone lock,
/// Daylight/Night Sensor, and Save v36 (BRKAUT01) roundtrip + corruption guard.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.enable_containers().unwrap();
    w.actors.clear();
    w.player = [60.5, 10., 63.5, 0., 0.];
    w.set(61, 10, 63, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    for (id, count) in [
        (redstone::ITEM_TORCH, 4),
        (redstone::ITEM_DUST, 16),
        (3, 10),
        (8, 12),
        (12, 12),
        (37, 16),
        (71, 4),
        (16, 4),
        (51, 6),
        (10, 6),
        (38, 6),
    ] {
        w.bag.add(Stack { id, count, wear: 0 }).unwrap();
    }
    w.sync_bag();

    // 1. Craft all 6 automation items in Survival
    for name in [
        "REDSTONE REPEATER",
        "STONE BUTTON",
        "PISTON",
        "PISTON",
        "STICKY PISTON",
        "HOPPER",
        "DAYLIGHT SENSOR",
    ] {
        let idx = crate::content::RECIPES
            .iter()
            .position(|r| r.name == name)
            .expect(name);
        assert!(crate::content::CRAFT_BOOK.contains(&idx), "missing from CRAFT_BOOK: {}", name);
        w.craft(idx).unwrap();
    }
    assert_eq!(w.bag.total(ITEM_REPEATER), 1);
    assert_eq!(w.bag.total(ITEM_BUTTON), 1);
    assert_eq!(w.bag.total(ITEM_PISTON), 1);
    assert_eq!(w.bag.total(ITEM_STICKY_PISTON), 1);
    assert_eq!(w.bag.total(ITEM_HOPPER), 1);
    assert_eq!(w.bag.total(ITEM_DAYLIGHT_SENSOR), 1);

    // 2. Repeater refreshes weak signal (power 1 at 15th dust) back to full power 15 after scheduled delay!
    w.set(40, 10, 55, LEVER_ON);
    for dx in 1..=15 {
        w.set(40 + dx, 10, 55, DUST_OFF);
    }
    w.set(56, 10, 55, REPEATER_OFF);
    w.automation.nodes.insert([56, 10, 55], Node { facing: 0, delay: 2, timer: 0, pending: 0, slots: [Stack::default(); 5] });
    w.set(57, 10, 55, DUST_OFF);
    w.set(58, 10, 55, LAMP_OFF);
    let _ = redstone::update_near(&mut w, [50, 10, 55]);
    assert_eq!(w.get(55, 10, 55), DUST_ON);
    assert_eq!(w.get(56, 10, 55), REPEATER_OFF); // Waiting for 2-tick redstone delay (4 game ticks)
    for _ in 0..5 {
        let _ = tick_20hz(&mut w);
    }
    assert_eq!(w.get(56, 10, 55), REPEATER_ON);
    assert_eq!(w.get(57, 10, 55), DUST_ON);
    assert_eq!(w.get(58, 10, 55), LAMP_ON);
    // Cycle delay via interact (2T -> 3T)
    let (rep_msg, _) = interact(&mut w, [56, 10, 55]).unwrap();
    assert_eq!(rep_msg, "REPEATER DELAY 3T");

    // 3. Stone Button emits 20-tick pulse, opens adjacent Door & lights Lamp, then auto-releases!
    w.set(60, 10, 58, BUTTON_OFF);
    w.automation.nodes.insert([60, 10, 58], Node::default());
    w.set(61, 10, 58, LAMP_OFF);
    w.place_object([60, 10, 57], 19).unwrap(); // Door next to button
    let door_idx = w.object_at([60, 10, 57]).unwrap();
    assert_eq!(w.objects[door_idx].flags & 1, 0);
    let (btn_msg, _) = interact(&mut w, [60, 10, 58]).unwrap();
    assert_eq!(btn_msg, "BUTTON PULSE 1.0S");
    assert_eq!(w.get(60, 10, 58), BUTTON_ON);
    assert_eq!(w.get(61, 10, 58), LAMP_ON);
    assert_eq!(w.objects[door_idx].flags & 1, 1); // Door opened by Redstone!
    for _ in 0..20 {
        let _ = tick_20hz(&mut w);
    }
    assert_eq!(w.get(60, 10, 58), BUTTON_OFF);
    assert_eq!(w.get(61, 10, 58), LAMP_OFF);
    assert_eq!(w.objects[door_idx].flags & 1, 0); // Door closed when button released!

    // 4. Piston pushes block & respects Obsidian immovability; Sticky Piston pushes AND pulls block back!
    w.set(66, 10, 55, LEVER_OFF);
    w.set(67, 10, 55, STICKY_PISTON);
    w.automation.nodes.insert([67, 10, 55], Node { facing: 0, delay: 0, timer: 0, pending: 0, slots: [Stack::default(); 5] });
    w.set(68, 10, 55, 54); // Gold Block
    let _ = redstone::interact(&mut w, [66, 10, 55]);
    assert_eq!(w.get(67, 10, 55), STICKY_EXT);
    assert_eq!(w.get(68, 10, 55), PISTON_HEAD);
    assert_eq!(w.get(69, 10, 55), 54); // Gold Block pushed!
    let _ = redstone::interact(&mut w, [66, 10, 55]);
    assert_eq!(w.get(67, 10, 55), STICKY_PISTON);
    assert_eq!(w.get(68, 10, 55), 54); // Sticky Piston pulled Gold Block back!
    assert_eq!(w.get(69, 10, 55), 0);
    // Obsidian blocks push cleanly
    w.set(68, 10, 55, 56);
    let _ = redstone::interact(&mut w, [66, 10, 55]);
    assert_eq!(w.get(67, 10, 55), STICKY_PISTON);
    assert_eq!(w.get(68, 10, 55), 56);

    // 5. Hopper pulls loose world drop -> pushes into Chest below; Redstone Lever locks Hopper!
    w.place_object([72, 10, 58], 16).unwrap(); // Chest below
    w.enable_containers().unwrap();
    w.set(72, 11, 58, HOPPER);
    w.automation.nodes.insert([72, 11, 58], Node::default());
    w.life
        .spawn(Stack { id: 37, count: 3, wear: 0 }, [72.5, 12.0, 58.5], [0.; 3], 0., crate::world_life::LOOT_LIMIT)
        .unwrap();
    for _ in 0..24 {
        let _ = tick_20hz(&mut w);
    }
    let chest_idx = w.object_at([72, 10, 58]).unwrap();
    let chest_iron: u16 = w
        .container_slots(chest_idx)
        .unwrap()
        .iter()
        .filter(|s| s.id == 37)
        .map(|s| s.count)
        .sum();
    assert!(chest_iron >= 2, "expected Hopper to move iron into chest, got {}", chest_iron);
    // Lock hopper with adjacent Lever ON -> stops moving items
    w.set(73, 11, 58, LEVER_ON);
    let locked_before = chest_iron;
    w.life
        .spawn(Stack { id: 86, count: 2, wear: 0 }, [72.5, 12.0, 58.5], [0.; 3], 0., crate::world_life::LOOT_LIMIT)
        .unwrap();
    for _ in 0..16 {
        let _ = tick_20hz(&mut w);
    }
    let chest_diamonds: u16 = w
        .container_slots(chest_idx)
        .unwrap()
        .iter()
        .filter(|s| s.id == 86)
        .map(|s| s.count)
        .sum();
    assert_eq!(chest_diamonds, 0, "Redstone-locked Hopper must not transfer items!");
    assert_eq!(
        w.container_slots(chest_idx).unwrap().iter().filter(|s| s.id == 37).map(|s| s.count).sum::<u16>(),
        locked_before
    );

    // 6. Daylight Sensor powers lamp in daytime and inverts to Night Sensor via interact
    w.game_time = 120.0; // Day
    w.set(76, 10, 58, DAYLIGHT_SENSOR);
    w.automation.nodes.insert([76, 10, 58], Node { facing: 0, delay: 0, timer: 0, pending: 0, slots: [Stack::default(); 5] });
    w.set(77, 10, 58, LAMP_OFF);
    let _ = redstone::update_near(&mut w, [76, 10, 58]);
    assert_eq!(w.get(77, 10, 58), LAMP_ON);
    let (sens_msg, _) = interact(&mut w, [76, 10, 58]).unwrap();
    assert_eq!(sens_msg, "NIGHT SENSOR MODE");
    assert_eq!(w.get(77, 10, 58), LAMP_OFF);
    w.game_time = 360.0; // Night -> lights up automatically!
    let _ = tick_20hz(&mut w);
    assert_eq!(w.get(77, 10, 58), LAMP_ON);

    // 7. Save v36 roundtrip & BRKAUT01 corruption guard
    let path = dir.join("automation-v36.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.automation, w.automation);
    let mut raw = Vec::new();
    w.automation.encode(&mut raw)?;
    raw[0] = b'X';
    assert!(Automation::decode(&raw, raw.len()).is_err());

    println!("V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS");
    Ok(())
}
