//! Expedition equipment, directional guard and ranged combat.
use crate::{
    bag::Stack,
    world::{direction, World},
};
pub const BYTES: usize = 42;
pub const BOW: u16 = 154;
pub const SHIELD: u16 = 153;
pub const LABELS: [&str; 5] = ["HEAD", "BODY", "LEGS", "FEET", "GUARD"];
pub const METAL: [[f32; 3]; 3] = [[0.7, 0.36, 0.22], [0.65, 0.75, 0.83], [0.15, 0.87, 0.81]];
pub fn slot(id: u16) -> Option<usize> {
    match id {
        141..=152 => Some(((id - 141) % 4) as usize),
        153 => Some(4),
        _ => None,
    }
}
pub fn material(s: Stack) -> usize {
    (s.id.saturating_sub(141) / 4).min(2) as usize
}
pub fn cap(id: u16) -> u16 {
    crate::registry::initial_wear(id)
}
pub fn full(id: u16) -> Stack {
    Stack {
        id,
        count: 1,
        wear: cap(id),
    }
}
#[derive(Clone, Default)]
pub struct Gear {
    pub worn: [Stack; 5],
    pub xp: u32,
    pub guard: bool,
    pub charge: f32,
    pub shots: Vec<Flight>,
    pub flash: f32,
    pub parry: f32,
    pub marked: f32,
}
#[derive(Clone, Copy)]
pub struct Flight {
    pub pos: [f32; 3],
    pub v: [f32; 3],
    power: u8,
    time: f32,
}
fn spend(s: &mut Stack, n: u16) {
    s.wear = s.wear.saturating_sub(n);
    if s.wear == 0 {
        *s = Stack::default();
    }
}
impl Gear {
    pub fn travel(&self) -> Self {
        Self {
            worn: self.worn,
            xp: self.xp,
            ..Default::default()
        }
    }
    pub fn reset_action(&mut self) {
        self.charge = 0.;
        self.guard = false;
    }
    pub fn earn(&mut self, n: u32) {
        self.xp = self.xp.saturating_add(n).min(99999);
    }
    pub fn armor(&self) -> u8 {
        self.worn[..4]
            .iter()
            .enumerate()
            .filter(|(_, s)| s.count > 0)
            .map(|(i, s)| [[1, 3, 2, 1], [2, 6, 5, 2], [3, 8, 6, 3]][material(*s)][i])
            .sum()
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.xp > 99999 {
            return Err("invalid XP");
        }
        for (i, s) in self.worn.iter().enumerate() {
            if *s != Stack::default()
                && (slot(s.id) != Some(i)
                    || s.count != 1
                    || !crate::registry::valid_wear(s.id, s.wear))
            {
                return Err("invalid worn equipment");
            }
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut b = b"BRKGEA01".to_vec();
        b.extend(self.xp.to_le_bytes());
        for s in self.worn {
            for n in [s.id, s.count, s.wear] {
                b.extend(n.to_le_bytes());
            }
        }
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() != BYTES || &b[..8] != b"BRKGEA01" {
            return Err("invalid gear header");
        }
        let mut g = Self {
            xp: u32::from_le_bytes(b[8..12].try_into().unwrap()),
            ..Default::default()
        };
        for (i, s) in g.worn.iter_mut().enumerate() {
            let n = |p: usize| u16::from_le_bytes([b[12 + 6 * i + p], b[13 + 6 * i + p]]);
            *s = Stack {
                id: n(0),
                count: n(2),
                wear: n(4),
            };
        }
        g.validate()?;
        Ok(g)
    }
}
impl World {
    pub fn equip(&mut self, i: usize) -> Result<(), &'static str> {
        if self.bag.cursor.count > 0 {
            return Err("PUT DOWN CURSOR ITEM");
        }
        if i < 36 {
            let pos = slot(self.bag.slots[i].id).ok_or("SELECT ARMOR OR SHIELD")?;
            std::mem::swap(&mut self.bag.slots[i], &mut self.gear.worn[pos]);
            std::mem::swap(&mut self.enchants.slots[i], &mut self.enchants.worn[pos]);
        } else {
            let s = self.gear.worn.get_mut(i - 36).ok_or("INVALID GEAR SLOT")?;
            if s.count == 0 {
                return Err("EMPTY GEAR SLOT");
            }
            let free_idx = self
                .bag
                .slots
                .iter()
                .position(|s| s.count == 0)
                .ok_or("BAG FULL")?;
            std::mem::swap(&mut self.bag.slots[free_idx], s);
            std::mem::swap(&mut self.enchants.slots[free_idx], &mut self.enchants.worn[i - 36]);
        }
        self.gear.reset_action();
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
    pub fn mend(&mut self, index: usize) -> Result<(), &'static str> {
        let item = if index < 36 {
            &mut self.bag.slots[index]
        } else {
            self.gear.worn.get_mut(index - 36).ok_or("INVALID SLOT")?
        };
        let maximum = cap(item.id);
        if maximum == 0 || item.count != 1 || item.wear >= maximum {
            return Err("NEEDS WORN EQUIPMENT");
        }
        if self.gear.xp < 5 {
            return Err("NEED 5 XP");
        }
        item.wear = item.wear.saturating_add((maximum + 3) / 4).min(maximum);
        self.gear.xp -= 5;
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
    pub fn defend(&mut self, amount: u8, source: [f32; 3]) -> bool {
        if self.creative || amount == 0 {
            return false;
        }
        self.dirty = true;
        let dx = source[0] - self.player[0];
        let dz = source[2] - self.player[2];
        let d = dx.hypot(dz);
        if self.gear.guard
            && self.gear.worn[4].id == SHIELD
            && d > 0.001
            && dx * self.player[3].sin() - dz * self.player[3].cos() >= 0.26 * d
        {
            if !self.enchants.should_skip_wear(self.enchants.worn[4]) {
                spend(&mut self.gear.worn[4], amount as u16);
                if self.gear.worn[4].count == 0 {
                    self.enchants.worn[4] = crate::enchant::Enchant::default();
                }
            }
            self.gear.parry = 0.23;
            self.gear.guard = self.gear.worn[4].count > 0;
            return false;
        }
        let total_armor = self
            .gear
            .armor()
            .saturating_add(crate::enchant::armor_bonus(self))
            .min(22);
        let damage = (((amount as u16) * (25 - total_armor as u16) + 12) / 25).max(1) as u8;
        for idx in 0..4 {
            if self.gear.worn[idx].count > 0
                && !self.enchants.should_skip_wear(self.enchants.worn[idx])
            {
                spend(&mut self.gear.worn[idx], (amount as u16 / 4).max(1));
                if self.gear.worn[idx].count == 0 {
                    self.enchants.worn[idx] = crate::enchant::Enchant::default();
                }
            }
        }
        self.health = self.health.saturating_sub(damage);
        if self.health == 0 && crate::nether_combat::try_totem_save(self) {
            return false;
        }
        self.gear.flash = 0.22;
        true
    }
    pub fn bow(&mut self, held: bool, dt: f32) -> Result<bool, &'static str> {
        if self.bag.active().id != BOW {
            self.gear.charge = 0.;
            return Ok(false);
        }
        if held {
            self.gear.charge = (self.gear.charge + dt.clamp(0., 0.06)).min(1.);
            return Ok(false);
        }
        let t = std::mem::take(&mut self.gear.charge);
        if t < 0.12 {
            return Ok(false);
        }
        if self.gear.shots.len() >= 8 {
            return Err("WAIT FOR ARROWS");
        }
        if !self.creative {
            self.bag.take(36, 1).map_err(|_| "NO ARROWS")?;
            spend(&mut self.bag.slots[self.bag.hotbar as usize], 1);
            self.sync_bag();
        }
        let q = (t * t + 2. * t) / 3.;
        let dir = direction(self.player[3], self.player[4]);
        self.gear.shots.push(Flight {
            pos: [self.player[0], self.player[1] + 1.56, self.player[2]],
            v: dir.map(|x| x * (10. + 18. * q)),
            power: 2 + (7. * q).round() as u8,
            time: 3.5,
        });
        self.dirty = true;
        Ok(true)
    }
    pub fn tick_shots(&mut self, dt: f32) -> Option<usize> {
        self.gear.flash = (self.gear.flash - dt).max(0.);
        self.gear.parry = (self.gear.parry - dt).max(0.);
        self.gear.marked = (self.gear.marked - dt).max(0.);
        if self.gear.shots.is_empty() {
            return None;
        }
        let mut shots = std::mem::take(&mut self.gear.shots);
        let mut hit = None;
        for a in &mut shots {
            a.time -= dt;
            a.v[1] -= 9.8 * dt;
            let steps = (a.v.iter().map(|v| v.abs()).fold(0f32, f32::max) * dt * 16.)
                .ceil()
                .max(1.) as i32;
            for _ in 0..steps {
                for k in 0..3 {
                    a.pos[k] += a.v[k] * dt / steps as f32;
                }
                let p = a.pos;
                let c = p.map(|v| v.floor() as i32);
                if !World::inside(c[0], c[1], c[2])
                    || self.shape_collides(
                        self.get(c[0], c[1], c[2]),
                        c,
                        p.map(|v| v - 0.02),
                        p.map(|v| v + 0.02),
                    )
                {
                    a.time = 0.;
                    break;
                }
                if crate::wing::active(self) {
                    let zone = self.wing.contact(p);
                    if zone > 0 {
                        crate::wing::strike(self, zone, Some(a.power));
                        self.gear.marked = 0.25;
                        a.time = 0.;
                        break;
                    }
                }
                if let Some(i) = self.actors.iter().position(|m| {
                    m.health > 0
                        && p[1] >= m.pos[1]
                        && p[1] <= m.pos[1] + m.height()
                        && (p[0] - m.pos[0]).abs() <= m.radius()
                        && (p[2] - m.pos[2]).abs() <= m.radius()
                }) {
                    a.time = 0.;
                    if self.actors[i].kind != 2 && self.strike_power(i, Some(a.power)).is_ok() {
                        hit = Some(i);
                        self.gear.marked = 0.25;
                    }
                    break;
                }
            }
        }
        shots.retain(|a| a.time > 0.);
        self.gear.shots = shots;
        hit
    }
}
pub fn waypoint(w: &World, p: [i32; 3], surface: u8) -> Option<usize> {
    let [x, y, z] = p;
    let cap = match w.get(x, y, z) {
        77 => w.get(x, y + 1, z),
        id if w.get(x, y - 1, z) == 77 => id,
        _ => 0,
    };
    match cap {
        75 => Some(3),
        76 => Some(4),
        78 => Some((surface % 3) as usize),
        104 => Some(8),
        _ => None,
    }
}
pub fn paint(p: &mut [u8]) {
    for i in 0..14usize {
        let tint = if i < 12 {
            METAL[i / 4]
        } else {
            [0.72, 0.4, 0.18]
        };
        for y in 0..16i32 {
            for x in 0..16i32 {
                let u = (2 * x - 15).abs() / 2;
                let part = if i < 12 { i % 4 } else { i - 8 };
                let pixel = match part {
                    0 => {
                        (3..=12).contains(&y) && u <= 6 && !(y == 3 && u > 4) && (y <= 7 || u >= 4)
                    }
                    1 => (2..=13).contains(&y) && (u <= 5 || y < 7) && !(u < 3 && y < 5),
                    2 => (2..=14).contains(&y) && u <= 5 && (u >= 1 || y < 6),
                    3 => (6..=13).contains(&y) && u >= 1 && (u <= 5 || y >= 11),
                    4 => (2..=14).contains(&y) && u <= 6 && y + u <= 15,
                    _ => {
                        let r = 12 - (y - 8).abs() * (y - 8).abs() / 6;
                        (1..=14).contains(&y) && ((x - r).abs() <= 1 || x == 4)
                    }
                };
                if !pixel {
                    continue;
                }
                let bright = if part == 4 && (u == 0 || y == 6 || u == 6 || y == 2 || y + u == 15) {
                    [0.84, 0.9, 0.94]
                } else if part == 5 && x == 4 {
                    [0.95, 0.89, 0.72]
                } else if y == 6 || y == 4 && part == 0 || x == 4 && part == 2 {
                    tint.map(|v| (v * 0.6) + 0.4)
                } else if y == 9 && part == 1 || y == 3 && part == 2 {
                    [0.93, 0.69, 0.24]
                } else {
                    tint
                };
                let n = 4 * ((272 + y as usize) * 256 + i * 16 + x as usize);
                let shade = if x > 10 || y == 13 {
                    0.68
                } else if x < 5 {
                    1.12
                } else {
                    0.94
                };
                for j in 0..3 {
                    p[n + j] = (bright[j] * shade * 255.) as u8;
                }
                p[n + 3] = 255;
            }
        }
    }
}

pub fn scene(w: &mut World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.enable_life();
    w.enable_economy();
    w.game_time = 345.;
    w.creative = false;
    w.gear.xp = 24;
    w.enable_containers().unwrap();
    w.player = [60.5, 10., 60.5, 0., 0.];
    settings.third_person = name == "suit";
    settings.front_camera = settings.third_person;
    settings.weather_mode = 1;
    settings.rain = false;
    for (i, id) in [145, 146, 147, 148, 153].into_iter().enumerate() {
        w.gear.worn[i] = full(id);
    }
    for (i, id) in [154, 36, 112, 141, 144, 149, 150, 151, 152]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = full(id);
    }
    w.bag.slots[1].count = 16;
    w.bag.slots[12] = full(153);
    w.bag.slots[27] = full(142);
    w.bag.hotbar = if name == "guard" || name == "suit" {
        2
    } else {
        0
    };
    w.gear.worn[1].wear = 82;
    for x in 56..=64 {
        for y in 10..=14 {
            w.set(x, y, 50, if y == 14 { 73 } else { 12 });
        }
    }
    for x in [57, 63] {
        w.set(x, 10, 55, 77);
        w.set(x, 11, 55, 75);
    }
    if matches!(name, "river" | "people" | "hero") {
        w.game_time = 150.;
        w.gear = Gear::default();
        w.bag.hotbar = 8;
        w.bag.slots[8] = Stack::default();
        if name == "river" {
            for z in 51..=59 {
                for x in 53..=67 {
                    w.set(x, 10, z, if x < 60 { 23 } else { 30 });
                }
            }
            w.player = [60.5, 12.5, 61.5, 0., -0.72];
        } else if name == "people" {
            w.player[4] = -0.18;
            let mut pop = Vec::new();
            for (i, k) in [4, 2, 3, 5, 6].into_iter().enumerate() {
                let mut a = crate::actors::initial(w)
                    .into_iter()
                    .find(|a| a.kind == k)
                    .unwrap();
                a.pos = [58.1 + i as f32 * 1.2, 10., 56.7];
                a.yaw = std::f32::consts::PI;
                pop.push(a);
            }
            w.actors = pop;
        } else {
            settings.third_person = true;
            settings.front_camera = true;
            w.bag.hotbar = 2;
        }
    }
    if name == "gate" {
        w.bag.hotbar = 8;
        w.bag.slots[8] = Stack::default();
        w.set(60, 10, 58, 77);
        w.set(60, 11, 58, 76);
    }
    if matches!(name, "aim" | "shot" | "guard") {
        let mut mob = crate::actors::initial(w)[7].clone();
        mob.pos = [60.5, 10., 55.5];
        mob.health = 20;
        mob.yaw = std::f32::consts::PI;
        w.actors = vec![mob];
    }
    if matches!(name, "aim" | "shot") {
        w.gear.charge = 0.88;
    }
    w.sync_bag();
    w.dirty = true;
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    crate::graphics::check_stream();
    let mut w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    for id in 141..=154 {
        assert!(cap(id) > 0);
        assert!(crate::bag::name(id) != "UNKNOWN");
    }
    for i in 0..5 {
        w.bag.slots[i] = full([145, 146, 147, 148, 153][i]);
        w.equip(i).unwrap();
    }
    assert_eq!(w.gear.armor(), 15);
    assert_eq!(w.bag.total(153), 0);
    w.bag.slots.fill(full(145));
    let g = w.gear.worn;
    assert!(w.equip(40).is_err());
    assert_eq!(g, w.gear.worn);
    w.bag.slots.fill(Stack::default());
    w.equip(40).unwrap();
    assert_eq!(w.bag.total(153), 1);
    w.equip(0).unwrap();
    let mut encoded = w.gear.encode().unwrap();
    assert_eq!(encoded.len(), BYTES);
    encoded[12] = 153;
    assert!(Gear::decode(&encoded).is_err());
    let front = [60.5, 11., 58.5];
    w.gear.guard = true;
    assert!(!w.defend(10, front));
    assert_eq!(w.health, 20);
    assert_eq!(w.gear.worn[4].wear, 250);
    assert!(w.defend(10, [60.5, 11., 63.5]));
    assert_eq!(w.health, 16);
    assert!(w.mend(40).is_err());
    w.gear.xp = 14;
    w.mend(40).unwrap();
    assert_eq!(w.gear.worn[4].wear, 260);
    assert_eq!(w.gear.xp, 9);
    w.gear.worn[4].wear = 1;
    assert!(!w.defend(3, front));
    assert_eq!(w.gear.worn[4], Stack::default());
    assert!(!w.gear.guard);
    w.gear.worn[4] = full(153);
    w.gear.guard = true;
    w.combat.arrows.push(crate::mobs::Arrow {
        pos: [60.5, 11., 59.9],
        velocity: [0., 0., 12.],
        ttl: 2.,
    });
    assert!(!w.tick_mob_combat(0.05));
    assert_eq!(w.gear.worn[4].wear, 257);
    let a = w.gear.worn[0].wear;
    w.explode(front);
    assert_eq!(w.health, 16);
    assert_eq!(w.gear.worn[0].wear, a);
    println!("V027_ARMOR_SHIELD_REAR_BREAK_ARROW_BLAST_FULL_BAG_PASS");
    crate::graphics::check_stream();
    let mut w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.set(63, 10, 60, 9);
    for i in 74..90 {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        let mut k = 0;
        let r = &crate::content::RECIPES[i];
        for &(id, n) in r.cost {
            for _ in 0..n {
                w.grid.cells[k] = full(id as u16);
                k += 1;
            }
        }
        assert_eq!(w.grid.recipe(3), Some(i));
        w.grid_craft(true).unwrap();
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n);
            assert_eq!(w.bag.slots[0].wear, cap(id as u16));
        }
    }
    w.set(60, 10, 57, 77);
    for (cap, target) in [(75, 3), (76, 4), (78, 1)] {
        w.set(60, 11, 57, cap);
        assert_eq!(waypoint(&w, [60, 10, 57], 1), Some(target));
        assert_eq!(waypoint(&w, [60, 11, 57], 1), Some(target));
    }
    w.set(60, 10, 57, 0);
    assert!(waypoint(&w, [60, 11, 57], 1).is_none());
    println!("V027_RECIPES_16_WAYSTONE_3_PASS");
    let mut settings = crate::settings::Settings::default();
    scene(&mut w, &mut settings, "shot");
    w.gear.charge = 0.;
    for _ in 0..20 {
        w.bow(true, 0.05).unwrap();
    }
    let fire = |w: &mut World| {
        assert_eq!(w.bow(false, 0.05), Ok(true));
        for _ in 0..12 {
            w.tick_shots(0.05);
        }
    };
    w.set(60, 11, 58, 3);
    fire(&mut w);
    assert_eq!(w.actors[0].health, 20);
    assert!(w.gear.shots.is_empty());
    w.set(60, 11, 58, 0);
    w.gear.charge = 1.;
    fire(&mut w);
    assert_eq!(w.actors[0].health, 11);
    assert_eq!(w.bag.total(36), 14);
    assert_eq!(w.bag.active().wear, 318);
    w.actors[0].health = 1;
    w.gear.charge = 1.;
    let xp = w.gear.xp;
    fire(&mut w);
    assert_eq!(w.gear.xp, xp + 5);
    assert_eq!(w.actors[0].health, 0);
    assert!(!w.life.drops.is_empty());
    w.bag.slots[1] = Stack::default();
    w.gear.charge = 1.;
    let old = w.bag.active();
    assert!(w.bow(false, 0.05).is_err());
    assert_eq!(old, w.bag.active());
    w.creative = true;
    w.gear.charge = 1.;
    fire(&mut w);
    assert_eq!(old, w.bag.active());
    println!("V027_BOW_CHARGE_OCCLUSION_XP_LOOT_NO_AMMO_PASS");
    let data = dir.join("gear");
    std::fs::create_dir_all(&data)?;
    let saved = data.join("world.bin");
    let orig = std::fs::read("/seed/actual-v21.bin")?;
    std::fs::write(&saved, &orig)?;
    let mut old = World::load(&saved)?;
    assert_eq!(old.loaded_version, 21);
    assert_eq!(old.gear.xp, 0);
    let blocks = crate::world::checksum(&old.blocks);
    old.gear = w.gear.travel();
    old.gear.xp = 27;
    old.gear.worn[0].wear = 43;
    old.bag.slots[8] = full(154);
    old.sync_bag();
    old.save(&saved)?;
    assert_eq!(std::fs::read(saved.with_extension("v21-backup.bin"))?, orig);
    let mut a = World::load(&saved)?;
    assert_eq!(a.gear.encode(), old.gear.encode());
    assert_eq!(a.bag, old.bag);
    let mut next = crate::storage::switch(&data, 0, &mut a, 6)?;
    assert_eq!(next.gear.xp, 27);
    next.gear.xp = 13;
    next.gear.worn[0].wear = 22;
    let mut back = crate::storage::switch(&data, 6, &mut next, 0)?;
    assert_eq!(crate::world::checksum(&back.blocks), blocks);
    assert_eq!(back.gear.worn[0].wear, 22);
    assert_eq!(back.gear.xp, 13);
    back.health = 0;
    back.creative = false;
    back.enable_life();
    back.return_home();
    assert_eq!(back.gear.xp, 6);
    assert_eq!(back.gear.armor(), 0);
    assert!(back
        .life
        .drops
        .iter()
        .any(|d| d.stack.id == 145 && d.stack.wear == 22));
    back.save(&saved)?;
    assert_eq!(World::load(&saved)?.gear.xp, 6);
    println!("V027_SAVE21_UPGRADE_DIMENSIONS_DEATH_REOPEN_PASS");
    Ok(())
}
