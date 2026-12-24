//! BrickRust 0.40: Brewing Stand (block 133 / item 239) and timed Status Effects
//! (Swiftness, Regeneration, Fire Resistance, Strength) persisted in BRKEFX01 (save v34).
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    world::World,
};
use std::{io, path::Path};

pub const BREW_BLOCK: u8 = 133;
pub const ITEM_BREW_STAND: u16 = 239;
pub const POTION_SPEED: u16 = 243;
pub const POTION_REGEN: u16 = 244;
pub const POTION_FIRE_RES: u16 = 245;
pub const POTION_STRENGTH: u16 = 246;

pub const BYTES: usize = 8 + 16; // 24 bytes (BRKEFX01 + 4x f32)
const MAGIC: &[u8; 8] = b"BRKEFX01";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    pub speed: f32,
    pub regen: f32,
    pub fire_res: f32,
    pub strength: f32,
    pub regen_accum: f32,
}

impl Effects {
    pub fn validate(&self) -> Result<(), &'static str> {
        for v in [self.speed, self.regen, self.fire_res, self.strength] {
            if !v.is_finite() || !(0.0..=600.0).contains(&v) {
                return Err("invalid status effect timer");
            }
        }
        Ok(())
    }
    pub fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        out.extend_from_slice(MAGIC);
        for v in [self.speed, self.regen, self.fire_res, self.strength] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        Ok(())
    }
    pub fn decode(data: &[u8], end: usize) -> io::Result<(Self, usize)> {
        let bad = || io::Error::other("invalid status effect record");
        let start = end.checked_sub(BYTES).ok_or_else(bad)?;
        let raw = data.get(start..end).ok_or_else(bad)?;
        if !raw.starts_with(MAGIC) {
            return Err(bad());
        }
        let f = |o: usize| f32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
        let s = Self {
            speed: f(8),
            regen: f(12),
            fire_res: f(16),
            strength: f(20),
            regen_accum: 0.,
        };
        s.validate().map_err(io::Error::other)?;
        Ok((s, start))
    }
    pub fn clear(&mut self) {
        self.speed = 0.;
        self.regen = 0.;
        self.fire_res = 0.;
        self.strength = 0.;
        self.regen_accum = 0.;
    }
    pub fn any(&self) -> bool {
        self.speed > 0. || self.regen > 0. || self.fire_res > 0. || self.strength > 0.
    }
}

pub fn recipes() -> [Recipe; 1] {
    [Recipe {
        name: "BREWING STAND",
        cost: &[(12, 3), (138, 1)],
        output: Output::Item(ITEM_BREW_STAND as u8, 1),
        bench: true,
    }]
}

pub struct BrewRecipe {
    pub name: &'static str,
    pub ingredient: u16,
    pub output: u16,
    pub duration: &'static str,
}

pub const BREWS: [BrewRecipe; 4] = [
    BrewRecipe {
        name: "SWIFTNESS POTION",
        ingredient: 75, // Carrot
        output: POTION_SPEED,
        duration: "90S +45 PCT SPEED",
    },
    BrewRecipe {
        name: "REGEN POTION",
        ingredient: 79, // Melon Slice
        output: POTION_REGEN,
        duration: "45S +1 HP / 2.5S",
    },
    BrewRecipe {
        name: "FIRE RESIST POTION",
        ingredient: 138, // Sun Shard
        output: POTION_FIRE_RES,
        duration: "120S LAVA IMMUNE",
    },
    BrewRecipe {
        name: "STRENGTH POTION",
        ingredient: 34, // Gunpowder
        output: POTION_STRENGTH,
        duration: "90S +3 MELEE DMG",
    },
];

pub fn is_potion(id: u16) -> bool {
    (POTION_SPEED..=POTION_STRENGTH).contains(&id)
}

/// Brew potion `row` (0..4): consumes 1 Glass Bottle (84) + 1 ingredient in Survival and adds the potion.
pub fn brew(w: &mut World, row: usize) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let r = BREWS.get(row).ok_or("INVALID BREW")?;
    let before = w.bag.clone();
    if !w.creative {
        if w.bag.total(84) < 1 {
            return Err("NEED GLASS BOTTLE");
        }
        if w.bag.total(r.ingredient) < 1 {
            return Err("MISSING BREW INGREDIENT");
        }
        if w.bag.take(84, 1).is_err() || w.bag.take(r.ingredient, 1).is_err() {
            w.bag = before;
            return Err("MISSING BREW INGREDIENT");
        }
    }
    if w.bag
        .add(Stack {
            id: r.output,
            count: 1,
            wear: 0,
        })
        .is_err()
        || w.bag.validate().is_err()
    {
        w.bag = before;
        return Err("BAG FULL");
    }
    w.sync_bag();
    w.dirty = true;
    Ok(r.name)
}

/// Drink the active hotbar potion: activates timed Status Effect and returns an Empty Glass Bottle (84).
pub fn drink(w: &mut World) -> Result<&'static str, &'static str> {
    if !w.bag.enabled {
        return Err("SLOTS REQUIRED");
    }
    let idx = w.bag.hotbar as usize;
    let s = w.bag.slots[idx];
    if s.count == 0 || !is_potion(s.id) {
        return Err("HOLD A POTION");
    }
    let before = w.bag.clone();
    if !w.creative {
        w.bag.slots[idx].count -= 1;
        if w.bag.slots[idx].count == 0 {
            w.bag.slots[idx] = Stack {
                id: 84,
                count: 1,
                wear: 0,
            };
        } else if w.bag
            .add(Stack {
                id: 84,
                count: 1,
                wear: 0,
            })
            .is_err()
        {
            w.bag = before;
            return Err("BAG FULL FOR BOTTLE");
        }
        if w.bag.validate().is_err() {
            w.bag = before;
            return Err("POTION DRINK FAILED");
        }
        w.sync_bag();
    }
    let msg = match s.id {
        POTION_SPEED => {
            w.effects.speed = 90.;
            "SWIFTNESS 90S"
        }
        POTION_REGEN => {
            w.effects.regen = 45.;
            "REGENERATION 45S"
        }
        POTION_FIRE_RES => {
            w.effects.fire_res = 120.;
            "FIRE RESIST 120S"
        }
        _ => {
            w.effects.strength = 90.;
            "STRENGTH 90S"
        }
    };
    w.dirty = true;
    Ok(msg)
}

/// Advance active status effect timers and apply periodic Regeneration healing.
pub fn tick_effects(w: &mut World, dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let dt = dt.min(0.25);
    if w.effects.speed > 0. {
        w.effects.speed = (w.effects.speed - dt).max(0.);
    }
    if w.effects.fire_res > 0. {
        w.effects.fire_res = (w.effects.fire_res - dt).max(0.);
    }
    if w.effects.strength > 0. {
        w.effects.strength = (w.effects.strength - dt).max(0.);
    }
    if w.effects.regen > 0. {
        w.effects.regen = (w.effects.regen - dt).max(0.);
        w.effects.regen_accum += dt;
        while w.effects.regen_accum >= 2.5 {
            w.effects.regen_accum -= 2.5;
            if !w.creative && w.health > 0 && w.health < 20 {
                w.health = (w.health + 1).min(20);
                w.dirty = true;
            }
        }
    } else {
        w.effects.regen_accum = 0.;
    }
}

pub fn speed_scale(w: &World) -> f32 {
    if w.effects.speed > 0. {
        1.45
    } else {
        1.0
    }
}

pub fn strength_bonus(w: &World) -> u8 {
    if w.effects.strength > 0. {
        3
    } else {
        0
    }
}

pub fn fire_immune(w: &World) -> bool {
    w.effects.fire_res > 0.
}

/// Paint Brewing Stand tile (426 at y=416, x=160) & 5 item icons (y=432, x=96..176).
pub fn paint(p: &mut [u8]) {
    let put = |buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]| {
        let k = 4 * ((ty + y) * 256 + tx + x);
        buf[k..k + 4].copy_from_slice(&c);
    };
    // Tile 426: Brewing Stand block texture (stone base + golden blaze rod + violet flasks)
    for y in 0..16 {
        for x in 0..16 {
            let rod = (7..=8).contains(&x) && y <= 13;
            let base = y >= 13;
            let arm = (y == 5 || y == 6) && (3..=12).contains(&x);
            let c = if rod {
                [248, 206, 62, 255]
            } else if arm {
                [214, 152, 48, 255]
            } else if base {
                [92, 96, 102, 255]
            } else {
                [62, 48, 74, 255]
            };
            put(p, 10 * 16, 416, x, y, c);
        }
    }
    // Item 239: Brewing Stand icon (y=432, x=96)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let rod = (7..=8).contains(&x) && (2..=12).contains(&y);
            let arm = (y == 5 || y == 6) && (3..=12).contains(&x);
            let base = (2..=13).contains(&x) && (12..=14).contains(&y);
            let c = if rod {
                [252, 214, 72, 255]
            } else if arm {
                [216, 148, 44, 255]
            } else if base {
                [108, 112, 118, 255]
            } else {
                [0, 0, 0, 0]
            };
            put(p, 96, 432, x as usize, y as usize, c);
        }
    }
    // Potion icons at y=432, x=112 (Speed), 128 (Regen), 144 (FireRes), 160 (Strength)
    let tints: [(usize, [u8; 3], [u8; 3]); 4] = [
        (112, [96, 212, 255], [164, 240, 255]),  // Swiftness (sky cyan)
        (128, [238, 86, 168], [255, 166, 214]),  // Regen (bright pink)
        (144, [255, 134, 34], [255, 204, 108]),  // Fire Resist (amber orange)
        (160, [186, 42, 46], [242, 92, 96]),     // Strength (crimson red)
    ];
    for (ox, body_col, hi_col) in tints {
        for y in 0..16i32 {
            for x in 0..16i32 {
                let cork = (6..=9).contains(&x) && (2..=3).contains(&y);
                let neck = (6..=9).contains(&x) && (4..=6).contains(&y);
                let flask = (4..=11).contains(&x) && (7..=13).contains(&y)
                    && !((x == 4 || x == 11) && (y == 7 || y == 13));
                let rim = flask && (x == 4 || x == 11 || y == 13 || y == 7);
                let c = if cork {
                    [156, 112, 66, 255]
                } else if neck {
                    [198, 224, 238, 255]
                } else if rim {
                    [184, 214, 232, 255]
                } else if flask {
                    if x <= 6 && y <= 10 {
                        [hi_col[0], hi_col[1], hi_col[2], 255]
                    } else {
                        [body_col[0], body_col[1], body_col[2], 255]
                    }
                } else {
                    [0, 0, 0, 0]
                };
                put(p, ox, 432, x as usize, y as usize, c);
            }
        }
    }
}

/// Comprehensive ARM64 Brewing Stand & Status Effects contract test.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 60.5, 0., 0.];
    w.set(61, 10, 60, 9); // Workbench
    w.bag.slots.fill(Stack::default());
    for (id, count) in [(12, 4), (138, 4), (84, 5), (75, 2), (79, 2), (34, 2)] {
        w.bag.add(Stack { id, count, wear: 0 }).unwrap();
    }
    w.sync_bag();

    // 1. Craft & place Brewing Stand (133)
    let rec = crate::content::RECIPES
        .iter()
        .position(|r| r.name == "BREWING STAND")
        .expect("BREWING STAND recipe missing");
    assert!(crate::content::CRAFT_BOOK.contains(&rec));
    w.craft(rec).unwrap();
    assert_eq!(w.bag.total(ITEM_BREW_STAND), 1);
    let slot_idx = w.bag.slots.iter().position(|s| s.id == ITEM_BREW_STAND).unwrap();
    w.bag.hotbar = slot_idx as u8;
    w.sync_bag();
    w.place([60, 10, 58]).unwrap();
    assert_eq!(w.get(60, 10, 58), BREW_BLOCK);

    // 2. Brew all 4 potions atomically
    for row in 0..4 {
        brew(&mut w, row).unwrap();
    }
    assert_eq!(w.bag.total(POTION_SPEED), 1);
    assert_eq!(w.bag.total(POTION_REGEN), 1);
    assert_eq!(w.bag.total(POTION_FIRE_RES), 1);
    assert_eq!(w.bag.total(POTION_STRENGTH), 1);
    assert_eq!(w.bag.total(84), 1); // 5 - 4 = 1 empty bottle left

    // 3. Drink each potion -> activates timer & returns empty glass bottle
    for pid in [POTION_SPEED, POTION_REGEN, POTION_FIRE_RES, POTION_STRENGTH] {
        let s = w.bag.slots.iter().position(|x| x.id == pid).unwrap();
        if s >= 9 {
            w.bag.slots.swap(0, s);
            w.bag.hotbar = 0;
        } else {
            w.bag.hotbar = s as u8;
        }
        w.sync_bag();
        drink(&mut w).unwrap();
    }
    assert_eq!(w.bag.total(84), 5); // All 4 glass bottles returned!
    assert!(speed_scale(&w) > 1.4);
    assert!(fire_immune(&w));
    assert_eq!(strength_bonus(&w), 3);

    // 4. Verify Regeneration heals HP over time + Strength boosts melee damage
    w.health = 14;
    for _ in 0..101 {
        tick_effects(&mut w, 0.05); // 5.05 seconds -> +2 HP (avoids 0.05f32 rounding under 5.0)
    }
    assert_eq!(w.health, 16);
    let zombie = crate::actors::Actor {
        kind: 3,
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
    w.bag.slots[0] = Stack { id: 122, count: 1, wear: 1562 }; // Diamond Sword (8) + Strength (+3) = 11
    w.bag.hotbar = 0;
    w.sync_bag();
    w.strike_ex(0, None, false).unwrap();
    assert_eq!(w.actors[0].health, 9);

    // 5. Save v34 roundtrip + BRKEFX01 corruption guard
    let path = dir.join("alchemy-v34.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.get(60, 10, 58), BREW_BLOCK);
    assert!((reopened.effects.speed - w.effects.speed).abs() < 0.001);
    assert!((reopened.effects.regen - w.effects.regen).abs() < 0.001);
    assert!((reopened.effects.fire_res - w.effects.fire_res).abs() < 0.001);
    assert!((reopened.effects.strength - w.effects.strength).abs() < 0.001);
    let mut bad = Vec::new();
    w.effects.encode(&mut bad)?;
    bad[12..16].copy_from_slice(&999.0f32.to_le_bytes());
    assert!(Effects::decode(&bad, bad.len()).is_err());

    println!("V040_BREWING_STAND_4POTIONS_SPEED_REGEN_FIRERES_STRENGTH_SAVE34_PASS");
    Ok(())
}
