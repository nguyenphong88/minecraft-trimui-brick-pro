//! Source-backed survival production slice; native RNG is not the Bedrock RNG.
use crate::{bag::Stack, world::World};
pub const STATE_BYTES: usize = 16;
#[derive(Clone, Debug, PartialEq)]
pub struct FoodState {
    pub rng: u32,
    pub remaining: f32,
}
impl Default for FoodState {
    fn default() -> Self {
        Self {
            rng: 0x4040a53,
            remaining: 0.,
        }
    }
}
impl FoodState {
    pub fn roll(&mut self, range: u32) -> u32 {
        let mut x = if self.rng == 0 { 0x4040a53 } else { self.rng };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x % range
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        if !self.remaining.is_finite() || !(0. ..=30.).contains(&self.remaining) {
            return Err("FOOD EFFECT RANGE");
        }
        let mut b = b"BRKFOOD1".to_vec();
        b.extend_from_slice(&self.rng.to_le_bytes());
        b.extend_from_slice(&self.remaining.to_le_bytes());
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() != STATE_BYTES || &b[..8] != b"BRKFOOD1" {
            return Err("FOOD EFFECT HEADER");
        }
        let s = Self {
            rng: u32::from_le_bytes(b[8..12].try_into().unwrap()),
            remaining: f32::from_le_bytes(b[12..16].try_into().unwrap()),
        };
        s.encode()?;
        Ok(s)
    }
}
pub const ITEMS: &[(u16, &str, &str, &str)] = &[
    (92, "charcoal", "CHARCOAL", "minecraft:charcoal"),
    (93, "raw_chicken", "RAW CHICKEN", "minecraft:chicken"),
    (
        94,
        "cooked_chicken",
        "COOKED CHICKEN",
        "minecraft:cooked_chicken",
    ),
    (95, "raw_mutton", "RAW MUTTON", "minecraft:muttonRaw"),
    (
        96,
        "cooked_mutton",
        "COOKED MUTTON",
        "minecraft:muttonCooked",
    ),
    (97, "cooked_beef", "COOKED BEEF", "minecraft:cooked_beef"),
    (98, "rotten_flesh", "ROTTEN FLESH", "minecraft:rotten_flesh"),
    (99, "feather", "FEATHER", "minecraft:feather"),
];
pub fn name(id: u16) -> Option<&'static str> {
    ITEMS.iter().find(|v| v.0 == id).map(|v| v.2)
}
pub fn reference_key(id: u16) -> Option<&'static str> {
    ITEMS.iter().find(|v| v.0 == id).map(|v| v.3)
}
pub fn sprite(id: u16) -> Option<[f32; 2]> {
    if (92..=99).contains(&id) {
        Some([
            ((id as usize % 16) * 16) as f32,
            (128 + (id as usize / 16) * 16) as f32,
        ])
    } else {
        None
    }
}
/// Bedrock wooden slabs differ from Java; deliberately not enabled without pinned evidence.
pub fn fuel_ticks(id: u16) -> Option<u16> {
    Some(match id {
        14 | 92 => 1600,
        55 => 16000,
        230 => 20000,
        5 | 8 | 9 | 16 | 50 => 300,
        15 | 24 | 29 | 58 | 59 | 247 => 100,
        90 | 240 => 200,
        _ => return None,
    })
}
pub fn food(id: u16) -> Option<(u8, f32)> {
    crate::production_food_data::FOOD
        .iter()
        .find(|p| p.0 == id)
        .map(|p| (p.1, p.2))
}
impl World {
    pub fn food_side_effect(&mut self, id: u16) {
        let Some(profile) = crate::production_food_data::FOOD.iter().find(|p| p.0 == id) else {
            return;
        };
        let chance = profile.3;
        if chance == 0 {
            return;
        }
        if self.food_state.roll(100) < chance as u32 {
            self.food_state.remaining = profile.4;
            println!("FOOD_HUNGER_EFFECT seconds={} item={}", profile.4, id);
        }
        self.dirty = true;
    }
    pub fn tick_food_effect(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. || self.food_state.remaining <= 0. {
            return;
        }
        let used = dt.min(0.5).min(self.food_state.remaining);
        self.food_state.remaining = (self.food_state.remaining - used).max(0.);
        if !self.creative {
            self.hunger.exhaust(used * 0.1);
        }
        self.dirty = true;
    }
    pub fn species_loot(&mut self, kind: u8, pos: [f32; 3]) -> Result<(), &'static str> {
        let mut drops = Vec::new();
        let mut add = |id, count| {
            if count > 0 {
                drops.push(Stack { id, count, wear: 0 });
            }
        };
        match kind {
            4 => {
                add(29, 1);
                add(95, 1 + self.food_state.roll(2) as u16);
            }
            6 => {
                add(93, 1);
                add(99, self.food_state.roll(3) as u16);
            }
            3 => {
                add(98, self.food_state.roll(3) as u16);
                if self.food_state.roll(1000) < 25 {
                    let id = [37, 75, 76][self.food_state.roll(3) as usize];
                    add(id, 1);
                }
            }
            _ => return Ok(()),
        }
        for s in drops {
            self.life
                .spawn(s, pos, [0., 2., 0.], 0.5, crate::world_life::LOOT_LIMIT)?;
        }
        Ok(())
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::{containers::Furnace, world::World};
    for &(id, _, _, key) in ITEMS {
        let d = crate::registry::item(id).unwrap();
        assert_eq!(d.stack_limit, 64);
        assert!(key.starts_with("minecraft:"));
    }
    for (fuel, ticks) in [(92, 1600), (55, 16000), (8, 300), (15, 100), (90, 200)] {
        let mut f = Furnace::default();
        f.input = Stack {
            id: 93,
            count: 1,
            wear: 0,
        };
        f.fuel = Stack {
            id: fuel,
            count: 1,
            wear: crate::registry::initial_wear(fuel),
        };
        f.tick().unwrap();
        assert_eq!(f.burn, ticks - 1);
        f.validate().unwrap();
        for _ in 1..200 {
            f.tick().unwrap();
        }
        if ticks >= 200 {
            assert_eq!(f.output.id, 94);
            assert_eq!(f.output.count, 1);
        } else {
            assert_eq!(f.output.count, 0);
        }
    }
    let mut f = Furnace::default();
    f.input = Stack {
        id: 5,
        count: 2,
        wear: 0,
    };
    f.fuel = Stack {
        id: 8,
        count: 2,
        wear: 0,
    };
    for _ in 0..400 {
        f.tick().unwrap();
    }
    assert_eq!(
        f.output,
        Stack {
            id: 92,
            count: 2,
            wear: 0
        }
    );
    let mut w = World::generate(4040);
    w.enable_life();
    w.creative = false;
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = Stack {
        id: 98,
        count: 2,
        wear: 0,
    };
    w.sync_bag();
    w.hunger.food = 10;
    w.food_state.remaining = 30.;
    w.save(&dir.join("v022-effect.bin"))?;
    let mut next = World::load(&dir.join("v022-effect.bin"))?;
    assert_eq!(next.food_state, w.food_state);
    let before = next.hunger.exhaustion;
    for _ in 0..40 {
        next.tick_food_effect(0.5);
    }
    assert!((next.hunger.exhaustion - before - 2.).abs() < 0.0001);
    assert!((next.food_state.remaining - 10.).abs() < 0.0001);
    for kind in [3, 4, 6] {
        let mut a = World::generate(4040).actors[0].clone();
        a.kind = kind;
        a.health = 1;
        a.pos = [60., 20., 60.];
        w.actors = vec![a];
        w.life.drops.clear();
        w.creative = false;
        w.food_state.rng = 12345;
        w.strike(0).unwrap();
        assert!(!w.life.drops.iter().any(|d| d.stack.id == 30));
        assert_eq!(w.actors[0].health, 0);
    }
    // Paired chest accepts new typed foods and preserves them on save/reopen.
    w = crate::v010::arena();
    w.enable_life();
    w.enable_containers().unwrap();
    w.player = [65.5, 10., 65.5, 0., 0.];
    w.place_object([60, 10, 60], 16).unwrap();
    let i = w.object_at([60, 10, 60]).unwrap();
    w.bag.slots[0] = Stack {
        id: 97,
        count: 32,
        wear: 0,
    };
    w.sync_bag();
    w.container_click(i, 27, false, true).unwrap();
    w.save(&dir.join("v022-chest.bin"))?;
    let n = World::load(&dir.join("v022-chest.bin"))?;
    assert_eq!(n.containers, w.containers);
    extended_tests(dir)?;
    println!("V022_FOOD8_FUEL14_CHARCOAL_SPECIES_LOOT_EFFECT_CODEC_CHEST_REOPEN_PASS");
    Ok(())
}

fn extended_tests(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::{container_world::Contents, content::Output};
    // Every new shaped/shapeless recipe tested through actual grid output transfer.
    for (index, cells) in [
        (39, vec![(0, 92), (3, 15)]),
        (40, (0..9).map(|i| (i, 87)).collect()),
        (41, vec![(4, 37)]),
        (42, vec![(4, 91)]),
        (43, vec![(0, 70), (3, 15), (6, 99)]),
        (44, vec![(4, 22)]),
        (45, vec![(4, 77)]),
    ] {
        let mut w = crate::v010::arena();
        w.enable_life();
        w.creative = false;
        w.player = [60.5, 10., 65.5, 0., 0.];
        if crate::content::RECIPES[index].bench {
            w.set(62, 10, 65, 9);
        }
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        for (slot, id) in cells {
            w.grid.cells[slot] = Stack {
                id,
                count: 1,
                wear: 0,
            };
        }
        assert_eq!(w.grid.recipe(w.grid_width()), Some(index));
        let output = w.grid.output(w.grid_width()).unwrap();
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(output.id), output.count);
        assert!(w.grid.cells.iter().all(|s| s.count == 0));
        w.grid.cells[0] = Stack {
            id: 3,
            count: 1,
            wear: 0,
        };
        assert!(w.grid.recipe(w.grid_width()).is_none());
        let mut q = crate::v010::arena();
        q.enable_life();
        q.creative = false;
        q.player = [60.5, 10., 65.5, 0., 0.];
        q.set(62, 10, 65, 9);
        q.bag.slots.fill(Stack::default());
        for (i, (id, count)) in crate::content::RECIPES[index].cost.iter().enumerate() {
            q.bag.slots[i] = Stack {
                id: *id as u16,
                count: *count,
                wear: 0,
            };
        }
        q.sync_bag();
        q.craft(index).unwrap();
        if let Output::Item(id, n) = crate::content::RECIPES[index].output {
            assert_eq!(q.bag.total(id as u16), n);
        }
    }
    let mut w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.bag.slots.fill(Stack {
        id: 3,
        count: 64,
        wear: 0,
    });
    w.bag.slots[0] = Stack {
        id: 92,
        count: 2,
        wear: 0,
    };
    w.bag.slots[1] = Stack {
        id: 15,
        count: 2,
        wear: 0,
    };
    w.sync_bag();
    let before = w.bag.clone();
    assert!(w.craft(39).is_err());
    assert_eq!(w.bag, before);
    // Full loot capacity must roll back death, durability and RNG together.
    w.life.drops.clear();
    for i in 0..crate::world_life::LOOT_LIMIT {
        w.life
            .spawn(
                Stack {
                    id: 4,
                    count: 1,
                    wear: 0,
                },
                [10. + (i % 16) as f32, 20., 10. + (i / 16) as f32],
                [0.; 3],
                0.5,
                crate::world_life::LOOT_LIMIT,
            )
            .unwrap();
    }
    let mut a = World::generate(4040).actors[0].clone();
    a.kind = 4;
    a.health = 1;
    a.pos = [60., 20., 60.];
    w.actors = vec![a];
    let rng = w.food_state.clone();
    let life = w.life.clone();
    assert!(w.strike(0).is_err());
    assert_eq!(w.actors[0].health, 1);
    assert_eq!(w.life, life);
    assert_eq!(w.food_state, rng);
    // Both food-effect probability branches, duration, expiration and interrupted eat.
    let seed = (1..1000)
        .find(|seed| {
            let mut r = FoodState {
                rng: *seed,
                remaining: 0.,
            };
            r.roll(100) < 30
        })
        .unwrap();
    w.food_state = FoodState {
        rng: seed,
        remaining: 0.,
    };
    w.food_side_effect(93);
    assert_eq!(w.food_state.remaining, 30.);
    let seed = (1..1000)
        .find(|seed| {
            let mut r = FoodState {
                rng: *seed,
                remaining: 0.,
            };
            r.roll(100) >= 30
        })
        .unwrap();
    w.food_state = FoodState {
        rng: seed,
        remaining: 0.,
    };
    w.food_side_effect(93);
    assert_eq!(w.food_state.remaining, 0.);
    w.food_state.remaining = 0.25;
    w.tick_food_effect(0.5);
    assert_eq!(w.food_state.remaining, 0.);
    w.food_state.remaining = 30.;
    w.return_home();
    assert_eq!(w.food_state.remaining, 0.);
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = Stack {
        id: 93,
        count: 2,
        wear: 0,
    };
    w.hunger.food = 10;
    w.sync_bag();
    let before = w.food_state.clone();
    let mut eating = crate::survival::Eating::default();
    assert!(!eating.tick(&mut w, true, 0.5).unwrap());
    assert!(!eating.tick(&mut w, false, 0.5).unwrap());
    assert_eq!(w.bag.total(93), 2);
    assert_eq!(w.food_state, before);
    // Long coal-block burn survives world codec, not merely Furnace::validate.
    w = crate::v010::arena();
    w.enable_life();
    w.player = [65.5, 10., 65.5, 0., 0.];
    w.place_object([60, 10, 60], 17).unwrap();
    w.enable_containers().unwrap();
    if let Some(Contents::Furnace { f, .. }) = w.containers.entries.get_mut(&[60, 10, 60]) {
        f.input = Stack {
            id: 93,
            count: 64,
            wear: 0,
        };
        f.fuel = Stack {
            id: 55,
            count: 1,
            wear: 0,
        };
    }
    w.tick_containers(0.05);
    w.save(&dir.join("v022-longburn.bin"))?;
    let next = World::load(&dir.join("v022-longburn.bin"))?;
    assert_eq!(next.containers, w.containers);
    if let Contents::Furnace { f, .. } = &next.containers.entries[&[60, 10, 60]] {
        assert_eq!(f.burn, 15999);
    } else {
        panic!("furnacemissing");
    }
    // Real released v16 world migration: all voxels/bag preserved, byte-exact backup before first write.
    let path = dir.join("actual-v16.bin");
    let old = std::fs::read(&path)?;
    let mut m = World::load(&path)?;
    assert_eq!(m.loaded_version, 16);
    let blocks = m.blocks.clone();
    let bag = m.bag.clone();
    m.food_state.remaining = 12.5;
    m.save(&path)?;
    assert_eq!(std::fs::read(path.with_extension("v16-backup.bin"))?, old);
    let n = World::load(&path)?;
    assert_eq!(n.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(n.blocks, blocks);
    assert_eq!(n.bag, bag);
    assert_eq!(n.food_state.remaining, 12.5);
    println!("V022_GRID7_RECIPES_ATOMIC_FULLBAG_LOOTCAP_RNG_FOODEFFECT_CANCEL_COALBLOCK_SAVE17_ACTUAL16_BYTEBACKUP_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.bag.slots.fill(Stack::default());
    w.player = [60.5, 10., 65.5, 0., -0.3];
    w.actors.clear();
    settings.rain = false;
    settings.third_person = false;
    settings.front_camera = false;
    match name {
        "charcoal" | "cook" | "coalblock" | "fuelquick" => {
            w.place_object([60, 10, 61], 17).unwrap();
            w.enable_containers().unwrap();
            if let Some(crate::container_world::Contents::Furnace { f, .. }) =
                w.containers.entries.get_mut(&[60, 10, 61])
            {
                f.input = Stack {
                    id: if name == "charcoal" {
                        5
                    } else if name == "coalblock" {
                        95
                    } else {
                        93
                    },
                    count: 4,
                    wear: 0,
                };
                if name != "fuelquick" {
                    f.fuel = Stack {
                        id: if name == "charcoal" {
                            8
                        } else if name == "coalblock" {
                            55
                        } else {
                            92
                        },
                        count: if name == "charcoal" { 4 } else { 1 },
                        wear: 0,
                    };
                }
            }
            if name == "fuelquick" {
                w.bag.slots[0] = Stack {
                    id: 8,
                    count: 10,
                    wear: 0,
                };
            }
        }
        "eatraw" | "eatcooked" => {
            w.bag.slots[0] = Stack {
                id: if name == "eatraw" { 93 } else { 94 },
                count: 3,
                wear: 0,
            };
            w.hunger.food = 10;
            w.hunger.saturation = 1.;
            w.food_state.rng = (1..1000)
                .find(|seed| {
                    let mut r = FoodState {
                        rng: *seed,
                        remaining: 0.,
                    };
                    r.roll(100) < 30
                })
                .unwrap();
        }
        "lootsheep" | "lootchicken" => {
            let mut a = World::generate(4040).actors[0].clone();
            a.kind = if name == "lootsheep" { 4 } else { 6 };
            a.health = 1;
            a.pos = [60.5, 10., 62.5];
            w.actors.push(a);
        }
        "craftarrows" | "crafttorch" => {
            w.set(62, 10, 65, 9);
            let ids = if name == "craftarrows" {
                vec![(0, 70), (3, 15), (6, 99)]
            } else {
                vec![(0, 92), (3, 15)]
            };
            for (i, id) in ids {
                w.grid.cells[i] = Stack {
                    id,
                    count: 1,
                    wear: 0,
                };
            }
        }
        "catalog" => {
            w.creative = true;
        }
        _ => {}
    }
    w.sync_bag();
    println!("V022_PRODUCTION_FIXTURE {}", name);
}
