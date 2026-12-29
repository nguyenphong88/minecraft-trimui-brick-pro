//! BrickRust 0.38: Anvil station, Lava Bucket & water-lava reactions,
//! Survival pet naming, critical hits, knockback, and furnace XP contracts.
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    world::{World, X, Y, Z},
};
use std::{io, path::Path};

pub const LAVA_BUCKET: u16 = 230;
pub const ANVIL_ITEM: u16 = 231;
pub const ANVIL_BLOCK: u8 = 122;
pub const LAVA_BLOCK: u8 = 121;
pub const ANVIL_REPAIR_XP: u32 = 2;
pub const ANVIL_COMBINE_XP: u32 = 2;
pub const SURVIVAL_TAG_XP: u32 = 1;

pub fn recipes() -> [Recipe; 2] {
    [
        Recipe {
            name: "ANVIL",
            cost: &[(53, 3), (37, 4)],
            output: Output::Item(ANVIL_ITEM, 1),
            bench: true,
        },
        Recipe {
            name: "NAME TAG",
            cost: &[(37, 1), (64, 1), (68, 1)],
            output: Output::Item(229, 1),
            bench: true,
        },
    ]
}

/// Returns true if a placed Anvil block (122) is within 6 blocks of the player.
pub fn has_anvil(w: &World) -> bool {
    let [px, py, pz] = [
        w.player[0].floor() as i32,
        w.player[1].floor() as i32,
        w.player[2].floor() as i32,
    ];
    for yy in (py - 3).max(1)..=(py + 4).min(Y - 1) {
        for zz in (pz - 6).max(0)..=(pz + 6).min(Z - 1) {
            for xx in (px - 6).max(0)..=(px + 6).min(X - 1) {
                if w.get(xx, yy, zz) == ANVIL_BLOCK {
                    return true;
                }
            }
        }
    }
    false
}

/// Material ID required to repair a damaged tool, weapon, shield, bow, or armor piece on the Anvil.
pub fn repair_material(id: u16) -> Option<u16> {
    match id {
        // Legacy & wooden tools / bow
        90 | 100..=104 | 154 | 240 => Some(8), // Planks
        // Stone tools
        105..=109 | 241 => Some(12), // Cobble
        // Iron tools, shears, shield, iron armor
        110..=114 | 145..=148 | 153 | 196 | 242 => Some(37), // Iron Ingot
        // Gold tools
        115..=119 => Some(85), // Gold Ingot
        // Diamond/Gem tools & gem armor
        120..=124 | 149..=152 | 272 => Some(86), // Diamond
        // Netherite tools & Mace
        266 | 267 | 273 => Some(265), // Netherite Ingot
        // Crossbow & Fishing Rod
        259 | 268 => Some(68), // String
        // Wool armor
        141..=144 => Some(29), // Wool
        _ => None,
    }
}

/// Repair the active hotbar tool/armor to full durability at the Anvil (2 XP + 1 material in Survival).
pub fn anvil_repair(w: &mut World) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let idx = w.bag.hotbar as usize;
    let s = w.bag.slots[idx];
    let max_wear = crate::registry::initial_wear(s.id);
    if s.count == 0 || max_wear == 0 {
        return Err("HOLD A TOOL OR ARMOR");
    }
    if s.wear >= max_wear {
        return Err("ALREADY FULL DURABILITY");
    }
    let mat = repair_material(s.id).ok_or("ITEM CANNOT BE REPAIRED")?;
    let before_bag = w.bag.clone();
    let before_xp = w.gear.xp;
    if !w.creative {
        if w.gear.xp < ANVIL_REPAIR_XP {
            return Err("NEED 2 XP TO REPAIR");
        }
        if w.bag.total(mat) < 1 {
            return Err("MISSING REPAIR MATERIAL");
        }
        if w.bag.take(mat, 1).is_err() {
            w.bag = before_bag;
            return Err("MISSING REPAIR MATERIAL");
        }
        w.gear.xp -= ANVIL_REPAIR_XP;
    }
    w.bag.slots[idx].wear = max_wear;
    if w.bag.validate().is_err() {
        w.bag = before_bag;
        w.gear.xp = before_xp;
        return Err("REPAIR FAILED");
    }
    w.sync_bag();
    w.dirty = true;
    Ok("ANVIL REPAIRED TO FULL")
}

/// Combine active worn item with another worn/matching copy in bag (+12% bonus, capped at max_wear, 2 XP).
pub fn anvil_combine(w: &mut World) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let idx = w.bag.hotbar as usize;
    let a = w.bag.slots[idx];
    let max_wear = crate::registry::initial_wear(a.id);
    if a.count != 1 || max_wear == 0 {
        return Err("HOLD A REPAIRABLE ITEM");
    }
    if a.wear >= max_wear {
        return Err("ALREADY FULL DURABILITY");
    }
    let donor = (0..w.bag.slots.len()).find(|&j| {
        j != idx && w.bag.slots[j].count == 1 && w.bag.slots[j].id == a.id && w.bag.slots[j].wear > 0
    });
    let donor = donor.ok_or("NEED SECOND MATCHING ITEM")?;
    if !w.creative && w.gear.xp < ANVIL_COMBINE_XP {
        return Err("NEED 2 XP TO COMBINE");
    }
    let before_bag = w.bag.clone();
    let before_xp = w.gear.xp;
    let bonus = ((max_wear as u32) * 12 / 100).max(1) as u16;
    let combined = a
        .wear
        .saturating_add(w.bag.slots[donor].wear)
        .saturating_add(bonus)
        .min(max_wear);
    if !w.creative {
        w.gear.xp -= ANVIL_COMBINE_XP;
    }
    w.bag.slots[donor] = Stack::default();
    w.bag.slots[idx].wear = combined;
    if w.bag.validate().is_err() {
        w.bag = before_bag;
        w.gear.xp = before_xp;
        return Err("COMBINE FAILED");
    }
    w.sync_bag();
    w.dirty = true;
    Ok("ANVIL COMBINED +12%")
}

/// Find nearest living non-villager creature within 5.5 blocks for Anvil naming.
pub fn nearest_nameable(w: &World) -> Option<usize> {
    let p = [w.player[0], w.player[1], w.player[2]];
    let mut best: Option<(usize, f32)> = None;
    for (i, a) in w.actors.iter().enumerate() {
        if a.health == 0 {
            continue;
        }
        let dx = a.pos[0] - p[0];
        let dy = a.pos[1] - p[1];
        let dz = a.pos[2] - p[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 <= 5.5 * 5.5 && best.is_none_or(|(_, bd)| d2 < bd) {
            best = Some((i, d2));
        }
    }
    best.map(|(i, _)| i)
}

/// Check water-lava adjacency around `center`:
/// Any lava source (121) adjacent to water (23, 29..=43, 46) hardens into Obsidian (56).
/// Returns list of affected chunk coordinates `[cx, cz]`.
pub fn react_around(w: &mut World, center: [i32; 3]) -> Vec<[i32; 2]> {
    let mut chunks = Vec::new();
    let mut mark = |p: [i32; 3]| {
        let c = [p[0] / 16, p[2] / 16];
        if !chunks.contains(&c) {
            chunks.push(c);
        }
    };
    let offsets = [
        [0, 0, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    let has_water_neighbor = |world: &World, p: [i32; 3]| -> bool {
        [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ]
        .iter()
        .any(|d| {
            let b = world.get(p[0] + d[0], p[1] + d[1], p[2] + d[2]);
            crate::water::is(b) || b == 46
        })
    };
    for d in offsets {
        let q = [center[0] + d[0], center[1] + d[1], center[2] + d[2]];
        if World::inside(q[0], q[1], q[2])
            && w.get(q[0], q[1], q[2]) == LAVA_BLOCK
            && has_water_neighbor(w, q)
        {
            w.set(q[0], q[1], q[2], 56);
            mark(q);
        }
    }
    chunks
}

/// Apply safe horizontal + vertical knockback to actor `index` away from `origin`.
pub fn apply_knockback(w: &mut World, index: usize, origin: [f32; 3], strength: f32) {
    let Some(a) = w.actors.get(index).cloned() else {
        return;
    };
    if a.health == 0 {
        return;
    }
    let mut dx = a.pos[0] - origin[0];
    let mut dz = a.pos[2] - origin[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.001 {
        dx = w.player[3].sin();
        dz = -w.player[3].cos();
    } else {
        dx /= len;
        dz /= len;
    }
    let steps = 4;
    let mut cur = a.pos;
    for _ in 0..steps {
        let cand = [
            (cur[0] + dx * (strength / steps as f32)).clamp(1.2, X as f32 - 1.2),
            cur[1],
            (cur[2] + dz * (strength / steps as f32)).clamp(1.2, Z as f32 - 1.2),
        ];
        if w.room_for(index, cand, &a) {
            cur = cand;
        } else {
            break;
        }
    }
    w.actors[index].pos = cur;
    w.actors[index].vy = w.actors[index].vy.max(3.4);
}

/// Paint atlas tiles and item sprites for v0.38:
/// - Block tile 392 (y=384, x=128): Anvil side (dark forged iron with bevel & seam)
/// - Block tile 393 (y=384, x=144): Anvil top (forged steel work face)
/// - Item 230 (y=400, x=128): Lava Bucket icon
/// - Item 231 (y=400, x=144): Anvil item icon
pub fn paint(p: &mut [u8]) {
    // Tile 392: Anvil side (x=128..144, y=384..400)
    for y in 0..16usize {
        for x in 0..16usize {
            let k = 4 * ((384 + y) * 256 + 128 + x);
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let rivet = (y == 3 || y == 12) && (x == 3 || x == 12);
            let band = y == 6 || y == 10;
            let noise = ((x * 13 + y * 7) % 5) as u8 * 4;
            let base: u8 = if border {
                44
            } else if rivet {
                122
            } else if band {
                56
            } else {
                72 + noise
            };
            p[k..k + 4].copy_from_slice(&[base, base + 2, base + 7, 255]);
        }
    }
    // Tile 393: Anvil top face (x=144..160, y=384..400)
    for y in 0..16usize {
        for x in 0..16usize {
            let k = 4 * ((384 + y) * 256 + 144 + x);
            let rim = x <= 1 || x >= 14 || y <= 1 || y >= 14;
            let scratch = (x == y && (4..12).contains(&x)) || (x + y == 15 && (5..11).contains(&x));
            let noise = ((x * 11 + y * 5) % 4) as u8 * 5;
            let base: u8 = if rim {
                58
            } else if scratch {
                134
            } else {
                92 + noise
            };
            p[k..k + 4].copy_from_slice(&[base, base + 3, base + 9, 255]);
        }
    }
    // Item 230: Lava Bucket (x=128..144, y=400..416)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let k = 4 * ((400 + y as usize) * 256 + 128 + x as usize);
            let handle = y == 2 && (5..=10).contains(&x) || (y == 3 && (x == 4 || x == 11));
            let rim = y == 4 && (3..=12).contains(&x);
            let lava = (y == 5 && (4..=11).contains(&x)) || (y == 6 && (5..=10).contains(&x));
            let body = (5..=13).contains(&y)
                && (x >= 3 + (y - 5) / 3)
                && (x <= 12 - (y - 5) / 3);
            let c = if handle {
                [170, 178, 190, 255]
            } else if lava {
                if (x + y) % 3 == 0 {
                    [255, 232, 92, 255]
                } else {
                    [255, 112, 22, 255]
                }
            } else if rim {
                [198, 206, 218, 255]
            } else if body {
                let edge = x == 3 + (y - 5) / 3 || x == 12 - (y - 5) / 3 || y == 13;
                if edge {
                    [90, 96, 108, 255]
                } else if x < 7 {
                    [172, 180, 192, 255]
                } else {
                    [132, 140, 152, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            p[k..k + 4].copy_from_slice(&c);
        }
    }
    // Item 231: Anvil icon (x=144..160, y=400..416)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let k = 4 * ((400 + y as usize) * 256 + 144 + x as usize);
            let top = (3..=6).contains(&y) && (1..=14).contains(&x);
            let neck = (7..=10).contains(&y) && (5..=10).contains(&x);
            let base = (11..=13).contains(&y) && (3..=12).contains(&x);
            let c = if top || neck || base {
                let hi = (y == 3 && (2..=13).contains(&x)) || (y == 11 && (4..=11).contains(&x));
                let lo = y == 6 || y == 13 || x == 1 || x == 14;
                if hi {
                    [146, 154, 166, 255]
                } else if lo {
                    [50, 54, 62, 255]
                } else {
                    [92, 98, 110, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            p[k..k + 4].copy_from_slice(&c);
        }
    }
}

/// Interactive visual demo for v0.38 screenshots (Anvil, Obsidian reaction, Lava Bucket, Survival tag).
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.gear.xp = 24;
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = Stack {
        id: 111, // Iron Sword, worn
        count: 1,
        wear: 80,
    };
    w.bag.slots[1] = Stack {
        id: LAVA_BUCKET,
        count: 1,
        wear: 0,
    };
    w.bag.slots[2] = Stack {
        id: 33, // Water Bucket
        count: 1,
        wear: 0,
    };
    w.bag.slots[3] = Stack {
        id: ANVIL_ITEM,
        count: 2,
        wear: 0,
    };
    w.bag.slots[4] = Stack {
        id: 229, // Name Tag
        count: 3,
        wear: 0,
    };
    w.bag.slots[5] = Stack {
        id: 37, // Iron Ingot
        count: 8,
        wear: 0,
    };
    w.bag.slots[6] = Stack {
        id: 111, // Second worn Iron Sword for combine
        count: 1,
        wear: 100,
    };
    w.bag.hotbar = 0;
    w.sync_bag();
    // Place Anvil, Lava basin, Water basin, Obsidian result, and a named sheep
    w.set(60, 10, 57, ANVIL_BLOCK);
    w.set(58, 10, 57, 56); // Obsidian from water+lava
    w.set(59, 10, 56, LAVA_BLOCK);
    w.set(62, 10, 57, 23); // Water
    w.actors.clear();
    let mut sheep = crate::actors::Actor {
        kind: 4,
        young: 0,
        rest: 0,
        pos: [61.5, 10., 57.5],
        health: 8,
        vy: 0.,
        phase: 0.2,
        cooldown: 0.,
        respawn: 0.,
        yaw: 2.5,
        walk: 0.,
    };
    sheep.health = sheep.max_health();
    w.actors.push(sheep);
    w.tags[0] = "jeb_".into();
    w.player = [60.5, 10., 60.5, 0., -0.22];
    w.game_time = 110.0;
    w
}

/// Comprehensive ARM64 unit + persistence contract suite for BrickRust 0.38.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;

    // 1. Craft Anvil (3 Iron Blocks + 4 Iron Ingots) & Name Tag (Iron + Paper + String) in Survival
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 60.5, 0., 0.];
    w.set(61, 10, 60, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    w.bag.add(Stack { id: 53, count: 3, wear: 0 }).unwrap();
    w.bag.add(Stack { id: 37, count: 6, wear: 0 }).unwrap();
    w.bag.add(Stack { id: 64, count: 2, wear: 0 }).unwrap();
    w.bag.add(Stack { id: 68, count: 2, wear: 0 }).unwrap();
    w.sync_bag();
    let anvil_recipe = crate::content::RECIPES
        .iter()
        .position(|r| r.name == "ANVIL")
        .expect("ANVIL recipe missing");
    let tag_recipe = crate::content::RECIPES
        .iter()
        .position(|r| r.name == "NAME TAG")
        .expect("NAME TAG recipe missing");
    assert!(crate::content::CRAFT_BOOK.contains(&anvil_recipe));
    assert!(crate::content::CRAFT_BOOK.contains(&tag_recipe));
    w.craft(anvil_recipe).unwrap();
    w.craft(tag_recipe).unwrap();
    assert_eq!(w.bag.total(ANVIL_ITEM), 1);
    assert_eq!(w.bag.total(229), 1);

    // 2. Place Anvil block (122), verify survival repair + combine + insufficient XP rollback + mining back
    let anvil_slot = w.bag.slots.iter().position(|s| s.id == ANVIL_ITEM).unwrap();
    w.bag.hotbar = anvil_slot as u8;
    w.sync_bag();
    w.place([60, 10, 58]).unwrap();
    assert_eq!(w.get(60, 10, 58), ANVIL_BLOCK);
    assert!(has_anvil(&w));
    assert_eq!(w.bag.total(ANVIL_ITEM), 0);

    // Repair worn Iron Sword (111, max wear 251)
    w.bag.slots[0] = Stack { id: 111, count: 1, wear: 40 };
    w.bag.hotbar = 0;
    w.gear.xp = 1; // Not enough XP (needs 2)
    assert!(anvil_repair(&mut w).is_err());
    assert_eq!(w.bag.slots[0].wear, 40);
    assert_eq!(w.gear.xp, 1);
    w.gear.xp = 6;
    anvil_repair(&mut w).unwrap();
    assert_eq!(w.bag.slots[0].wear, 251);
    assert_eq!(w.gear.xp, 4);
    assert!(anvil_repair(&mut w).is_err()); // Already full durability

    // Combine two worn Iron Picks (110, max wear 251): 80 + 90 + 30 (12%) = 200
    w.bag.slots[0] = Stack { id: 110, count: 1, wear: 80 };
    w.bag.slots[1] = Stack { id: 110, count: 1, wear: 90 };
    w.bag.hotbar = 0;
    anvil_combine(&mut w).unwrap();
    assert_eq!(w.bag.slots[0].wear, 200);
    assert_eq!(w.bag.slots[1].count, 0);
    assert_eq!(w.gear.xp, 2);
    // Combine without second copy fails cleanly
    assert!(anvil_combine(&mut w).is_err());

    // 3. Survival Name Tag (requires Anvil + 1 XP + consumes 1 Name Tag)
    let sheep = crate::actors::Actor {
        kind: 4,
        young: 0,
        rest: 0,
        pos: [60.5, 10., 57.5],
        health: 8,
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    };
    w.actors.push(sheep);
    assert_eq!(nearest_nameable(&w), Some(0));
    // Remove Anvil -> survival naming rejected
    w.set(60, 10, 58, 0);
    assert!(!has_anvil(&w));
    assert!(crate::hatch::name(&mut w, 0, "jeb_").is_err());
    assert_eq!(w.bag.total(229), 1);
    assert_eq!(w.gear.xp, 2);
    // Restore Anvil -> survival naming succeeds and consumes 1 tag + 1 XP
    w.set(60, 10, 58, ANVIL_BLOCK);
    assert_eq!(crate::hatch::name(&mut w, 0, "jeb_").unwrap(), "RAINBOW WOOL");
    assert_eq!(w.tags[0], "jeb_");
    assert_eq!(w.bag.total(229), 0);
    assert_eq!(w.gear.xp, 1);
    // Mine Anvil with Iron Pick -> drops ANVIL_ITEM (231)
    w.bag.hotbar = 0; // Iron Pick (110)
    w.sync_bag();
    w.mine([60, 10, 58]).unwrap();
    assert_eq!(w.get(60, 10, 58), 0);
    w.player = [60.5, 10., 58.5, 0., 0.];
    for _ in 0..16 {
        w.tick_loose_items(0.05);
    }
    assert_eq!(w.bag.total(ANVIL_ITEM), 1);
    w.set(60, 10, 58, ANVIL_BLOCK);

    // 4. Lava Bucket scoop, pour, water+lava -> Obsidian / Stone / Cobblestone, & Lava Furnace Fuel remainder
    w.player = [52.5, 10., 52.5, 0., 0.];
    w.set(55, 10, 55, LAVA_BLOCK);
    w.bag.slots[2] = Stack { id: 32, count: 1, wear: 0 }; // Empty Bucket
    w.bag.hotbar = 2;
    w.sync_bag();
    w.bucket_use([55, 10, 55], [55, 11, 55]).unwrap();
    assert_eq!(w.get(55, 10, 55), 0);
    assert_eq!(w.bag.slots[2].id, LAVA_BUCKET);

    // Pour Lava into Water Source -> Stone (3)
    w.set(55, 10, 56, 23);
    w.bucket_use([55, 10, 56], [55, 11, 56]).unwrap();
    assert_eq!(w.get(55, 10, 56), 3);
    assert_eq!(w.bag.slots[2].id, 32);

    // Scoop fresh Lava and pour into Flowing Water -> Cobblestone (12)
    w.set(55, 10, 55, LAVA_BLOCK);
    w.bucket_use([55, 10, 55], [55, 11, 55]).unwrap();
    assert_eq!(w.bag.slots[2].id, LAVA_BUCKET);
    w.set(55, 10, 57, 30); // Flowing water level 2
    w.bucket_use([55, 10, 57], [55, 11, 57]).unwrap();
    assert_eq!(w.get(55, 10, 57), 12);
    assert_eq!(w.bag.slots[2].id, 32);

    // Water poured adjacent to Lava Source -> Obsidian (56)
    w.set(57, 10, 55, LAVA_BLOCK);
    w.bag.slots[2] = Stack { id: 33, count: 1, wear: 0 }; // Water Bucket
    w.sync_bag();
    w.bucket_use([58, 9, 55], [58, 10, 55]).unwrap();
    assert_eq!(w.get(57, 10, 55), 56);

    // Lava Bucket as Furnace Fuel (20,000 ticks + Empty Bucket remainder) + Furnace XP persistence
    w.place_object([54, 10, 52], 17).unwrap();
    w.enable_containers().unwrap();
    w.bag.slots[3] = Stack { id: 44, count: 2, wear: 0 }; // Iron Ore
    w.bag.slots[4] = Stack { id: LAVA_BUCKET, count: 1, wear: 0 };
    w.sync_bag();
    let fi = w.object_at([54, 10, 52]).unwrap();
    let xp_before_smelt = w.gear.xp;
    w.container_click(fi, 6, false, true).unwrap(); // quickmove slot 3 (input)
    w.container_click(fi, 7, false, true).unwrap(); // quickmove slot 4 (lava bucket fuel)
    for _ in 0..200 {
        w.tick_containers(0.05);
    }
    let fslots = w.container_slots(fi).unwrap();
    assert_eq!(fslots[1], Stack { id: 32, count: 1, wear: 0 }); // Empty Bucket returned!
    assert_eq!(fslots[2], Stack { id: 37, count: 1, wear: 0 }); // Iron Ingot smelted
    assert_eq!(w.gear.xp, xp_before_smelt + 1); // Furnace XP awarded!

    // 5. Critical Hits (1.5x damage) & Knockback (safe collision-checked pushback)
    w.actors.clear();
    let zombie = crate::actors::Actor {
        kind: 3, // Zombie (HP 20)
        young: 0,
        rest: 0,
        pos: [60.5, 10., 57.5],
        health: 20,
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    };
    w.actors.push(zombie);
    w.player = [60.5, 10., 59.5, 0., 0.];
    w.bag.slots[0] = Stack { id: 111, count: 1, wear: 251 }; // Iron Sword (damage 6)
    w.bag.hotbar = 0;
    w.sync_bag();
    let z0 = w.actors[0].pos[2];
    let msg_norm = w.strike_ex(0, None, false).unwrap();
    assert_eq!(w.actors[0].health, 14); // 20 - 6
    assert!(w.actors[0].pos[2] < z0 - 0.3, "expected knockback away from player");
    assert!(w.actors[0].vy > 2.0);
    let z1 = w.actors[0].pos[2];
    let msg_crit = w.strike_ex(0, None, true).unwrap();
    assert_eq!(w.actors[0].health, 5); // 14 - 9 (ceil(6 * 1.5) = 9)
    assert!(msg_crit.contains("CRITICAL"), "got {}", msg_crit);
    assert!(w.actors[0].pos[2] < z1 - 0.3, "expected critical knockback");
    let _ = msg_norm;

    // 6. Save v32 round-trip preserving Anvil block, Lava Bucket, Obsidian, Furnace bucket remainder & XP
    w.bag.slots[2] = Stack { id: LAVA_BUCKET, count: 1, wear: 0 };
    w.sync_bag();
    let path = dir.join("forge-v32.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.get(60, 10, 58), ANVIL_BLOCK);
    assert_eq!(reopened.get(57, 10, 55), 56);
    assert_eq!(reopened.bag.slots[2].id, LAVA_BUCKET);
    assert_eq!(reopened.gear.xp, w.gear.xp);
    assert_eq!(reopened.container_slots(fi).unwrap()[1].id, 32);

    println!("V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS");
    Ok(())
}
