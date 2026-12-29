//! BrickRust 0.39: Enchanting Table, Bookshelf Power (0..=15), persisted nested
//! item enchantments (BRKENC01), combat/mining/defense/durability effects & tooltips.
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    world::{World, X, Y, Z},
};
use std::{io, path::Path};

pub const ENCHANT_BLOCK: u8 = 123;
pub const ENCHANT_ITEM: u16 = 232;
pub const BOOKSHELF_BLOCK: u8 = 50;
pub const BYTES: usize = 8 + 42 * 2 + 4; // 96 bytes
const MAGIC: &[u8; 8] = b"BRKENC01";

// Enchantment kind IDs stored in nested slot metadata
pub const NONE: u8 = 0;
pub const SHARPNESS: u8 = 1; // Swords & Axes: +level melee damage
pub const EFFICIENCY: u8 = 2; // Picks, Axes, Shovels: faster mining
pub const PROTECTION: u8 = 3; // Armor: +level bonus defense
pub const UNBREAKING: u8 = 4; // Tools, Armor, Shield, Bow: deterministic wear saving
pub const LOOTING: u8 = 5;    // Swords, Trident, Mace: +level bonus mob drops
pub const SILK_TOUCH: u8 = 6; // Picks & Shovels: mine ores/stone/grass/gravel intact
pub const FORTUNE: u8 = 7;    // Picks & Shovels: bonus ore/flint drops

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Enchant {
    pub kind: u8,
    pub level: u8,
}

impl Enchant {
    pub fn is_some(self) -> bool {
        self.kind != NONE && (1..=3).contains(&self.level)
    }
    pub fn valid(self) -> bool {
        (self.kind == NONE && self.level == 0)
            || ((1..=7).contains(&self.kind) && (1..=3).contains(&self.level))
    }
    pub fn label(self) -> String {
        if !self.is_some() {
            return String::new();
        }
        let name = match self.kind {
            SHARPNESS => "SHARPNESS",
            EFFICIENCY => "EFFICIENCY",
            PROTECTION => "PROTECTION",
            UNBREAKING => "UNBREAKING",
            LOOTING => "LOOTING",
            SILK_TOUCH => "SILK TOUCH",
            FORTUNE => "FORTUNE",
            _ => "ENCHANT",
        };
        let rom = match self.level {
            1 => "I",
            2 => "II",
            _ => "III",
        };
        format!("{} {}", name, rom)
    }
}

/// Nested per-slot enchantment metadata for 36 bag slots + 1 cursor + 5 worn gear slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enchants {
    pub slots: [Enchant; 36],
    pub cursor: Enchant,
    pub worn: [Enchant; 5],
    pub counter: u32,
}

impl Default for Enchants {
    fn default() -> Self {
        Self {
            slots: [Enchant::default(); 36],
            cursor: Enchant::default(),
            worn: [Enchant::default(); 5],
            counter: 0,
        }
    }
}

impl Enchants {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.cursor.valid()
            || !self.slots.iter().all(|e| e.valid())
            || !self.worn.iter().all(|e| e.valid())
        {
            return Err("invalid enchantment metadata");
        }
        Ok(())
    }
    pub fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        out.extend_from_slice(MAGIC);
        for e in self
            .slots
            .iter()
            .chain(std::iter::once(&self.cursor))
            .chain(self.worn.iter())
        {
            out.push(e.kind);
            out.push(e.level);
        }
        out.extend_from_slice(&self.counter.to_le_bytes());
        Ok(())
    }
    pub fn decode(data: &[u8], end: usize) -> io::Result<(Self, usize)> {
        let bad = || io::Error::other("invalid enchantment record");
        let start = end.checked_sub(BYTES).ok_or_else(bad)?;
        let raw = data.get(start..end).ok_or_else(bad)?;
        if !raw.starts_with(MAGIC) {
            return Err(bad());
        }
        let mut s = Self::default();
        let mut pos = 8;
        for e in s
            .slots
            .iter_mut()
            .chain(std::iter::once(&mut s.cursor))
            .chain(s.worn.iter_mut())
        {
            *e = Enchant {
                kind: raw[pos],
                level: raw[pos + 1],
            };
            pos += 2;
        }
        s.counter = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap());
        s.validate().map_err(io::Error::other)?;
        Ok((s, start))
    }
    /// Deterministic durability saving for Unbreaking I (25%), II (40%), III (55%).
    pub fn should_skip_wear(&mut self, e: Enchant) -> bool {
        if e.kind != UNBREAKING || e.level == 0 {
            return false;
        }
        self.counter = self.counter.wrapping_add(1);
        let pct = match e.level {
            1 => 25,
            2 => 40,
            _ => 55,
        };
        (self.counter.wrapping_mul(37) % 100) < pct
    }
}

pub fn recipes() -> [Recipe; 1] {
    [Recipe {
        name: "ENCHANT TABLE",
        cost: &[(56, 4), (86, 2), (65, 1)],
        output: Output::Item(ENCHANT_ITEM, 1),
        bench: true,
    }]
}

/// Count valid Bookshelves (50) in the classic 5x5 ring (radius 2, y and y+1) with an open air gap.
pub fn bookshelf_power(w: &World, table: [i32; 3]) -> u8 {
    let [tx, ty, tz] = table;
    let mut count = 0u8;
    for dy in 0..=1 {
        let y = ty + dy;
        if y < 1 || y >= Y {
            continue;
        }
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                if dx.abs().max(dz.abs()) != 2 {
                    continue;
                }
                let bx = tx + dx;
                let bz = tz + dz;
                if !World::inside(bx, y, bz) || w.get(bx, y, bz) != BOOKSHELF_BLOCK {
                    continue;
                }
                // Check air gap between table and shelf (one step inward along each non-zero axis)
                let gx = tx + dx.signum();
                let gz = tz + dz.signum();
                if w.get(gx, y, gz) == 0 {
                    count = count.saturating_add(1);
                    if count >= 15 {
                        return 15;
                    }
                }
            }
        }
    }
    count
}

/// Find nearest Enchanting Table (123) within 6 blocks of the player.
pub fn nearest_table(w: &World) -> Option<[i32; 3]> {
    let [px, py, pz] = [
        w.player[0].floor() as i32,
        w.player[1].floor() as i32,
        w.player[2].floor() as i32,
    ];
    let mut best: Option<([i32; 3], i32)> = None;
    for yy in (py - 3).max(1)..=(py + 4).min(Y - 1) {
        for zz in (pz - 6).max(0)..=(pz + 6).min(Z - 1) {
            for xx in (px - 6).max(0)..=(px + 6).min(X - 1) {
                if w.get(xx, yy, zz) == ENCHANT_BLOCK {
                    let d2 = (xx - px).pow(2) + (yy - py).pow(2) + (zz - pz).pow(2);
                    if best.is_none_or(|(_, bd)| d2 < bd) {
                        best = Some(([xx, yy, zz], d2));
                    }
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Primary enchantment kind offered for a given tool/weapon/armor item ID.
pub fn primary_kind(id: u16) -> Option<u8> {
    if let Some(t) = crate::frontier::legacy(id).or_else(|| crate::tools::get(id)) {
        return Some(match t.kind {
            crate::tools::Kind::Sword => SHARPNESS,
            crate::tools::Kind::Pick | crate::tools::Kind::Axe | crate::tools::Kind::Shovel => {
                EFFICIENCY
            }
            crate::tools::Kind::Hoe => UNBREAKING,
        });
    }
    match id {
        141..=152 => Some(PROTECTION), // Armor pieces
        153 | 154 | 196 | 259 | 268 => Some(UNBREAKING), // Shield, Bow, Shears, Rod, Crossbow
        _ => None,
    }
}

/// Cost `(xp, gems, min_shelves)` for tier 1..=3.
pub fn tier_req(tier: u8) -> (u32, u16, u8) {
    match tier {
        1 => (1, 1, 0),
        2 => (3, 2, 5),
        _ => (5, 3, 12),
    }
}

/// Apply an enchantment (tier 1..=3) to the active hotbar item at `table`.
/// Passing `unbreaking = true` applies Unbreaking I..III instead of the primary enchantment.
pub fn apply(w: &mut World, table: [i32; 3], tier: u8, unbreaking: bool) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    if !(1..=3).contains(&tier) {
        return Err("INVALID ENCHANT TIER");
    }
    let idx = w.bag.hotbar as usize;
    let s = w.bag.slots[idx];
    if s.count != 1 {
        return Err("HOLD ONE TOOL OR ARMOR");
    }
    let base_kind = primary_kind(s.id).ok_or("ITEM CANNOT BE ENCHANTED")?;
    let kind = if unbreaking { UNBREAKING } else { base_kind };
    let power = bookshelf_power(w, table);
    let (xp_cost, gem_cost, min_shelves) = tier_req(tier);
    if !w.creative && power < min_shelves {
        return Err("NEED MORE BOOKSHELVES");
    }
    let cur = w.enchants.slots[idx];
    if cur.kind == kind && cur.level >= tier {
        return Err("ALREADY AT OR ABOVE TIER");
    }
    let before_bag = w.bag.clone();
    let before_xp = w.gear.xp;
    if !w.creative {
        if w.gear.xp < xp_cost {
            return Err("NOT ENOUGH XP");
        }
        if w.bag.total(86) < gem_cost {
            return Err("NEED DIAMONDS TO ENCHANT");
        }
        if w.bag.take(86, gem_cost).is_err() {
            w.bag = before_bag;
            return Err("NEED DIAMONDS TO ENCHANT");
        }
        w.gear.xp -= xp_cost;
    }
    w.enchants.slots[idx] = Enchant { kind, level: tier };
    if w.bag.validate().is_err() {
        w.bag = before_bag;
        w.gear.xp = before_xp;
        w.enchants.slots[idx] = cur;
        return Err("ENCHANT FAILED");
    }
    w.sync_bag();
    w.dirty = true;
    Ok(match kind {
        SHARPNESS => "ENCHANTED SHARPNESS",
        EFFICIENCY => "ENCHANTED EFFICIENCY",
        PROTECTION => "ENCHANTED PROTECTION",
        _ => "ENCHANTED UNBREAKING",
    })
}

/// Remove enchantment from the active hotbar item and refund XP (1..=3).
pub fn disenchant(w: &mut World) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let idx = w.bag.hotbar as usize;
    let cur = w.enchants.slots[idx];
    if !cur.is_some() || w.bag.slots[idx].count == 0 {
        return Err("NO ENCHANTMENT ON ITEM");
    }
    w.enchants.slots[idx] = Enchant::default();
    if !w.creative {
        w.gear.earn(cur.level as u32);
    }
    w.dirty = true;
    Ok("DISENCHANTED - XP REFUNDED")
}

/// Return active hotbar enchantment (cleared automatically if slot empty).
pub fn active_enchant(w: &World) -> Enchant {
    if !w.bag.enabled {
        return Enchant::default();
    }
    let idx = w.bag.hotbar as usize;
    if w.bag.slots[idx].count == 0 {
        Enchant::default()
    } else {
        w.enchants.slots[idx]
    }
}

/// Melee damage bonus from Sharpness on the active hotbar item.
pub fn melee_bonus(w: &World) -> u8 {
    let e = active_enchant(w);
    if e.kind == SHARPNESS {
        e.level
    } else {
        0
    }
}

/// Bonus mob loot count from Looting I..III on the active hotbar item.
pub fn looting_level(w: &World) -> u16 {
    let e = active_enchant(w);
    if e.kind == LOOTING {
        e.level as u16
    } else {
        0
    }
}

/// True if the active hotbar tool has Silk Touch.
pub fn has_silk_touch(w: &World) -> bool {
    active_enchant(w).kind == SILK_TOUCH
}

/// Fortune tier (0..=3) on the active hotbar tool.
pub fn fortune_level(w: &World) -> u16 {
    let e = active_enchant(w);
    if e.kind == FORTUNE {
        e.level as u16
    } else {
        0
    }
}

/// Mining seconds adjusted by Efficiency I (1.3x), II (1.6x), III (2.0x).
pub fn mining_time(w: &World, base_seconds: f32) -> f32 {
    let e = active_enchant(w);
    if e.kind != EFFICIENCY || !base_seconds.is_finite() {
        return base_seconds;
    }
    let div = match e.level {
        1 => 1.3,
        2 => 1.6,
        _ => 2.0,
    };
    (base_seconds / div).max(0.05)
}

/// Extra defense points from Protection across all 4 worn armor pieces (capped so total <= 22).
pub fn armor_bonus(w: &World) -> u8 {
    w.gear.worn[..4]
        .iter()
        .enumerate()
        .filter(|(_, s)| s.count > 0)
        .map(|(i, _)| {
            let e = w.enchants.worn[i];
            if e.kind == PROTECTION {
                e.level
            } else {
                0
            }
        })
        .sum::<u8>()
        .min(10)
}

/// Paint atlas textures for v0.39:
/// - Block tile 394 (y=384, x=160): Enchanting Table side (obsidian + crimson cloth + diamond corners)
/// - Block tile 395 (y=384, x=176): Enchanting Table top (crimson cloth + gold rune trim + obsidian rim)
/// - Item 232 (y=400, x=160): Enchanting Table icon
pub fn paint(p: &mut [u8]) {
    // Tile 394: Enchanting Table side (x=160..176, y=384..400)
    for y in 0..16usize {
        for x in 0..16usize {
            let k = 4 * ((384 + y) * 256 + 160 + x);
            let c = if y < 4 {
                // Crimson velvet cloth trim with gold stitching
                if y == 3 && x % 2 == 0 {
                    [236, 198, 74, 255]
                } else {
                    [154, 26, 48, 255]
                }
            } else if y == 4 && (x <= 2 || x >= 13) {
                [88, 232, 238, 255] // Diamond corner studs
            } else {
                let n = ((x * 13 + y * 7) % 5) as u8 * 4;
                [26 + n / 2, 18 + n / 2, 42 + n, 255] // Deep obsidian base
            };
            p[k..k + 4].copy_from_slice(&c);
        }
    }
    // Tile 395: Enchanting Table top (x=176..192, y=384..400)
    for y in 0..16usize {
        for x in 0..16usize {
            let k = 4 * ((384 + y) * 256 + 176 + x);
            let rim = x <= 1 || x >= 14 || y <= 1 || y >= 14;
            let corner = (x <= 2 || x >= 13) && (y <= 2 || y >= 13);
            let book = (5..=10).contains(&x) && (5..=10).contains(&y);
            let gold = x == 2 || x == 13 || y == 2 || y == 13;
            let c = if corner {
                [88, 232, 238, 255]
            } else if rim {
                [28, 20, 44, 255]
            } else if gold {
                [238, 196, 72, 255]
            } else if book {
                if x == 7 || x == 8 {
                    [244, 236, 206, 255]
                } else {
                    [114, 52, 178, 255]
                }
            } else {
                [164, 28, 52, 255]
            };
            p[k..k + 4].copy_from_slice(&c);
        }
    }
    // Item 232: Enchanting Table icon (x=160..176, y=400..416)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let k = 4 * ((400 + y as usize) * 256 + 160 + x as usize);
            let book = (2..=5).contains(&y) && (4..=11).contains(&x);
            let cloth = (6..=8).contains(&y) && (2..=13).contains(&x);
            let base = (9..=14).contains(&y) && (2..=13).contains(&x);
            let c = if book {
                if x == 7 || x == 8 {
                    [245, 236, 202, 255]
                } else {
                    [168, 72, 240, 255]
                }
            } else if cloth {
                if y == 8 && (x == 3 || x == 12) {
                    [88, 232, 238, 255]
                } else {
                    [172, 32, 56, 255]
                }
            } else if base {
                let hi = x == 2 || x == 13 || y == 14;
                if hi {
                    [22, 16, 36, 255]
                } else {
                    [44, 30, 68, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            p[k..k + 4].copy_from_slice(&c);
        }
    }
}

/// Visual demo for v0.39 screenshots: Enchanting Table surrounded by 15 Bookshelves & enchanted Diamond gear.
pub fn demo() -> World {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.gear.xp = 30;
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = Stack {
        id: 122, // Diamond Sword
        count: 1,
        wear: 1562,
    };
    w.bag.slots[1] = Stack {
        id: 120, // Diamond Pickaxe
        count: 1,
        wear: 1562,
    };
    w.bag.slots[2] = Stack {
        id: 150, // Gem Vest
        count: 1,
        wear: crate::registry::initial_wear(150),
    };
    w.bag.slots[3] = Stack {
        id: ENCHANT_ITEM,
        count: 1,
        wear: 0,
    };
    w.bag.slots[4] = Stack {
        id: 86, // Diamonds
        count: 12,
        wear: 0,
    };
    w.bag.slots[5] = Stack {
        id: 50, // Bookshelves
        count: 16,
        wear: 0,
    };
    w.bag.hotbar = 0;
    w.enchants.slots[0] = Enchant {
        kind: SHARPNESS,
        level: 3,
    };
    w.enchants.slots[1] = Enchant {
        kind: EFFICIENCY,
        level: 3,
    };
    w.sync_bag();
    // Place Enchanting Table at (60, 10, 57) surrounded by 15 Bookshelves in a 5x5 open ring
    w.set(60, 10, 57, ENCHANT_BLOCK);
    let ring = [
        (58, 55), (59, 55), (60, 55), (61, 55), (62, 55),
        (58, 56), (62, 56), (58, 57), (62, 57),
        (58, 58), (62, 58),
    ];
    for &(bx, bz) in &ring {
        w.set(bx, 10, bz, BOOKSHELF_BLOCK);
    }
    for &(bx, bz) in &ring[..4] {
        w.set(bx, 11, bz, BOOKSHELF_BLOCK);
    }
    w.actors.clear();
    w.player = [60.5, 10., 60.5, 0., -0.22];
    w.game_time = 115.0;
    w
}

/// Comprehensive ARM64 unit + persistence contract suite for BrickRust 0.39.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;

    // 1. Craft Enchanting Table (4 Obsidian + 2 Diamonds + 1 Book) in Survival & place it
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 60.5, 0., 0.];
    w.set(61, 10, 60, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    w.bag.add(Stack { id: 56, count: 4, wear: 0 }).unwrap();
    w.bag.add(Stack { id: 86, count: 16, wear: 0 }).unwrap();
    w.bag.add(Stack { id: 65, count: 1, wear: 0 }).unwrap();
    w.sync_bag();
    let rec = crate::content::RECIPES
        .iter()
        .position(|r| r.name == "ENCHANT TABLE")
        .expect("ENCHANT TABLE recipe missing");
    assert!(crate::content::CRAFT_BOOK.contains(&rec));
    w.craft(rec).unwrap();
    assert_eq!(w.bag.total(ENCHANT_ITEM), 1);
    let slot_idx = w.bag.slots.iter().position(|s| s.id == ENCHANT_ITEM).unwrap();
    w.bag.hotbar = slot_idx as u8;
    w.sync_bag();
    w.place([60, 10, 57]).unwrap();
    assert_eq!(w.get(60, 10, 57), ENCHANT_BLOCK);
    assert_eq!(nearest_table(&w), Some([60, 10, 57]));

    // 2. Bookshelf power scaling: 0 shelves -> Tier 1 OK, Tier 2/3 blocked; obstructed shelf ignored; 15 shelves -> Tier 3 OK
    assert_eq!(bookshelf_power(&w, [60, 10, 57]), 0);
    w.bag.slots[0] = Stack { id: 122, count: 1, wear: 1562 }; // Diamond Sword
    w.bag.slots[10] = Stack { id: 86, count: 24, wear: 0 }; // Diamonds for enchanting
    w.bag.hotbar = 0;
    w.gear.xp = 30;
    w.sync_bag();
    assert!(apply(&mut w, [60, 10, 57], 2, false).is_err());
    assert!(apply(&mut w, [60, 10, 57], 3, false).is_err());
    // Place 5 shelves, obstruct 1 with dirt -> power = 4 -> Tier 2 still blocked!
    for &(bx, bz) in &[(58, 55), (59, 55), (60, 55), (61, 55), (62, 55)] {
        w.set(bx, 10, bz, BOOKSHELF_BLOCK);
    }
    w.set(60, 10, 56, 2); // Obstruction in air gap!
    assert_eq!(bookshelf_power(&w, [60, 10, 57]), 4);
    assert!(apply(&mut w, [60, 10, 57], 2, false).is_err());
    w.set(60, 10, 56, 0); // Clear gap -> power = 5 -> Tier 2 OK!
    assert_eq!(bookshelf_power(&w, [60, 10, 57]), 5);
    assert_eq!(apply(&mut w, [60, 10, 57], 2, false).unwrap(), "ENCHANTED SHARPNESS");
    assert_eq!(w.enchants.slots[0], Enchant { kind: SHARPNESS, level: 2 });
    assert_eq!(w.enchants.slots[0].label(), "SHARPNESS II");
    assert_eq!(w.gear.xp, 27);
    // Add 10 more shelves -> power capped at 15 -> Tier 3 Sharpness OK!
    for &(bx, bz) in &[(58, 56), (62, 56), (58, 57), (62, 57), (58, 58), (62, 58)] {
        w.set(bx, 10, bz, BOOKSHELF_BLOCK);
    }
    for &(bx, bz) in &[(58, 55), (59, 55), (60, 55), (61, 55), (62, 55)] {
        w.set(bx, 11, bz, BOOKSHELF_BLOCK);
    }
    assert_eq!(bookshelf_power(&w, [60, 10, 57]), 15);
    assert_eq!(apply(&mut w, [60, 10, 57], 3, false).unwrap(), "ENCHANTED SHARPNESS");
    assert_eq!(w.enchants.slots[0], Enchant { kind: SHARPNESS, level: 3 });
    assert_eq!(melee_bonus(&w), 3);

    // 3. Verify Sharpness III increases melee damage on Zombie (Diamond Sword base 8 + 3 = 11)
    let zombie = crate::actors::Actor {
        kind: 3,
        young: 0,
        rest: 0,
        pos: [60.5, 10., 58.5],
        health: 20,
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    };
    w.actors.push(zombie);
    w.strike_ex(0, None, false).unwrap();
    assert_eq!(w.actors[0].health, 9); // 20 - (8 + 3) = 9!

    // 4. Verify Efficiency III speeds up Diamond Pickaxe mining time by 2.0x
    w.bag.slots[1] = Stack { id: 120, count: 1, wear: 1562 };
    w.bag.hotbar = 1;
    w.sync_bag();
    let plain_time = w.mining_seconds(3).unwrap();
    apply(&mut w, [60, 10, 57], 3, false).unwrap();
    assert_eq!(w.enchants.slots[1], Enchant { kind: EFFICIENCY, level: 3 });
    let fast_time = w.mining_seconds(3).unwrap();
    assert!(fast_time < plain_time * 0.6, "plain={} fast={}", plain_time, fast_time);

    // 5. Verify Protection III travels when equipping armor and reduces damage in defend()
    w.bag.slots[2] = crate::gear::full(146); // Iron Vest (6 armor)
    w.bag.hotbar = 2;
    w.sync_bag();
    apply(&mut w, [60, 10, 57], 3, false).unwrap();
    assert_eq!(w.enchants.slots[2], Enchant { kind: PROTECTION, level: 3 });
    w.equip(2).unwrap();
    assert_eq!(w.enchants.slots[2], Enchant::default());
    assert_eq!(w.enchants.worn[1], Enchant { kind: PROTECTION, level: 3 });
    assert_eq!(armor_bonus(&w), 3);
    w.health = 20;
    w.defend(10, [60.5, 10., 63.5]);
    // Base Iron Vest armor 6 + Protection III (3) = 9 -> (10*(25-9)+12)/25 = 6 damage (vs 8 without Protection!)
    assert_eq!(w.health, 14);

    // 6. Verify Unbreaking III saves durability deterministically + Disenchant refunds XP
    w.bag.slots[3] = Stack { id: 110, count: 1, wear: 200 }; // Iron Pick
    w.bag.hotbar = 3;
    w.sync_bag();
    apply(&mut w, [60, 10, 57], 3, true).unwrap();
    assert_eq!(w.enchants.slots[3], Enchant { kind: UNBREAKING, level: 3 });
    for _ in 0..20 {
        crate::tools::spend_slot(&mut w, 1);
    }
    assert!(w.bag.slots[3].wear > 180, "expected Unbreaking III to save wear, got {}", w.bag.slots[3].wear);
    let xp_before_dis = w.gear.xp;
    disenchant(&mut w).unwrap();
    assert_eq!(w.enchants.slots[3], Enchant::default());
    assert_eq!(w.gear.xp, xp_before_dis + 3);

    // 7. Save v33 roundtrip & corruption check preserving Enchanting Table, Bookshelves, and all 42 enchant slots
    let path = dir.join("enchant-v33.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.get(60, 10, 57), ENCHANT_BLOCK);
    assert_eq!(reopened.enchants, w.enchants);
    assert_eq!(reopened.enchants.slots[0], Enchant { kind: SHARPNESS, level: 3 });
    assert_eq!(reopened.enchants.slots[1], Enchant { kind: EFFICIENCY, level: 3 });
    assert_eq!(reopened.enchants.worn[1], Enchant { kind: PROTECTION, level: 3 });
    // Corrupt BRKENC01 record rejected cleanly
    let mut raw = Vec::new();
    w.enchants.encode(&mut raw)?;
    raw[8] = 99;
    assert!(Enchants::decode(&raw, raw.len()).is_err());

    println!("V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS");
    Ok(())
}
