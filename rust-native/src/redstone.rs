//! BrickRust 0.40: Redstone power solver (0..=15), dust connectivity, torches,
//! levers, pressure plates, redstone lamps, and TNT activation + chain reactions.
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    world::{World, X, Y, Z},
};
use std::{
    collections::{HashMap, VecDeque},
    io,
    path::Path,
};

pub const DUST_OFF: u8 = 124;
pub const DUST_ON: u8 = 125;
pub const TORCH: u8 = 126;
pub const LEVER_OFF: u8 = 127;
pub const LEVER_ON: u8 = 128;
pub const PLATE: u8 = 129;
pub const LAMP_OFF: u8 = 130;
pub const LAMP_ON: u8 = 131;
pub const TNT: u8 = 132;

pub const ITEM_DUST: u16 = 233;
pub const ITEM_TORCH: u16 = 234;
pub const ITEM_LEVER: u16 = 235;
pub const ITEM_PLATE: u16 = 236;
pub const ITEM_LAMP: u16 = 237;
pub const ITEM_TNT: u16 = 238;

pub const DIRS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

pub fn recipes() -> [Recipe; 6] {
    [
        Recipe {
            name: "4 REDSTONE DUST",
            cost: &[(10, 1), (80, 1)],
            output: Output::Item(ITEM_DUST, 4),
            bench: false,
        },
        Recipe {
            name: "REDSTONE TORCH",
            cost: &[(15, 1), (ITEM_DUST as u8, 1)],
            output: Output::Item(ITEM_TORCH, 1),
            bench: false,
        },
        Recipe {
            name: "LEVER",
            cost: &[(15, 1), (12, 1)],
            output: Output::Item(ITEM_LEVER, 1),
            bench: false,
        },
        Recipe {
            name: "PRESSURE PLATE",
            cost: &[(8, 2)],
            output: Output::Item(ITEM_PLATE, 1),
            bench: false,
        },
        Recipe {
            name: "REDSTONE LAMP",
            cost: &[(10, 1), (ITEM_DUST as u8, 4)],
            output: Output::Item(ITEM_LAMP, 1),
            bench: true,
        },
        Recipe {
            name: "TNT",
            cost: &[(4, 4), (34, 5)],
            output: Output::Item(ITEM_TNT, 1),
            bench: true,
        },
    ]
}

pub fn is_dust(id: u8) -> bool {
    matches!(id, DUST_OFF | DUST_ON)
}

pub fn is_component(id: u8) -> bool {
    (DUST_OFF..=TNT).contains(&id)
        || crate::automation::is_automation_block(id)
        || crate::transport_env::is_rail(id)
}

/// Returns true if the player or any living actor is standing on pressure plate `p`.
pub fn plate_pressed(w: &World, p: [i32; 3]) -> bool {
    if w.get(p[0], p[1], p[2]) != PLATE {
        return false;
    }
    let check = |pos: [f32; 3]| -> bool {
        pos[0] >= p[0] as f32 - 0.1
            && pos[0] <= p[0] as f32 + 1.1
            && pos[2] >= p[2] as f32 - 0.1
            && pos[2] <= p[2] as f32 + 1.1
            && (pos[1] - p[1] as f32).abs() < 0.45
    };
    if check([w.player[0], w.player[1], w.player[2]]) {
        return true;
    }
    w.actors.iter().any(|a| a.health > 0 && check(a.pos))
}

fn is_source(w: &World, p: [i32; 3]) -> bool {
    match w.get(p[0], p[1], p[2]) {
        TORCH | LEVER_ON | crate::automation::BUTTON_ON => true,
        PLATE => plate_pressed(w, p),
        crate::automation::DAYLIGHT_SENSOR => crate::automation::sensor_active(w, p),
        crate::transport_env::DETECTOR_RAIL => crate::transport_env::detector_active(w, p),
        _ => false,
    }
}

/// Compute exact Redstone signal strength (0..=15) across the connected circuit around `origin`.
pub fn solve_power(w: &World, origin: [i32; 3]) -> HashMap<[i32; 3], u8> {
    let mut power: HashMap<[i32; 3], u8> = HashMap::new();
    let mut queue: VecDeque<([i32; 3], u8)> = VecDeque::new();
    // Discover all power sources within 20 blocks horizontally and 6 vertically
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
                let p = [x, y, z];
                if is_source(w, p) {
                    power.insert(p, 15);
                    queue.push_back((p, 15));
                } else if w.get(x, y, z) == crate::automation::REPEATER_ON {
                    // Powered Repeater outputs fresh signal strength 15 ONLY out its front face!
                    let facing = w.automation.nodes.get(&p).map_or(0, |n| n.facing);
                    let d = crate::automation::facing_vec(facing);
                    let front = [x + d[0], y, z + d[2]];
                    if World::inside(front[0], front[1], front[2]) {
                        power.insert(front, 15);
                        if is_dust(w.get(front[0], front[1], front[2])) {
                            queue.push_back((front, 15));
                        }
                    }
                }
            }
        }
    }
    while let Some((p, lvl)) = queue.pop_front() {
        if lvl <= 1 {
            continue;
        }
        let b = w.get(p[0], p[1], p[2]);
        let next_lvl = if is_source(w, p) { 15 } else { lvl - 1 };
        // Direct 6 neighbors
        for d in DIRS {
            let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            if !World::inside(q[0], q[1], q[2]) || q[1] < 1 {
                continue;
            }
            let qb = w.get(q[0], q[1], q[2]);
            if is_dust(qb) {
                let cur = power.get(&q).copied().unwrap_or(0);
                if next_lvl > cur {
                    power.insert(q, next_lvl);
                    queue.push_back((q, next_lvl));
                }
            }
        }
        // Step up/down 1 block along horizontal axes for dust wires
        if is_dust(b) {
            for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for dy in [-1, 1] {
                    let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                    if World::inside(q[0], q[1], q[2]) && q[1] >= 1 && is_dust(w.get(q[0], q[1], q[2])) {
                        let cur = power.get(&q).copied().unwrap_or(0);
                        if next_lvl > cur {
                            power.insert(q, next_lvl);
                            queue.push_back((q, next_lvl));
                        }
                    }
                }
            }
        }
    }
    power
}

/// Returns the power level (0..=15) received by block `p` from adjacent powered dust or sources.
pub fn received_power(power: &HashMap<[i32; 3], u8>, p: [i32; 3]) -> u8 {
    let mut best = power.get(&p).copied().unwrap_or(0);
    for d in DIRS {
        let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        best = best.max(power.get(&q).copied().unwrap_or(0));
    }
    best
}

/// Update Redstone dust, lamps, and prime any powered TNT within 20 blocks of `origin`.
/// Returns `(dirty_chunks, triggered_tnt_count)`.
pub fn update_near(w: &mut World, origin: [i32; 3]) -> (Vec<[i32; 2]>, usize) {
    let power = solve_power(w, origin);
    let mut chunks = Vec::new();
    let mut primed = Vec::new();
    let mut mark = |p: [i32; 3]| {
        let c = [p[0] / 16, p[2] / 16];
        if !chunks.contains(&c) {
            chunks.push(c);
        }
    };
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
                let p = [x, y, z];
                let b = w.get(x, y, z);
                match b {
                    DUST_OFF | DUST_ON => {
                        let on = power.get(&p).copied().unwrap_or(0) > 0;
                        let target = if on { DUST_ON } else { DUST_OFF };
                        if b != target {
                            w.set(x, y, z, target);
                            mark(p);
                        }
                    }
                    LAMP_OFF | LAMP_ON => {
                        let on = received_power(&power, p) > 0;
                        let target = if on { LAMP_ON } else { LAMP_OFF };
                        if b != target {
                            w.set(x, y, z, target);
                            mark(p);
                        }
                    }
                    TNT => {
                        if received_power(&power, p) > 0 {
                            primed.push(p);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    crate::automation::apply_power(w, &power, origin, &mut chunks);
    crate::transport_env::update_rails(w, &power, origin, &mut chunks);
    let mut detonated = 0usize;
    for tnt_pos in primed {
        if w.get(tnt_pos[0], tnt_pos[1], tnt_pos[2]) == TNT {
            let (c, n) = detonate_chain(w, tnt_pos);
            detonated += n;
            for ch in c {
                if !chunks.contains(&ch) {
                    chunks.push(ch);
                }
            }
        }
    }
    (chunks, detonated)
}

/// Detonate TNT at `start` and propagate chain reactions to neighboring TNT blocks (up to 16 per chain).
pub fn detonate_chain(w: &mut World, start: [i32; 3]) -> (Vec<[i32; 2]>, usize) {
    let mut q = VecDeque::new();
    let mut chunks = Vec::new();
    let mut count = 0usize;
    if w.get(start[0], start[1], start[2]) != TNT {
        return (chunks, 0);
    }
    q.push_back(start);
    while let Some(p) = q.pop_front() {
        if count >= 16 || w.get(p[0], p[1], p[2]) != TNT {
            continue;
        }
        w.set(p[0], p[1], p[2], 0);
        count += 1;
        // Scan radius 3 for chain-reacting TNT before crater destroys them
        for dy in -3..=3 {
            for dz in -3..=3 {
                for dx in -3..=3 {
                    let n = [p[0] + dx, p[1] + dy, p[2] + dz];
                    if dx * dx + dy * dy + dz * dz <= 9
                        && World::inside(n[0], n[1], n[2])
                        && w.get(n[0], n[1], n[2]) == TNT
                    {
                        q.push_back(n);
                    }
                }
            }
        }
        let center = [p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5];
        w.explode(center);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = [(p[0] / 16 + dx).max(0), (p[2] / 16 + dz).max(0)];
                if !chunks.contains(&c) {
                    chunks.push(c);
                }
            }
        }
    }
    if count > 0 {
        println!("TNT_CHAIN_DETONATE count={}", count);
    }
    (chunks, count)
}

/// Toggle Lever (127 <-> 128) or ignite TNT (132) with Flint & Steel (222).
pub fn interact(w: &mut World, p: [i32; 3]) -> Option<(&'static str, Vec<[i32; 2]>)> {
    let b = w.get(p[0], p[1], p[2]);
    if b == LEVER_OFF {
        w.set(p[0], p[1], p[2], LEVER_ON);
        let (mut chunks, detonated) = update_near(w, p);
        let c = [p[0] / 16, p[2] / 16];
        if !chunks.contains(&c) {
            chunks.push(c);
        }
        return Some((
            if detonated > 0 {
                "LEVER ON - TNT DETONATED"
            } else {
                "LEVER ON"
            },
            chunks,
        ));
    }
    if b == LEVER_ON {
        w.set(p[0], p[1], p[2], LEVER_OFF);
        let (mut chunks, _) = update_near(w, p);
        let c = [p[0] / 16, p[2] / 16];
        if !chunks.contains(&c) {
            chunks.push(c);
        }
        return Some(("LEVER OFF", chunks));
    }
    if b == TNT && w.bag.enabled && w.bag.active().id == 222 {
        let (chunks, n) = detonate_chain(w, p);
        return Some((
            if n > 1 {
                "TNT CHAIN EXPLOSION"
            } else {
                "TNT DETONATED"
            },
            chunks,
        ));
    }
    None
}

/// Paint Redstone & TNT block tiles (row y=416, tiles 416..=425) and item sprites (row y=432, slots 0..6).
pub fn paint(p: &mut [u8]) {
    let put = |buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]| {
        let k = 4 * ((ty + y) * 256 + tx + x);
        buf[k..k + 4].copy_from_slice(&c);
    };
    // Tiles 416 (DUST_OFF), 417 (DUST_ON)
    for (idx, lit) in [(0usize, false), (1usize, true)] {
        for y in 0..16 {
            for x in 0..16 {
                let cross = (6..=9).contains(&x) || (6..=9).contains(&y);
                let center = (5..=10).contains(&x) && (5..=10).contains(&y);
                let c = if cross || center {
                    if lit {
                        if (x + y) % 3 == 0 {
                            [255, 110, 88, 255]
                        } else {
                            [235, 28, 24, 255]
                        }
                    } else {
                        [112, 18, 18, 255]
                    }
                } else {
                    [0, 0, 0, 0]
                };
                put(p, idx * 16, 416, x, y, c);
            }
        }
    }
    // Tile 418: Redstone Torch (wood shaft + glowing crimson head)
    for y in 0..16 {
        for x in 0..16 {
            let c = if y < 6 {
                if (x + y) % 2 == 0 {
                    [255, 76, 52, 255]
                } else {
                    [210, 22, 22, 255]
                }
            } else {
                [124, 86, 48, 255]
            };
            put(p, 2 * 16, 416, x, y, c);
        }
    }
    // Tiles 419 (LEVER_OFF), 420 (LEVER_ON)
    for (idx, on) in [(3usize, false), (4usize, true)] {
        for y in 0..16 {
            for x in 0..16 {
                let c = if y > 10 {
                    [96, 98, 102, 255]
                } else if on {
                    [235, 60, 48, 255]
                } else {
                    [138, 98, 56, 255]
                };
                put(p, idx * 16, 416, x, y, c);
            }
        }
    }
    // Tile 421: Pressure Plate (oak plank slab)
    for y in 0..16 {
        for x in 0..16 {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let c = if border {
                [134, 96, 54, 255]
            } else {
                [188, 142, 86, 255]
            };
            put(p, 5 * 16, 416, x, y, c);
        }
    }
    // Tiles 422 (LAMP_OFF), 423 (LAMP_ON)
    for (idx, on) in [(6usize, false), (7usize, true)] {
        for y in 0..16 {
            for x in 0..16 {
                let grid = x == 0 || x == 15 || y == 0 || y == 15 || x == 7 || x == 8 || y == 7 || y == 8;
                let c = if grid {
                    if on {
                        [142, 92, 34, 255]
                    } else {
                        [56, 36, 22, 255]
                    }
                } else if on {
                    [255, 226, 124, 255]
                } else {
                    [102, 68, 42, 255]
                };
                put(p, idx * 16, 416, x, y, c);
            }
        }
    }
    // Tile 424 (TNT side), 425 (TNT top)
    for y in 0..16 {
        for x in 0..16 {
            let band = (5..=10).contains(&y);
            let letter = band
                && ((y == 6 && ((2..=4).contains(&x) || (11..=13).contains(&x)))
                    || (y >= 6 && y <= 9 && (x == 3 || x == 12 || x == 6 || x == 9))
                    || (x == 7 && y == 7)
                    || (x == 8 && y == 8));
            let c = if letter {
                [26, 26, 28, 255]
            } else if band {
                [238, 236, 232, 255]
            } else if x % 4 == 0 {
                [172, 32, 24, 255]
            } else {
                [214, 46, 34, 255]
            };
            put(p, 8 * 16, 416, x, y, c);
            // Top face: bundled red dynamite sticks + black fuse center
            let fuse = (7..=8).contains(&x) && (7..=8).contains(&y);
            let top_c = if fuse {
                [38, 36, 34, 255]
            } else if (x % 4 == 0) || (y % 4 == 0) {
                [148, 30, 22, 255]
            } else {
                [212, 54, 40, 255]
            };
            put(p, 9 * 16, 416, x, y, top_c);
        }
    }
    // Item icons at row y=432: 233(dust), 234(torch), 235(lever), 236(plate), 237(lamp), 238(tnt)
    for y in 0..16i32 {
        for x in 0..16i32 {
            // 233: Redstone Dust pile (x=0..16)
            let d2 = (x - 8) * (x - 8) + (y - 9) * (y - 9);
            let c_dust = if d2 <= 20 && y >= 5 {
                if (x + y) % 3 == 0 { [255, 118, 96, 255] } else { [226, 26, 24, 255] }
            } else {
                [0, 0, 0, 0]
            };
            put(p, 0, 432, x as usize, y as usize, c_dust);
            // 234: Redstone Torch icon (x=16..32)
            let c_torch = if (6..=9).contains(&x) && (3..=6).contains(&y) {
                [255, 58, 42, 255]
            } else if (7..=8).contains(&x) && (7..=13).contains(&y) {
                [132, 92, 52, 255]
            } else {
                [0, 0, 0, 0]
            };
            put(p, 16, 432, x as usize, y as usize, c_torch);
            // 235: Lever icon (x=32..48)
            let c_lever = if (4..=11).contains(&x) && (11..=13).contains(&y) {
                [112, 114, 118, 255]
            } else if (x + y == 15) && (4..=10).contains(&y) {
                [152, 108, 62, 255]
            } else if (x == 11 || x == 12) && (3..=4).contains(&y) {
                [235, 54, 42, 255]
            } else {
                [0, 0, 0, 0]
            };
            put(p, 32, 432, x as usize, y as usize, c_lever);
            // 236: Pressure plate icon (x=48..64)
            let c_plate = if (2..=13).contains(&x) && (9..=12).contains(&y) {
                if y == 9 { [214, 168, 106, 255] } else { [158, 116, 66, 255] }
            } else {
                [0, 0, 0, 0]
            };
            put(p, 48, 432, x as usize, y as usize, c_plate);
            // 237: Redstone lamp icon (x=64..80)
            let c_lamp = if (2..=13).contains(&x) && (2..=13).contains(&y) {
                if x == 2 || x == 13 || y == 2 || y == 13 || x == 7 || y == 7 {
                    [110, 72, 34, 255]
                } else {
                    [255, 222, 118, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            put(p, 64, 432, x as usize, y as usize, c_lamp);
            // 238: TNT icon (x=80..96)
            let c_tnt = if (2..=13).contains(&x) && (2..=13).contains(&y) {
                if (6..=9).contains(&y) {
                    [240, 238, 234, 255]
                } else {
                    [214, 44, 34, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            put(p, 80, 432, x as usize, y as usize, c_tnt);
        }
    }
}

/// Visual demo for v0.40 Redstone circuit screenshot: Lever ON -> lit Redstone Dust line -> Lit Lamp + TNT + Brewing Stand.
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.gear.xp = 25;
    w.bag.slots.fill(Stack::default());
    for (i, (id, n)) in [
        (ITEM_DUST, 16),
        (ITEM_LEVER, 4),
        (ITEM_LAMP, 4),
        (ITEM_TNT, 4),
        (222, 1), // Flint & Steel
        (crate::alchemy::ITEM_BREW_STAND, 1),
        (crate::alchemy::POTION_SPEED, 1),
        (crate::alchemy::POTION_FIRE_RES, 1),
        (crate::alchemy::POTION_STRENGTH, 1),
    ]
    .into_iter()
    .enumerate()
    {
        w.bag.slots[i] = Stack { id, count: n, wear: 0 };
    }
    w.bag.hotbar = 0;
    w.effects.speed = 84.0;
    w.effects.fire_res = 115.0;
    w.effects.strength = 88.0;
    w.sync_bag();
    // Build a live lit circuit in front of player: Lever ON -> 4 lit dust -> Lit Lamp + TNT beside unpowered branch
    w.set(57, 10, 57, LEVER_ON);
    w.set(58, 10, 57, DUST_OFF);
    w.set(59, 10, 57, DUST_OFF);
    w.set(60, 10, 57, DUST_OFF);
    w.set(61, 10, 57, LAMP_OFF);
    w.set(62, 10, 57, TORCH);
    w.set(63, 10, 56, TNT);
    w.set(60, 10, 56, crate::alchemy::BREW_BLOCK);
    let _ = update_near(&mut w, [60, 10, 57]);
    w.actors.clear();
    w.player = [60.0, 10., 60.5, 0., -0.22];
    w.game_time = 120.0;
    w
}

/// Comprehensive ARM64 Redstone & TNT chain-reaction contract test.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 62.5, 0., 0.];
    w.set(61, 10, 62, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    for (id, count) in [(10, 4), (80, 4), (15, 4), (12, 4), (8, 4), (4, 8), (34, 10)] {
        w.bag.add(Stack { id, count, wear: 0 }).unwrap();
    }
    w.sync_bag();

    // 1. Craft all 6 Redstone & TNT items in Survival (craft dust twice: 1 for torch + 4 for lamp + 3 spare)
    for name in [
        "4 REDSTONE DUST",
        "4 REDSTONE DUST",
        "REDSTONE TORCH",
        "LEVER",
        "PRESSURE PLATE",
        "REDSTONE LAMP",
        "TNT",
    ] {
        let idx = crate::content::RECIPES
            .iter()
            .position(|r| r.name == name)
            .expect(name);
        assert!(crate::content::CRAFT_BOOK.contains(&idx), "missing from CRAFT_BOOK: {}", name);
        w.craft(idx).unwrap();
    }
    assert!(w.bag.total(ITEM_DUST) >= 3);
    assert_eq!(w.bag.total(ITEM_TORCH), 1);
    assert_eq!(w.bag.total(ITEM_LEVER), 1);
    assert_eq!(w.bag.total(ITEM_PLATE), 1);
    assert_eq!(w.bag.total(ITEM_LAMP), 1);
    assert_eq!(w.bag.total(ITEM_TNT), 1);

    // 2. Signal strength 15 -> 1 across 15 dust blocks; 16th dust stays unpowered!
    w.set(45, 10, 55, LEVER_OFF);
    for dx in 1..=16 {
        w.set(45 + dx, 10, 55, DUST_OFF);
    }
    w.set(60, 10, 56, LAMP_OFF); // Adjacent to 15th dust (power 1) -> lights up!
    w.set(62, 10, 55, LAMP_OFF); // Adjacent to 16th dust (power 0) -> stays dark!
    let _ = update_near(&mut w, [53, 10, 55]);
    assert_eq!(w.get(46, 10, 55), DUST_OFF);
    assert_eq!(w.get(60, 10, 56), LAMP_OFF);

    // Flip Lever ON -> 15 dust light up, 16th stays OFF, Lamp at 15th lights up, Lamp at 16th stays OFF
    let (msg, _) = interact(&mut w, [45, 10, 55]).unwrap();
    assert_eq!(msg, "LEVER ON");
    let power = solve_power(&w, [53, 10, 55]);
    assert_eq!(power.get(&[46, 10, 55]).copied(), Some(15));
    assert_eq!(power.get(&[60, 10, 55]).copied(), Some(1));
    assert_eq!(power.get(&[61, 10, 55]).copied(), None);
    assert_eq!(w.get(60, 10, 55), DUST_ON);
    assert_eq!(w.get(61, 10, 55), DUST_OFF);
    assert_eq!(w.get(60, 10, 56), LAMP_ON);
    assert_eq!(w.get(62, 10, 55), LAMP_OFF);
    assert!(w.lights.contains(&[60, 10, 56]));

    // Flip Lever OFF -> circuit turns off cleanly
    let (msg_off, _) = interact(&mut w, [45, 10, 55]).unwrap();
    assert_eq!(msg_off, "LEVER OFF");
    assert_eq!(w.get(60, 10, 56), LAMP_OFF);
    assert!(!w.lights.contains(&[60, 10, 56]));

    // 3. Pressure Plate powers adjacent lamp when player stands on it
    w.set(60, 10, 60, PLATE);
    w.set(61, 10, 60, LAMP_OFF);
    w.player = [60.5, 10., 60.5, 0., 0.];
    assert!(plate_pressed(&w, [60, 10, 60]));
    let _ = update_near(&mut w, [60, 10, 60]);
    assert_eq!(w.get(61, 10, 60), LAMP_ON);
    w.player = [60.5, 10., 64.5, 0., 0.];
    let _ = update_near(&mut w, [60, 10, 60]);
    assert_eq!(w.get(61, 10, 60), LAMP_OFF);

    // 4. Redstone-activated TNT + Chain Reaction (3 TNT blocks linked within radius 3)
    w.set(70, 10, 55, LEVER_OFF);
    w.set(71, 10, 55, DUST_OFF);
    w.set(72, 10, 55, TNT);
    w.set(74, 10, 55, TNT);
    w.set(76, 10, 55, TNT);
    let (tnt_msg, _) = interact(&mut w, [70, 10, 55]).unwrap();
    assert_eq!(tnt_msg, "LEVER ON - TNT DETONATED");
    assert_eq!(w.get(72, 10, 55), 0);
    assert_eq!(w.get(74, 10, 55), 0);
    assert_eq!(w.get(76, 10, 55), 0);

    // 5. Save v34 roundtrip of Redstone Torch, Lever, Lamp ON, Dust ON, Plate
    w.set(48, 10, 58, TORCH);
    w.set(49, 10, 58, DUST_OFF);
    w.set(50, 10, 58, LAMP_OFF);
    let _ = update_near(&mut w, [49, 10, 58]);
    assert_eq!(w.get(50, 10, 58), LAMP_ON);
    let path = dir.join("redstone-v34.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.get(48, 10, 58), TORCH);
    assert_eq!(reopened.get(49, 10, 58), DUST_ON);
    assert_eq!(reopened.get(50, 10, 58), LAMP_ON);
    assert!(reopened.lights.contains(&[50, 10, 58]));

    println!("V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS");
    Ok(())
}
