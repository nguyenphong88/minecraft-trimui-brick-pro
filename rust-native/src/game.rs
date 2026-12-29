use crate::{
    content::{self, Output, RECIPES, STACK_MAX, TOOL_MAX},
    world::{World, X, Y, Z},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    None,
    Help,
    Inventory,
    Catalog,
    Craft,
    CraftGrid,
    Pause,
    Worlds,
    Atlas,
    Title,
    Settings,
    Skins,
    Trade,
    Emotes,
    Chest,
    Furnace,
    Anvil,
    Enchant,
    Brew,
    Sleep,
}
pub struct UiState<'a> {
    pub xbox: bool,
    pub sneaking: bool,
    pub flying: bool,
    pub front: &'a crate::lobby::Lobby,
    pub oxygen: f32,
    pub route: Option<usize>,
    pub player_walk: f32,
    pub held: u16,
    pub menu: Menu,
    pub cursor: usize,
    pub browser: &'a crate::workshop::Browser,
    pub object: usize,
    pub trader: usize,
    pub toast: &'a str,
    pub progress: f32,
    pub fps: u32,
    pub slot: u8,
    pub swing: f32,
    pub hit: Option<(usize, f32)>,
    pub emote: Option<(u8, f32)>,
    pub skins: &'a [(String, crate::skin::Skin)],
    pub settings: &'a crate::settings::Settings,
}
impl World {
    pub fn item_count_label(&self, id: usize) -> String {
        if self.creative {
            "INF".into()
        } else {
            self.inventory[id].to_string()
        }
    }
    pub fn hotbar_id(&self, slot: usize) -> usize {
        let i = content::PLACEABLE
            .iter()
            .position(|x| *x == self.selected)
            .unwrap_or(0) as i32;
        content::PLACEABLE
            [(i + slot as i32 - 3).rem_euclid(content::PLACEABLE.len() as i32) as usize]
            as usize
    }

    pub fn has_bench(&self) -> bool {
        let [x, y, z] = [
            self.player[0] as i32,
            self.player[1] as i32,
            self.player[2] as i32,
        ];
        for yy in y - 2..=y + 2 {
            for zz in z - 4..=z + 4 {
                for xx in x - 4..=x + 4 {
                    if self.get(xx, yy, zz) == 9 {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn can_craft(&self, index: usize) -> Result<(), &'static str> {
        let r = RECIPES.get(index).ok_or("UNKNOWN RECIPE")?;
        if index >= 21 && !self.bag.enabled {
            return Err("ENABLE SLOT INVENTORY");
        }
        if !self.creative && r.bench && !self.has_bench() {
            return Err("PLACE A WORKBENCH NEARBY");
        }
        match r.output {
            Output::Item(id, n) => {
                if !self.bag.enabled && self.inventory[id as usize] > STACK_MAX - n {
                    return Err("STACK FULL");
                }
            }
            Output::Heal(_) => {}
            Output::Tool(i) => {
                if !self.bag.enabled && self.tools[i] > 0 {
                    return Err("TOOL ALREADY OWNED");
                }
            }
        }
        if let Output::Heal(_) = r.output {
            if self.health == 20 {
                return Err("HEALTH ALREADY FULL");
            }
        }
        if !self.creative
            && r.cost.iter().any(|(id, n)| {
                if self.bag.enabled {
                    self.bag.total(*id as u16) < *n
                } else {
                    self.inventory.get(*id as usize).copied().unwrap_or(0) < *n
                }
            })
        {
            return Err("NOT ENOUGH MATERIALS");
        }
        Ok(())
    }
    pub fn craft_ready(&self, index: usize) -> Result<(), &'static str> {
        self.can_craft(index)?;
        if !self.bag.enabled {
            return Ok(());
        }
        let recipe = &RECIPES[index];
        let mut bag = self.bag.clone();
        if !self.creative {
            for (id, n) in recipe.cost {
                bag.take(*id as u16, *n)?;
            }
        }
        let output = match recipe.output {
            Output::Item(id, n) => crate::bag::Stack {
                id: id as u16,
                count: n,
                wear: crate::registry::initial_wear(id as u16),
            },
            Output::Tool(i) => crate::bag::Stack {
                id: 240 + i as u16,
                count: 1,
                wear: TOOL_MAX[i],
            },
            Output::Heal(_) => return Ok(()),
        };
        bag.add(output)
    }
    pub fn craft_legacy(&mut self, index: usize) -> Result<&'static str, &'static str> {
        self.can_craft(index)?;
        let r = &RECIPES[index];
        if !self.creative {
            for (id, n) in r.cost {
                self.inventory[*id as usize] -= *n
            }
        }
        match r.output {
            Output::Item(id, n) => self.inventory[id as usize] += n,
            Output::Tool(i) => self.tools[i] = TOOL_MAX[i],
            Output::Heal(n) => self.health = self.health.saturating_add(n).min(20),
        }
        self.dirty = true;
        Ok(r.name)
    }
    pub fn mining_seconds(&self, id: u8) -> Result<f32, &'static str> {
        if self.creative {
            return Ok(0.14);
        }
        if let Some(t) = crate::tools::active(self) {
            let base = crate::tools::mining(t, id)?;
            return Ok(crate::enchant::mining_time(self, base));
        }
        if matches!(id, 53..=56 | 63 | 64 | 67 | 69 | 70 | 72..=78|85|93|94) {
            return Err("EQUIP A SUITABLE PICK");
        }
        if matches!(id, 3 | 7 | 11 | 12 | 13 | 44) && self.tools[0] == 0 && self.tools[1] == 0 {
            return Err("CRAFT A PICK TO MINE STONE");
        }
        if id == 44 && self.tools[1] == 0 {
            return Err("IRON ORE NEEDS A STONE PICK");
        }
        Ok(match id {
            3 | 7 | 11 | 12 | 13 | 44 => {
                if self.tools[1] > 0 {
                    0.32
                } else {
                    0.65
                }
            }
            5 | 8 | 9 => {
                if self.tools[2] > 0 {
                    0.18
                } else {
                    0.65
                }
            }
            6 | 62 => 0.18,
            _ => 0.28,
        })
    }
    pub fn mine_legacy(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        if self.object_at(p).is_some() {
            return self.break_object_legacy(p);
        }
        if matches!(self.get(p[0], p[1] + 1, p[2]), 20 | 21 | 22) {
            return Err("REMOVE PLANT OR TORCH ABOVE FIRST");
        }
        if self.objects.iter().any(|o| {
            o.cells()
                .iter()
                .any(|(c, _)| c[0] == p[0] && c[2] == p[2] && c[1] == p[1] + 1)
        }) {
            return Err("REMOVE OBJECT ABOVE FIRST");
        }
        let id = self.get(p[0], p[1], p[2]);
        if id == 121
            || (115..=118).contains(&id)
            || (crate::gates::kind(self.seed) != 0 && crate::gates::protected(p))
        {
            return Err("GATE FIELD - MINE FRAME");
        }
        if id == 0 || p[1] == 0 {
            return Err("CANNOT MINE HERE");
        }
        if self.bag.enabled && crate::water::is(id) {
            return Err("USE A BUCKET ON WATER");
        }
        if crate::water::is(id) && id != 23 && !self.creative {
            return Err("COLLECT WATER AT SOURCE");
        }
        let id = if crate::water::is(id) { 23 } else { id };
        self.mining_seconds(id)?;
        let silk = crate::enchant::has_silk_touch(self);
        let fortune = if silk { 0 } else { crate::enchant::fortune_level(self) };
        let drop: u16 = if silk && matches!(id, 1 | 3 | 13 | 64 | 151) {
            if id == 151 { 262 } else { id as u16 }
        } else {
            match id {
                62 => 6,
                63 => 125,
                64 => 86,
                65 => 5,
                66 => 2,
                69 => 138,
                72 => 139,
                67..=78 => id as u16 + 59,
                79..=93 => id as u16 + 76,
                94 => 171,
                95..=104 => id as u16 + 82,
                105..=110 => id as u16 + 96,
                111..=114 => id as u16 + 103,
                119 | 120 => 224,
                122 => 231,
                123 => 232,
                124 | 125 => 233,
                126 => 234,
                127 | 128 => 235,
                129 => 236,
                130 | 131 => 237,
                132 => 238,
                133 => 239,
                134 => 247,
                135 | 136 => 248,
                137 | 138 => 249,
                139 | 140 => 250,
                141 | 142 => 251,
                143 => 0,
                144 => 252,
                145 => 253,
                146 => 0,
                147 => 254,
                148 | 149 => 255,
                150 => 256,
                151 => {
                    if fortune > 0
                        || ((p[0].wrapping_mul(7) + p[2].wrapping_mul(13) + self.transport.tick_counter as i32) % 10) == 0
                    {
                        70
                    } else {
                        262
                    }
                }
                152 => 263,
                153 => 269,
                154 => 270,
                45 | 46 => 38,
                1 => 2,
                3 => 12,
                13 => 14,
                _ => id as u16,
            }
        };
        let qty: u16 = if fortune > 0 && matches!(id, 13 | 64 | 69 | 72 | 151) {
            1 + fortune
        } else {
            1
        };
        if !self.creative && drop >= 64 && !self.bag.enabled {
            return Err("SLOTS REQUIRED");
        }
        if !self.creative && drop > 0 && !self.bag.enabled && self.inventory[drop as usize] >= STACK_MAX {
            return Err("BAG FULL");
        }
        if !self.set(p[0], p[1], p[2], if id == 46 { 23 } else { 0 }) {
            return Err("CANNOT MINE HERE");
        }
        if crate::automation::is_automation_block(id) {
            crate::automation::on_remove(self, p, id);
        }
        if matches!(id, 153 | 154) {
            crate::nether_combat::on_remove(self, p, id);
        }
        if crate::redstone::is_component(id) {
            let _ = crate::redstone::update_near(self, p);
        }
        if drop == 0 {
            return Ok(0);
        }
        if !self.creative {
            if drop >= 64 {
                let s = crate::bag::Stack {
                    id: drop,
                    count: qty,
                    wear: 0,
                };
                if self.life.enabled {
                    self.life.spawn(
                        s,
                        p.map(|v| v as f32 + 0.5),
                        [0., 2., 0.],
                        0.5,
                        crate::world_life::LOOT_LIMIT,
                    )?;
                } else {
                    self.bag.add(s)?;
                }
                return Ok(drop.min(255) as u8);
            }
            self.inventory[drop as usize] += qty;
            if !self.bag.enabled {
                let tool = if matches!(id, 3 | 7 | 11 | 12 | 13 | 44) {
                    if self.tools[1] > 0 {
                        Some(1)
                    } else {
                        Some(0)
                    }
                } else if matches!(id, 5 | 8 | 9) && self.tools[2] > 0 {
                    Some(2)
                } else {
                    None
                };
                if let Some(i) = tool {
                    self.tools[i] = self.tools[i].saturating_sub(1)
                }
            }
        }
        if crate::foliage::leaf(id) {
            if self.leaf_fx.len() >= 8 {
                self.leaf_fx.remove(0);
            }
            self.leaf_fx
                .push((p.map(|v| v as f32 + 0.5), self.game_time));
        }
        Ok(drop.min(255) as u8)
    }
    pub fn place_legacy(&mut self, p: [i32; 3]) -> Result<(), &'static str> {
        let id = self.selected;
        if !content::placeable(id)
            || !Self::inside(p[0], p[1], p[2])
            || p[1] == 0
            || (self.get(p[0], p[1], p[2]) != 0 && !crate::water::is(self.get(p[0], p[1], p[2])))
        {
            return Err("CANNOT PLACE HERE");
        }
        if !self.creative && self.inventory[id as usize] == 0 {
            return Err("NO BLOCKS IN BAG");
        }
        if self
            .actors
            .iter()
            .any(|a| crate::actors::overlaps(a, p.map(|v| v as f32), p.map(|v| v as f32 + 1.)))
        {
            return Err("CREATURE IS IN THE WAY");
        }
        if id == 38 || id == 44 {
            let old = self.get(p[0], p[1], p[2]);
            let b = if id == 38 {
                if crate::water::is(old) {
                    46
                } else {
                    45
                }
            } else {
                44
            };
            self.set(p[0], p[1], p[2], b);
            if self.blocked([self.player[0], self.player[1], self.player[2]]) {
                self.set(p[0], p[1], p[2], old);
                return Err("PLAYER IS IN THE WAY");
            }
        } else if id >= 16 {
            self.place_object(p, id)?;
        } else {
            let replaced = self.get(p[0], p[1], p[2]);
            self.set(p[0], p[1], p[2], id);
            if self.blocked([self.player[0], self.player[1], self.player[2]]) {
                self.set(p[0], p[1], p[2], replaced);
                return Err("PLAYER IS IN THE WAY");
            }
        }
        if !self.creative {
            self.inventory[id as usize] -= 1;
        }
        Ok(())
    }
    pub fn return_home(&mut self) {
        self.cancel_sleep();
        if self.life.enabled && self.health == 0 && !self.creative {
            if self.drop_death_inventory() {
                self.gear.xp /= 2;
            }
            self.gear.reset_action();
        }
        let x = self.spawn[0].clamp(0.5, X as f32 - 0.5);
        let z = self.spawn[2].clamp(0.5, Z as f32 - 0.5);
        self.player[0] = x;
        self.player[2] = z;
        self.player[1] = if self.life.enabled && !self.blocked([x, self.spawn[1], z]) {
            self.spawn[1]
        } else {
            (self.top(x as i32, z as i32) + 1) as f32
        };
        if self.life.enabled {
            for (dx, dz) in [
                (0., 0.),
                (1., 0.),
                (-1., 0.),
                (0., 1.),
                (0., -1.),
                (1., 1.),
                (-1., -1.),
            ] {
                let q = [
                    (x + dx).clamp(0.5, X as f32 - 0.5),
                    self.player[1],
                    (z + dz).clamp(0.5, Z as f32 - 0.5),
                ];
                if !self.blocked(q) && !self.actor_blocks_player(q) {
                    self.player[..3].copy_from_slice(&q);
                    break;
                }
            }
        }
        self.health = 20;
        self.hunger = crate::survival::Hunger::default();
        self.food_state.remaining = 0.;
        for a in &mut self.actors {
            if !self.life.enabled && (a.pos[0] - x).powi(2) + (a.pos[2] - z).powi(2) < 9. {
                a.health = 0;
                a.respawn = 3.;
            }
        }
        self.dirty = true;
    }
    pub fn fall_damage(&mut self, speed: f32) -> bool {
        if self.creative
            || speed <= 10.
            || self.water_at([self.player[0], self.player[1] + 0.05, self.player[2]])
        {
            return false;
        }
        let damage = ((speed - 10.) * 1.4).round().clamp(1., 20.) as u8;
        self.health = self.health.saturating_sub(damage);
        self.dirty = true;
        if self.health == 0 {
            self.return_home();
            true
        } else {
            false
        }
    }
    pub fn tick(&mut self, dt: f32) {
        self.game_time = (self.game_time + dt).rem_euclid(600.);
        self.dirty = true;
    }
}
pub fn self_test() -> Result<(), String> {
    let original = World::generate(4040);
    let mut w = original.clone();
    w.player = [48.5, 30., 60.5, 0., 0.];
    assert!(!w.creative);
    let before = w.inventory;
    assert!(w.craft(0).is_err());
    assert_eq!(w.inventory, before);
    for x in 50..54 {
        w.set(x, 30, 62, 5);
        assert_eq!(w.mine([x, 30, 62]), Ok(5));
    }
    assert_eq!(w.inventory[5], 4);
    for _ in 0..4 {
        w.craft(0).unwrap();
    }
    assert_eq!(w.inventory[8], 16);
    w.craft(1).unwrap();
    assert_eq!(w.inventory[15], 4);
    w.craft(2).unwrap();
    assert_eq!(w.inventory[9], 1);
    let before = w.inventory;
    assert!(w.craft(3).is_err());
    assert_eq!(w.inventory, before);
    w.selected = 9;
    w.place([50, 30, 60]).unwrap();
    assert_eq!(w.inventory[9], 0);
    w.craft(3).unwrap();
    assert_eq!(w.tools[0], 60);
    for x in 50..53 {
        w.set(x, 30, 63, 3);
        assert_eq!(w.mine([x, 30, 63]), Ok(12));
    }
    assert_eq!(w.inventory[12], 3);
    assert_eq!(w.tools[0], 57);
    w.craft(4).unwrap();
    assert_eq!(w.tools[1], 140);
    assert_eq!(w.inventory[12], 0);
    w.inventory[2] = 0;
    w.selected = 2;
    let cells = w.blocks.clone();
    assert!(w.place([52, 30, 60]).is_err());
    assert_eq!(w.blocks, cells);
    w.inventory[2] = 1;
    w.place([52, 30, 60]).unwrap();
    assert_eq!(w.inventory[2], 0);
    w.set(51, 30, 61, 2);
    w.inventory[2] = 999;
    assert!(w.mine([51, 30, 61]).is_err());
    assert_eq!(w.get(51, 30, 61), 2);
    w.creative = true;
    w.inventory[2] = 0;
    w.place([53, 30, 60]).unwrap();
    assert_eq!(w.inventory[2], 0);
    w.mine([53, 30, 60]).unwrap();
    assert_eq!(w.inventory[2], 0);
    w.creative = false;
    w.health = 1;
    assert!(w.fall_damage(20.));
    assert_eq!(w.health, 20);
    assert!(w.player[0] >= 0.3 && w.player[0] < X as f32);
    w.game_time = 599.99;
    w.tick(0.05);
    assert!(w.game_time < 1.);
    for index in 0..21 {
        let mut c = original.clone();
        c.player = [48.5, 30., 60.5, 0., 0.];
        c.set(50, 30, 60, 9);
        c.health = 8;
        let recipe = &RECIPES[index];
        for (id, n) in recipe.cost {
            c.inventory[*id as usize] = *n
        }
        c.craft(index).unwrap();
        for (id, _) in recipe.cost {
            assert_eq!(c.inventory[*id as usize], 0)
        }
        match recipe.output {
            Output::Item(id, n) => assert_eq!(c.inventory[id as usize], n),
            Output::Tool(i) => assert_eq!(c.tools[i], TOOL_MAX[i]),
            Output::Heal(n) => assert_eq!(c.health, 8 + n),
        }
    }
    let mut bar = original.clone();
    bar.inventory[4] = 16;
    bar.selected = 4;
    assert_eq!(bar.hotbar_id(3), 4);
    assert_eq!(bar.item_count_label(bar.hotbar_id(3)), "16");
    bar.inventory[4] -= 1;
    assert_eq!(bar.item_count_label(4), "15");
    bar.creative = true;
    assert_eq!(bar.item_count_label(4), "INF");
    println!("BRICKRUST_HOTBAR_SELECTED_SAND16_SHARED_INVENTORY_COUNT_PASS");
    let mut heal = original.clone();
    heal.health = 8;
    heal.inventory[6] = 6;
    heal.craft(10).unwrap();
    assert_eq!(heal.health, 14);
    assert_eq!(heal.inventory[6], 3);
    heal.craft(10).unwrap();
    assert_eq!(heal.health, 20);
    heal.inventory[6] = 3;
    assert!(heal.craft(10).is_err());
    assert_eq!(heal.inventory[6], 3);
    println!("BRICKRUST_HERBAL_HEAL_NO_WASTED_MATERIALS_PASS");
    assert!(w.get(-1, Y, 0) == 0);
    println!("BRICKRUST_COLLECT_CRAFT_BENCH_TOOLS_DURABILITY_PLACE_TRANSACTION_HEALTH_PASS");
    Ok(())
}

impl World {
    pub fn mine(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        if self.life.enabled {
            match self.get(p[0], p[1], p[2]) {
                61 => return self.harvest_crop(p),
                60 => return self.mine_farmland(p),
                21 => return self.harvest_grass(p),
                _ => {}
            }
        }
        self.loot_transaction(p.map(|v| v as f32 + 0.5), |w| {
            let n = if crate::tools::active(w).is_some_and(|t| t.kind == crate::tools::Kind::Sword)
            {
                2
            } else {
                1
            };
            let mined = w.get(p[0], p[1], p[2]);
            let result = w.mine_legacy(p)?;
            if !w.creative && w.life.enabled {
                w.gear.earn(match mined {
                    13 => 1,
                    63 | 64 => 3,
                    69 | 72 => 2,
                    _ => 0,
                });
            }
            crate::tools::spend_slot(w, n);
            Ok(result)
        })
    }
    pub fn place(&mut self, p: [i32; 3]) -> Result<(), &'static str> {
        if self.bag.enabled {
            let a = self.bag.active();
            if a.count > 0 && matches!(a.id,126..=137|155..=170|177..=186|201..=206|214..=217|224|231..=239|247..=256|262|263|269|270) {
                return crate::realms::place(self, p);
            }
            if a.count == 0 || a.id > 255 || !crate::content::placeable(a.id as u8) {
                return Err("SELECT A PLACEABLE ITEM");
            }
            self.selected = a.id as u8;
        }
        self.bag_transaction(|w| {
            w.place_legacy(p)?;
            if w.selected == 6 {
                w.set(p[0], p[1], p[2], crate::foliage::PLACED);
            }
            Ok(())
        })
    }
    pub fn craft(&mut self, index: usize) -> Result<&'static str, &'static str> {
        if !self.bag.enabled {
            return self.craft_legacy(index);
        }
        let r = RECIPES.get(index).ok_or("UNKNOWN RECIPE")?;
        if index >= 21 {
            self.can_craft(index)?;
            let mut b = self.bag.clone();
            if !self.creative {
                for (id, n) in r.cost {
                    b.take(*id as u16, *n)?;
                }
            }
            if let Output::Item(id, n) = r.output {
                b.add(crate::bag::Stack {
                    id: id as u16,
                    count: n,
                    wear: crate::registry::initial_wear(id as u16),
                })?;
            } else {
                return Err("UNSUPPORTED OUTPUT");
            }
            self.bag = b;
            self.sync_bag();
            self.dirty = true;
            return Ok(r.name);
        }
        let before = self.clone();
        if let Output::Tool(i) = r.output {
            self.tools[i] = 0;
        }
        let result = self.craft_legacy(index).and_then(|message| {
            if let Output::Tool(i) = r.output {
                self.tools = before.tools;
                self.bag.add(crate::bag::Stack {
                    id: 240 + i as u16,
                    count: 1,
                    wear: TOOL_MAX[i],
                })?;
            }
            self.bag_reconcile(&before)?;
            Ok(message)
        });
        if result.is_err() {
            *self = before;
        }
        result
    }
}
