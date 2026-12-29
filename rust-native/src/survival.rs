pub fn food_profile(id: u16) -> Option<(u8, f32)> {
    if let Some(it)=crate::addons::item(id){return (it.food>0).then_some((it.food,it.food as f32*0.8))}if let Some(p) = crate::production::food(id) {
        return Some(p);
    }
    Some(match id {
        194 => (4, 4.),
        195 => (2, 1.),
        197 | 198 => (2, 1.2),
        199 => (6, 7.),
        200 => (6, 5.),
        207 => (7, 8.),
        208 => (5, 5.),
        209 => (6, 6.),
        210 => (6, 7.),
        211 => (9, 12.),
        212 => (3, 3.),
        213 => (4, 4.),
        30 | 73 => (3, 1.8),
        67 | 89 => (5, 6.),
        74 => (8, 12.8),
        75 => (3, 3.6),
        76 => (1, 0.6),
        77 => (1, 1.2),
        260 => (2, 0.4),
        261 => (5, 6.0),
        79 => (2, 1.2),
        187 => (1, 0.6),
        188 => (4, 5.),
        189 => (8, 10.),
        192 => (7, 8.),
        172 => (7, 8.),
        173 => (5, 4.),
        174 => (8, 10.),
        175 => (6, 7.),
        _ => return None,
    })
}
// Food/exhaustion foundation. Raw-meat legacy item30 uses porkchop profile;
// sheep/chicken still share this legacy item, so species-specific food is NOT parity.
use crate::{bag::Stack, world::World};
pub const BYTES: usize = 24;
#[derive(Clone, Debug, PartialEq)]
pub struct Hunger {
    pub food: u8,
    pub saturation: f32,
    pub exhaustion: f32,
    pub clock: f32,
}
impl Default for Hunger {
    fn default() -> Self {
        Self {
            food: 20,
            saturation: 5.,
            exhaustion: 0.,
            clock: 0.,
        }
    }
}
impl Hunger {
    pub fn valid(&self) -> bool {
        self.food <= 20
            && self.saturation.is_finite()
            && (0.0..=self.food as f32).contains(&self.saturation)
            && self.exhaustion.is_finite()
            && (0.0..4.0).contains(&self.exhaustion)
            && self.clock.is_finite()
            && (0.0..4.0).contains(&self.clock)
    }
    pub fn exhaust(&mut self, n: f32) {
        if !n.is_finite() || n <= 0. {
            return;
        }
        self.exhaustion += n.min(80.);
        while self.exhaustion >= 4. {
            self.exhaustion -= 4.;
            if self.saturation > 0. {
                self.saturation = (self.saturation - 1.).max(0.);
            } else {
                self.food = self.food.saturating_sub(1);
            }
        }
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        if !self.valid() {
            return Err("invalid hunger");
        }
        let mut out = b"BRKHUNG1".to_vec();
        out.extend_from_slice(&(self.food as u32).to_le_bytes());
        for v in [self.saturation, self.exhaustion, self.clock] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        Ok(out)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() != BYTES || &b[..8] != b"BRKHUNG1" {
            return Err("hunger header/size");
        }
        let food = u32::from_le_bytes(b[8..12].try_into().unwrap());
        if food > 20 {
            return Err("food range");
        }
        let h = Self {
            food: food as u8,
            saturation: f32::from_le_bytes(b[12..16].try_into().unwrap()),
            exhaustion: f32::from_le_bytes(b[16..20].try_into().unwrap()),
            clock: f32::from_le_bytes(b[20..24].try_into().unwrap()),
        };
        if !h.valid() {
            return Err("hunger values");
        };
        Ok(h)
    }
}
#[derive(Default)]
pub struct Eating {
    pub slot: Option<u8>,
    pub elapsed: f32,
}
impl Eating {
    pub fn cancel(&mut self) {
        self.slot = None;
        self.elapsed = 0.;
    }
    pub fn progress(&self) -> f32 {
        self.elapsed / 1.6
    }
    pub fn tick(&mut self, w: &mut World, held: bool, dt: f32) -> Result<bool, &'static str> {
        if !held {
            self.cancel();
            return Ok(false);
        }
        if w.creative
            || !w.bag.enabled
            || food_profile(w.bag.active().id).is_none()
            || w.bag.active().count == 0
        {
            self.cancel();
            return Ok(false);
        }
        if w.hunger.food >= 20 && !matches!(w.bag.active().id, 195 | 208) {
            self.cancel();
            return Err("NOT HUNGRY");
        }
        if self.slot != Some(w.bag.hotbar) {
            self.cancel();
            self.slot = Some(w.bag.hotbar);
        }
        if !dt.is_finite() || dt <= 0. {
            return Ok(false);
        }
        self.elapsed += dt.min(0.5);
        if self.elapsed + 0.00001 < 1.6 {
            return Ok(false);
        }
        w.eat_selected()?;
        self.cancel();
        Ok(true)
    }
}
impl World {
    pub fn eat_selected(&mut self) -> Result<(), &'static str> {
        self.bag.validate()?;
        if self.creative || !self.bag.enabled {
            return Err("SURVIVAL FOOD ONLY");
        }
        if self.hunger.food >= 20 && !matches!(self.bag.active().id, 195 | 208) {
            return Err("NOT HUNGRY");
        }
        let s = self.bag.active();
        if food_profile(s.id).is_none() || s.count == 0 {
            return Err("SELECT FOOD");
        }
        let i = self.bag.hotbar as usize;
        self.bag.slots[i].count -= 1;
        if self.bag.slots[i].count == 0 {
            self.bag.slots[i] = Stack::default();
        }
        let (food, saturation) = food_profile(s.id).unwrap();
        self.hunger.food = (self.hunger.food + food).min(20);
        self.food_side_effect(s.id);
        if matches!(s.id, 195 | 208) {
            self.food_state.remaining = 0.;
            self.bag.slots[i] = Stack {
                id: 84,
                count: 1,
                wear: 0,
            };
        }
        self.hunger.saturation = (self.hunger.saturation + saturation).min(self.hunger.food as f32);
        self.sync_bag();
        self.dirty = true;
        println!(
            "FOOD_EATEN item={} count=1 food={} saturation={}",
            s.id, self.hunger.food, self.hunger.saturation
        );
        Ok(())
    }
    pub fn exhaustion(&mut self, n: f32) {
        if !self.creative {
            self.hunger.exhaust(n);
            self.dirty = true;
        }
    }
    pub fn tick_hunger(&mut self, dt: f32) -> bool {
        self.tick_food_effect(dt);
        if self.creative || !dt.is_finite() || dt <= 0. {
            return false;
        }
        let regen = self.hunger.food >= 18 && self.health < 20;
        let starve = self.hunger.food == 0 && self.health > 1; // Current native fixed Normal difficulty.
        if !regen && !starve {
            self.hunger.clock = 0.;
            return false;
        }
        self.hunger.clock += dt.min(0.5);
        self.dirty = true;
        if self.hunger.clock + 0.00001 < 4. {
            return false;
        }
        self.hunger.clock = 0.;
        if regen {
            self.health += 1;
            self.exhaustion(6.);
            println!("FOOD_REGEN health={}", self.health);
            false
        } else {
            self.health -= 1;
            println!("STARVE_NORMAL health={}", self.health);
            true
        }
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.health = 10;
    w.hunger.food = 14;
    w.hunger.saturation = 0.;
    w.bag.slots[0] = Stack {
        id: 30,
        count: 3,
        wear: 0,
    };
    w.bag.hotbar = 0;
    w.sync_bag();
    let mut e = Eating::default();
    for _ in 0..31 {
        assert!(!e.tick(&mut w, true, 0.05).unwrap());
    }
    assert_eq!(w.bag.active().count, 3);
    assert!(e.tick(&mut w, true, 0.05).unwrap());
    assert_eq!(w.bag.active().count, 2);
    assert_eq!(w.hunger.food, 17);
    assert_eq!(w.health, 10);
    assert!(!e.tick(&mut w, true, 0.5).unwrap());
    e.tick(&mut w, false, 0.5).unwrap();
    assert_eq!(e.elapsed, 0.);
    for _ in 0..3 {
        e.tick(&mut w, true, 0.5).unwrap();
    }
    w.bag.hotbar = 1;
    e.tick(&mut w, true, 0.5).unwrap();
    assert_eq!(e.elapsed, 0.);
    assert_eq!(w.bag.slots[0].count, 2);
    w.bag.hotbar = 0;
    w.hunger.food = 20;
    let before = w.bag.clone();
    assert!(e.tick(&mut w, true, 0.5).is_err());
    assert_eq!(w.bag, before);
    w.hunger.saturation = 1.;
    w.hunger.exhaustion = 0.;
    w.exhaustion(8.);
    assert_eq!(w.hunger.food, 19);
    assert_eq!(w.hunger.saturation, 0.);
    w.hunger.clock = 0.;
    for _ in 0..79 {
        w.tick_hunger(0.05);
    }
    assert_eq!(w.health, 10);
    w.tick_hunger(0.05);
    assert_eq!(w.health, 11);
    w.hunger.food = 0;
    w.hunger.saturation = 0.;
    w.hunger.clock = 0.;
    for _ in 0..4 {
        assert!(!w.tick_hunger(0.5));
    }
    for _ in 0..4 {
        w.tick_hunger(0.5);
    }
    assert_eq!(w.health, 10);
    w.health = 1;
    for _ in 0..20 {
        w.tick_hunger(0.5);
    }
    assert_eq!(w.health, 1);
    w.hunger = Hunger {
        food: 13,
        saturation: 2.5,
        exhaustion: 1.25,
        clock: 0.,
    };
    let path = dir.join("hunger-v9.bin");
    w.save(&path)?;
    let next = World::load(&path)?;
    assert_eq!(next.hunger, w.hunger);
    assert_eq!(next.bag, w.bag);
    let mut corrupt = w.hunger.encode().unwrap();
    corrupt[12..16].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(Hunger::decode(&corrupt).is_err());
    let legacy = dir.join("actual-v8.bin");
    if legacy.exists() {
        let bytes = std::fs::read(&legacy)?;
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 8);
        let mut old = World::load(&legacy)?;
        let bag = old.bag.clone();
        let blocks = old.blocks.clone();
        old.save(&legacy)?;
        assert_eq!(
            std::fs::read(legacy.with_extension("v8-backup.bin"))?,
            bytes
        );
        let back = World::load(&legacy)?;
        assert_eq!(back.bag, bag);
        assert_eq!(back.blocks, blocks);
    }
    // Gameplay chain: source-backed crafting, two linked door cells, blocked bed and morning.
    let mut c = crate::v010::arena();
    c.creative = false;
    c.bag = crate::bag::Bag::default();
    c.bag.enabled = true;
    c.bag
        .add(Stack {
            id: 5,
            count: 1,
            wear: 0,
        })
        .unwrap();
    c.sync_bag();
    c.craft(0).unwrap();
    assert_eq!(c.bag.total(8), 4);
    c.craft(2).unwrap();
    assert_eq!(c.bag.total(9), 1);
    assert_eq!(c.bag.total(8), 0);
    c.bag
        .add(Stack {
            id: 8,
            count: 6,
            wear: 0,
        })
        .unwrap();
    c.bag
        .add(Stack {
            id: 15,
            count: 4,
            wear: 0,
        })
        .unwrap();
    c.sync_bag();
    assert!(c.craft_ready(3).is_err());
    c.place_object([60, 10, 61], 9).unwrap();
    assert!(c.craft_ready(3).is_ok());
    c.craft(3).unwrap();
    assert_eq!(c.bag.total(240), 1);
    assert_eq!(c.bag.total(8), 3);
    assert_eq!(c.bag.total(15), 2);
    assert!(!crate::content::CRAFT_BOOK.contains(&10));
    assert!(!crate::content::CRAFT_BOOK.contains(&8));
    c.creative = true;
    c.actors.clear();
    c.player = [65.5, 10., 65.5, 0., 0.];
    c.place_object([61, 10, 61], 19).unwrap();
    let door = c.object_at([61, 11, 61]).unwrap();
    c.toggle_door(door).unwrap();
    assert_eq!(c.get(61, 10, 61), 25);
    assert_eq!(c.get(61, 11, 61), 28);
    let path = dir.join("logic-v9.bin");
    c.save(&path)?;
    let mut c = World::load(&path)?;
    c.toggle_door(door).unwrap();
    assert_eq!(c.get(61, 10, 61), 19);
    assert_eq!(c.get(61, 11, 61), 27);
    c.place_object([63, 10, 61], 18).unwrap();
    let bed = c.object_at([63, 10, 61]).unwrap();
    c.player = [63.5, 10., 64.5, 0., 0.];
    c.game_time = 400.;
    c.set(63, 11, 61, 3);
    assert!(c.begin_sleep(bed).is_err());
    assert!(c.sleep.is_none());
    c.set(63, 11, 61, 0);
    let hunger = c.hunger.clone();
    c.begin_sleep(bed).unwrap();
    c.cancel_sleep();
    assert!(c.game_time > 300.);
    c.begin_sleep(bed).unwrap();
    for _ in 0..10 {
        c.tick_sleep(0.5);
    }
    assert!(c.game_time < 300.);
    assert_eq!(c.hunger, hunger);
    c.save(&path)?;
    assert!(World::load(&path)?.sleep.is_none());
    println!("V014_CRAFT_LOG_PLANK_BENCH_PICK_COST_READY_DOOR_TWO_HALVES_REOPEN_BED_BLOCK_CANCEL_MORNING_PASS");
    println!("V014_EAT_HOLD_CANCEL_SWITCH_FULL_NO_DIRECT_HEAL_EXHAUST_REGEN_STARVE_CODEC_V8BACKUP_V9_REOPEN_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, name: &str) {
    *w = crate::v010::arena();
    w.actors.clear();
    w.creative = false;
    w.health = 10;
    w.hunger = Hunger {
        food: 14,
        saturation: 0.,
        exhaustion: 0.,
        clock: 0.,
    };
    w.bag = crate::bag::Bag::default();
    w.bag.enabled = true;
    w.bag.slots[0] = Stack {
        id: 30,
        count: 3,
        wear: 0,
    };
    w.player = [60.5, 10., 65.5, 0., 0.];
    if name == "eatfull" {
        w.hunger = Hunger::default();
        w.health = 20;
    }
    if matches!(name, "eatbench" | "craftchain" | "craftdenied") {
        w.place_object([60, 10, 62], 9).unwrap();
        w.player[4] = -0.35;
        if name != "eatbench" {
            w.bag.slots[0] = Stack {
                id: 5,
                count: if name == "craftdenied" { 2 } else { 1 },
                wear: 0,
            };
            if name == "craftchain" {
                w.bag.slots[1] = Stack {
                    id: 8,
                    count: 6,
                    wear: 0,
                };
                w.bag.slots[2] = Stack {
                    id: 15,
                    count: 4,
                    wear: 0,
                };
            } else {
                for i in 1..36 {
                    w.bag.slots[i] = Stack {
                        id: 3,
                        count: 64,
                        wear: 0,
                    };
                }
            }
        }
    }
    w.sync_bag();
    println!("V014_LOGIC_FIXTURE {}", name);
}
