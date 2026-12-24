//! Native farming vertical slice. Growth/light/loot tuning is provisional, not a Bedrock oracle.
use crate::{
    bag::Stack,
    world::{World, X, Y, Z},
    world_life::{Crop, LOOT_LIMIT, MAX_FIELDS},
};
pub const FARMLAND: u8 = 60;
pub const PLANT: u8 = 61;
fn seed(kind: u8) -> u16 {
    match kind {
        1 => 75,
        2 => 76,
        3 => 77,
        4 => 187,
        5 => 197,
        6 => 198,
        _ => 88,
    }
}
fn produce(kind: u8) -> u16 {
    match kind {
        1 => 75,
        2 => 76,
        3 => 77,
        4 => 187,
        5 => 197,
        6 => 198,
        _ => 66,
    }
}
pub fn texture(w: &World, p: [i32; 3]) -> usize {
    let (kind, stage) = w
        .life
        .crops
        .iter()
        .find(|c| c.p == p)
        .map(|c| (c.kind, c.stage))
        .unwrap_or((0, 7));
    if kind >= 3 {
        return 352
            + (kind as usize - 3) * 4
            + if stage == 7 {
                3
            } else {
                (stage as usize / 2).min(2)
            };
    }
    128 + 104
        + if kind == 0 {
            stage as usize
        } else {
            8 + (kind as usize - 1) * 4
                + if stage == 7 {
                    3
                } else {
                    (stage as usize / 2).min(2)
                }
        }
}
pub fn height(w: &World, p: [i32; 3]) -> f32 {
    let (k, s) = w
        .life
        .crops
        .iter()
        .find(|c| c.p == p)
        .map(|c| (c.kind, c.stage))
        .unwrap_or((0, 7));
    if k >= 3 {
        0.18 + 0.093 * s as f32
    } else {
        crate::farm_texture_data::HEIGHTS[k as usize][s as usize]
    }
}
fn edit(v: &mut Vec<[i32; 2]>, p: [i32; 3]) {
    for (dx, dz) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
        let q = [(p[0] + dx) / 16, (p[2] + dz) / 16];
        if q[0] >= 0 && q[0] < X / 16 && q[1] >= 0 && q[1] < Z / 16 && !v.contains(&q) {
            v.push(q);
        }
    }
}
impl World {
    pub fn validate_farming_world(&self) -> Result<(), &'static str> {
        if !self.life.enabled {
            return Ok(());
        }
        self.life.validate()?;
        if self.blocks.iter().filter(|b| **b == FARMLAND).count() != self.life.soils.len()
            || self.blocks.iter().filter(|b| **b == PLANT).count() != self.life.crops.len()
        {
            return Err("ORPHAN FARM BLOCK");
        }
        for s in &self.life.soils {
            if self.get(s.p[0], s.p[1], s.p[2]) != FARMLAND {
                return Err("FARMLAND STATE MISMATCH");
            }
        }
        for c in &self.life.crops {
            if self.get(c.p[0], c.p[1], c.p[2]) != PLANT
                || !self
                    .life
                    .soils
                    .iter()
                    .any(|s| s.p == [c.p[0], c.p[1] - 1, c.p[2]])
            {
                return Err("CROP SUPPORT MISMATCH");
            }
        }
        Ok(())
    }
    fn farm_random(&self, p: [i32; 3]) -> u32 {
        (self.seed as u32)
            .wrapping_add(self.life.next.wrapping_mul(0x9e3779b9))
            .rotate_left((p[0] + p[2]) as u32 % 32)
            ^ p[1] as u32
    }
    pub fn farm_can_use(&self, p: [i32; 3]) -> bool {
        if !self.life.enabled {
            return false;
        }
        let id = self.get(p[0], p[1], p[2]);
        let held = self.bag.active().id;
        crate::tools::is_hoe(held) && matches!(id, 1 | 2 | 66 | FARMLAND)
            || matches!(held, 88 | 75 | 76 | 77 | 187 | 197 | 198)
                && id == FARMLAND
                && self.get(p[0], p[1] + 1, p[2]) == 0
            || held == 91 && id == PLANT
    }
    fn use_active(&mut self, damage: bool) {
        if self.creative {
            return;
        }
        let s = &mut self.bag.slots[self.bag.hotbar as usize];
        if damage {
            s.wear = s.wear.saturating_sub(1);
            if s.wear == 0 {
                *s = Stack::default();
            }
        } else {
            s.count -= 1;
            if s.count == 0 {
                *s = Stack::default();
            }
        }
        self.sync_bag();
        self.dirty = true;
    }
    pub fn farm_use(&mut self, p: [i32; 3]) -> Result<(&'static str, [i32; 3]), &'static str> {
        if !self.farm_can_use(p) {
            return Err("NO FARM ACTION");
        }
        let held = self.bag.active().id;
        if crate::tools::is_hoe(held) {
            if self.get(p[0], p[1], p[2]) == FARMLAND {
                return Ok(("ALREADY TILLED", p));
            }
            if self.get(p[0], p[1] + 1, p[2]) != 0 {
                return Err("CLEAR ABOVE SOIL FIRST");
            }
            if self.life.soils.len() >= MAX_FIELDS {
                return Err("FARMLAND LIMIT");
            }
            if !self.set(p[0], p[1], p[2], FARMLAND) {
                return Err("CANNOT TILL HERE");
            }
            self.use_active(true);
            return Ok(("SOIL TILLED", p));
        }
        if held == 91 {
            let index = self
                .life
                .crops
                .iter()
                .position(|c| c.p == p)
                .ok_or("NO CROP")?;
            if self.life.crops[index].stage == 7 {
                return Err("CROP MATURE");
            }
            let n = 2 + (self.farm_random(p) % 4) as u8;
            self.life.next = self.life.next.saturating_add(1);
            let c = &mut self.life.crops[index];
            c.stage = (c.stage + n).min(7);
            c.growth = 0.;
            self.use_active(false);
            if self.leaf_fx.len() >= 8 {
                self.leaf_fx.remove(0);
            }
            self.leaf_fx
                .push((p.map(|v| v as f32 + 0.5), self.game_time));
            return Ok(("CROP FERTILIZED", p));
        }
        let pos = [p[0], p[1] + 1, p[2]];
        if pos[1] >= Y - 1 || self.life.crops.len() >= MAX_FIELDS {
            return Err("CROP LIMIT");
        }
        let kind = match held {
            75 => 1,
            76 => 2,
            77 => 3,
            187 => 4,
            197 => 5,
            198 => 6,
            _ => 0,
        };
        self.life.crops.push(Crop {
            p: pos,
            kind,
            stage: 0,
            growth: 0.,
        });
        if !self.set(pos[0], pos[1], pos[2], PLANT) {
            self.life.crops.retain(|c| c.p != pos);
            return Err("CANNOT PLANT HERE");
        }
        self.use_active(false);
        Ok(("CROP PLANTED", pos))
    }
    pub fn harvest_crop(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        let c = self
            .life
            .crops
            .iter()
            .find(|c| c.p == p)
            .ok_or("NO CROP")?
            .clone();
        let r = self.farm_random(p);
        let mut next = self.life.clone();
        next.next = next.next.saturating_add(1);
        if !self.creative {
            let rewards = if c.stage < 7 {
                vec![Stack {
                    id: seed(c.kind),
                    count: 1,
                    wear: 0,
                }]
            } else if c.kind == 0 {
                vec![
                    Stack {
                        id: 66,
                        count: 1,
                        wear: 0,
                    },
                    Stack {
                        id: 88,
                        count: 1 + (r % 3) as u16,
                        wear: 0,
                    },
                ]
            } else {
                vec![Stack {
                    id: produce(c.kind),
                    count: 2 + (r % 4) as u16,
                    wear: 0,
                }]
            };
            for s in rewards {
                next.spawn(
                    s,
                    [p[0] as f32 + 0.5, p[1] as f32 + 0.2, p[2] as f32 + 0.5],
                    [0., 2., 0.],
                    0.5,
                    LOOT_LIMIT,
                )?;
            }
        }
        next.crops.retain(|c| c.p != p);
        self.life = next;
        self.set(p[0], p[1], p[2], 0);
        self.dirty = true;
        Ok(if c.stage == 7 {
            produce(c.kind) as u8
        } else {
            seed(c.kind) as u8
        })
    }
    pub fn harvest_grass(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        let r = self.farm_random(p);
        let mut next = self.life.clone();
        next.next = next.next.saturating_add(1);
        let gives = !self.creative && r % 8 == 0;
        if gives {
            next.spawn(
                Stack {
                    id: 88,
                    count: 1,
                    wear: 0,
                },
                p.map(|v| v as f32 + 0.5),
                [0., 2., 0.],
                0.5,
                LOOT_LIMIT,
            )?;
        }
        self.life = next;
        self.set(p[0], p[1], p[2], 0);
        self.dirty = true;
        Ok(if gives { 88 } else { 0 })
    }
    pub fn mine_farmland(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        if self.get(p[0], p[1] + 1, p[2]) == PLANT {
            return Err("HARVEST CROP FIRST");
        }
        self.loot_transaction(p.map(|v| v as f32 + 0.5), |w| {
            if !w.set(p[0], p[1], p[2], 0) {
                return Err("CANNOT MINE HERE");
            }
            if !w.creative {
                w.inventory[2] += 1;
            }
            Ok(2)
        })
    }
    fn soil_water(&self, p: [i32; 3]) -> bool {
        if self.raining && !self.sheltered([p[0] as f32 + 0.5, p[1] as f32 + 1., p[2] as f32 + 0.5])
        {
            return true;
        }
        for y in p[1]..=p[1] + 1 {
            for z in p[2] - 4..=p[2] + 4 {
                for x in p[0] - 4..=p[0] + 4 {
                    if crate::water::is(self.get(x, y, z)) {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn tick_farming(&mut self, dt: f32) -> Vec<[i32; 2]> {
        let mut edits = vec![];
        if !self.life.enabled || !dt.is_finite() || dt <= 0. {
            return edits;
        }
        self.life.growth_clock += dt.min(0.05);
        if self.life.growth_clock + 0.000001 < 1. {
            return edits;
        }
        self.life.growth_clock = (self.life.growth_clock - 1.).max(0.);
        self.tick_herd();
        let mut soils = std::mem::take(&mut self.life.soils);
        let mut kept = Vec::with_capacity(soils.len());
        for mut soil in soils.drain(..) {
            if self.get(soil.p[0], soil.p[1], soil.p[2]) != FARMLAND {
                continue;
            }
            let old = soil.moisture;
            if self.soil_water(soil.p) {
                soil.moisture = 7;
                soil.dry = 0.;
            } else {
                soil.dry += 1.;
                if soil.dry >= 10. {
                    soil.dry = 0.;
                    soil.moisture = soil.moisture.saturating_sub(1);
                    if soil.moisture == 0
                        && !self
                            .life
                            .crops
                            .iter()
                            .any(|c| c.p == [soil.p[0], soil.p[1] + 1, soil.p[2]])
                    {
                        self.set(soil.p[0], soil.p[1], soil.p[2], 2);
                        edit(&mut edits, soil.p);
                        continue;
                    }
                }
            }
            if old != soil.moisture {
                edit(&mut edits, soil.p);
            }
            kept.push(soil);
        }
        self.life.soils = kept;
        let mut crops = std::mem::take(&mut self.life.crops);
        for c in &mut crops {
            if c.stage == 7
                || (c.p[0] as f32 - self.player[0]).hypot(c.p[2] as f32 - self.player[2]) > 48.
            {
                continue;
            }
            let daylight = self.game_time < 300.
                && !self.sheltered([
                    c.p[0] as f32 + 0.5,
                    c.p[1] as f32 + 0.2,
                    c.p[2] as f32 + 0.5,
                ]);
            let lamp = self.lights.iter().any(|l| {
                (l[0] - c.p[0]).abs() + (l[1] - c.p[1]).abs() + (l[2] - c.p[2]).abs() <= 5
            });
            if !daylight && !lamp {
                continue;
            }
            let wet = self
                .life
                .soils
                .iter()
                .find(|s| s.p == [c.p[0], c.p[1] - 1, c.p[2]])
                .is_some_and(|s| s.moisture > 0);
            c.growth += 1.;
            let target = if c.kind >= 3 {
                if wet {
                    18.
                } else {
                    36.
                }
            } else if wet {
                60.
            } else {
                120.
            };
            if c.growth >= target {
                c.growth = 0.;
                c.stage += 1;
                edit(&mut edits, c.p);
            }
        }
        self.life.crops = crops;
        self.dirty = true;
        edits
    }
}

pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    fn stack(id: u16, n: u16) -> Stack {
        Stack {
            id,
            count: n,
            wear: crate::registry::initial_wear(id),
        }
    }
    fn arena() -> World {
        let mut w = crate::v010::arena();
        w.creative = false;
        w.bag = crate::bag::Bag::default();
        w.bag.enabled = true;
        w.sync_bag();
        w.enable_life();
        w.game_time = 100.;
        w.raining = false;
        w
    }
    fn held(w: &mut World, id: u16, n: u16) {
        w.bag.slots[0] = stack(id, n);
        w.bag.hotbar = 0;
        w.sync_bag();
    }
    fn seconds(w: &mut World, n: usize) {
        for _ in 0..n * 20 {
            w.tick_farming(0.05);
        }
    }
    let p = [62, 10, 60];
    let c = [62, 11, 60];
    let mut w = arena();
    w.set(58, 10, 60, 9);
    w.bag.add(stack(8, 2)).unwrap();
    w.bag.add(stack(15, 2)).unwrap();
    w.sync_bag();
    w.craft(37).unwrap();
    assert_eq!(w.bag.total(8), 0);
    assert_eq!(w.bag.total(15), 0);
    assert_eq!(w.bag.slots.iter().find(|s| s.id == 90).unwrap().wear, 60);
    let mut g = crate::crafting_grid::Grid::default();
    for i in [0, 1] {
        g.cells[i] = stack(8, 1);
    }
    for i in [4, 7] {
        g.cells[i] = stack(15, 1);
    }
    assert_eq!(g.recipe(3), Some(37));
    assert_eq!(g.output(3), Some(stack(90, 1)));
    assert_eq!(g.output(2), None);
    g = Default::default();
    g.cells[4] = stack(35, 1);
    assert_eq!(g.recipe(2), Some(38));
    assert_eq!(g.output(2), Some(stack(91, 3)));
    w.set(p[0], p[1], p[2], 2);
    held(&mut w, 90, 1);
    w.farm_use(p).unwrap();
    assert_eq!(w.get(p[0], p[1], p[2]), 60);
    assert_eq!(w.bag.active().wear, 59);
    w.farm_use(p).unwrap();
    assert_eq!(w.bag.active().wear, 59);
    held(&mut w, 88, 2);
    w.farm_use(p).unwrap();
    assert_eq!(w.bag.active().count, 1);
    assert_eq!(w.life.crops[0].stage, 0);
    assert!(!w.set(p[0], p[1], p[2], 2));
    assert!(!w.set(65, 11, 60, 61));
    assert!(w.ray([62.5, 11.03, 58.5], [0., 0., 1.]).is_some());
    assert!(w.ray([62.5, 11.9, 58.5], [0., 0., 1.]).is_none());
    w.set(66, 10, 60, 23);
    assert!(w.soil_water(p));
    w.set(66, 10, 60, 0);
    w.set(67, 10, 60, 23);
    assert!(!w.soil_water(p));
    w.set(67, 10, 60, 0);
    w.set(66, 10, 60, 23);
    seconds(&mut w, 1);
    assert_eq!(w.life.soils[0].moisture, 7);
    w.life.crops[0].growth = 59.;
    seconds(&mut w, 1);
    assert_eq!(w.life.crops[0].stage, 1);
    w.game_time = 400.;
    let before = w.life.crops[0].clone();
    seconds(&mut w, 3);
    assert_eq!(w.life.crops[0], before);
    w.set(63, 11, 60, 20);
    seconds(&mut w, 1);
    assert_eq!(w.life.crops[0].growth, before.growth + 1.);
    held(&mut w, 91, 8);
    while w.life.crops[0].stage < 7 {
        w.farm_use(c).unwrap();
    }
    let bag = w.bag.clone();
    assert!(w.farm_use(c).is_err());
    assert_eq!(w.bag, bag);
    let path = dir.join("v019-farm-world.bin");
    w.save(&path)?;
    let mut r = World::load(&path)?;
    assert_eq!(r.life, w.life);
    assert_eq!(r.bag, w.bag);
    assert_eq!(r.get(62, 11, 60), 61);
    r.bag.slots.fill(stack(3, 64));
    r.sync_bag();
    let oldbag = r.bag.clone();
    r.mine(c).unwrap();
    assert_eq!(r.bag, oldbag);
    assert_eq!(r.get(62, 11, 60), 0);
    assert!(r.life.crops.is_empty());
    assert!(r.life.drops.iter().any(|d| d.stack.id == 66));
    assert!(r.life.drops.iter().any(|d| d.stack.id == 88));
    r.validate_farming_world().unwrap();
    r.bag = crate::bag::Bag::default();
    r.bag.enabled = true;
    r.sync_bag();
    r.player = [62.5, 11., 60.5, 0., 0.];
    for _ in 0..60 {
        r.tick_loose_items(0.05);
    }
    assert_eq!(r.bag.total(66), 1);
    assert!(r.bag.total(88) >= 1);
    for (kind, id) in [(1, 75), (2, 76)] {
        let mut a = arena();
        a.set(62, 10, 60, 60);
        held(&mut a, id, 3);
        a.farm_use(p).unwrap();
        assert_eq!(a.life.crops[0].kind, kind);
        assert_eq!(a.bag.total(id), 2);
        a.life.crops[0].stage = 7;
        a.harvest_crop(c).unwrap();
        assert!(a
            .life
            .drops
            .iter()
            .any(|d| d.stack.id == id && d.stack.count >= 2));
        a.save(&path)?;
        assert_eq!(World::load(&path)?.life, a.life);
    }
    let mut full = arena();
    full.set(62, 10, 60, 60);
    held(&mut full, 88, 1);
    full.farm_use(p).unwrap();
    full.life.crops[0].stage = 7;
    for i in 0..LOOT_LIMIT {
        full.life
            .spawn(
                stack(2, 64),
                [20. + (i % 16) as f32 * 2., 10., 20. + (i / 16) as f32 * 2.],
                [0.; 3],
                0.,
                LOOT_LIMIT,
            )
            .unwrap();
    }
    let before = (full.life.clone(), full.bag.clone());
    assert!(full.mine(c).is_err());
    assert_eq!((full.life.clone(), full.bag.clone()), before);
    assert_eq!(full.get(62, 11, 60), 61);
    let mut dry = arena();
    dry.set(62, 10, 60, 60);
    seconds(&mut dry, 10);
    assert_eq!(dry.get(62, 10, 60), 2);
    assert!(dry.life.soils.is_empty());
    dry.validate_farming_world().unwrap();
    let mut rain = arena();
    rain.raining = true;
    rain.set(62, 10, 60, 60);
    seconds(&mut rain, 1);
    assert_eq!(rain.life.soils[0].moisture, 7);
    rain.set(62, 12, 60, 3);
    assert!(!rain.soil_water(p));
    let mut grass = arena();
    for _ in 0..64 {
        grass.set(62, 10, 60, 21);
        grass.mine(p).unwrap();
    }
    assert!(grass.life.drops.iter().any(|d| d.stack.id == 88));
    let mut water = arena();
    water.set(62, 10, 60, 60);
    held(&mut water, 75, 1);
    water.farm_use(p).unwrap();
    water.set(62, 12, 60, 23);
    for _ in 0..20 {
        water.tick_fluids(0.25);
    }
    assert!(crate::water::is(water.get(62, 11, 60)));
    assert!(water.life.crops.is_empty());
    assert!(water.life.drops.iter().any(|d| d.stack.id == 75));
    water.validate_farming_world().unwrap();
    let mut cap = arena();
    for i in 0..MAX_FIELDS {
        assert!(cap.set(40 + (i % 16) as i32, 10, 40 + (i / 16) as i32, 60));
    }
    assert!(!cap.set(70, 10, 70, 60));
    assert_eq!(cap.get(70, 10, 70), 0);
    cap.validate_farming_world().unwrap();

    held(&mut cap, 60, 2);
    let before = cap.bag.clone();
    assert!(cap.place([70, 10, 70]).is_err());
    assert_eq!(cap.bag, before);
    assert_eq!(cap.get(70, 10, 70), 0);
    let mut edge = arena();
    edge.creative = true;
    held(&mut edge, 60, 1);
    edge.set(70, Y - 2, 70, 3);
    edge.place([70, Y - 1, 70]).unwrap();
    edge.save(&path)?;
    assert_eq!(World::load(&path)?.get(70, Y - 1, 70), 60);
    edge.validate_farming_world().unwrap();
    let original = std::fs::read(&path)?;
    r.life.crops.push(Crop {
        p: c,
        kind: 0,
        stage: 8,
        growth: 0.,
    });
    assert!(r.save(&path).is_err());
    assert_eq!(std::fs::read(&path)?, original);
    let mut f = crate::containers::Furnace::default();
    f.insert(0, &mut stack(76, 2), 2).unwrap();
    f.insert(1, &mut stack(14, 1), 1).unwrap();
    for _ in 0..200 {
        f.tick().unwrap();
    }
    assert_eq!(f.output, stack(89, 1));
    let mut reopened = crate::containers::Furnace::decode(&f.encode().unwrap()).unwrap();
    for _ in 0..200 {
        reopened.tick().unwrap();
    }
    assert_eq!(reopened.output, stack(89, 2));
    assert_eq!(crate::survival::food_profile(89), Some((5, 6.)));
    let mut bread = arena();
    bread.set(58, 10, 60, 9);
    bread.bag.add(stack(66, 3)).unwrap();
    bread.sync_bag();
    bread.craft(33).unwrap();
    assert_eq!(bread.bag.total(66), 0);
    assert_eq!(bread.bag.total(67), 1);
    println!("V019_FARM_HOE_WEAR_GRID_PLANT3_HYDRATE_LIGHT_GROW_FERTILIZE_RAY_HARVEST_PICKUP_FULLBAG_CAP_ROLLBACK_GRASS_WATER_SAVE15_BREAD_BAKED_POTATO_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.bag = crate::bag::Bag::default();
    w.bag.enabled = true;
    w.game_time = 100.;
    w.raining = false;
    w.player = [60.5, 10., 65.5, 0., -0.3];
    w.spawn = [68.5, 10., 65.5];
    settings.rain = false;
    settings.third_person = false;
    settings.front_camera = false;
    let id = match name {
        "till" => 90,
        "plantcarrot" => 75,
        "plantpotato" => 76,
        "fertilize" => 91,
        "throw" => 241,
        _ => 0,
    };
    if id != 0 {
        w.bag.slots[0] = Stack {
            id,
            count: if matches!(id, 90 | 241) { 1 } else { 8 },
            wear: crate::registry::initial_wear(id),
        };
    }
    if !matches!(name, "pickup" | "throw" | "death" | "reload" | "gallery") {
        w.set(60, 10, 62, if name == "till" { 2 } else { 60 });
        if matches!(name, "fertilize" | "harvest") {
            w.life.crops.push(Crop {
                p: [60, 11, 62],
                kind: 0,
                stage: if name == "harvest" { 7 } else { 0 },
                growth: 0.,
            });
            w.set(60, 11, 62, 61);
            w.player[4] = if name == "harvest" { -0.1 } else { -0.2 };
        }
    }
    if name == "pickup" {
        w.life
            .spawn(
                Stack {
                    id: 64,
                    count: 12,
                    wear: 0,
                },
                [60.5, 10.2, 65.5],
                [0.; 3],
                0.5,
                LOOT_LIMIT,
            )
            .unwrap();
    }
    if name == "death" {
        w.health = 1;
        w.player[1] = 28.;
        w.bag.slots[0] = Stack {
            id: 241,
            count: 1,
            wear: 17,
        };
        w.bag.slots[1] = Stack {
            id: 64,
            count: 16,
            wear: 0,
        };
    }
    if name == "gallery" {
        for kind in 0..3 {
            for stage in 0..8 {
                let p = [56 + stage, 10, 59 + kind as i32 * 2];
                w.set(p[0], p[1], p[2], 60);
                w.life.soils.last_mut().unwrap().moisture = 7;
                let c = [p[0], 11, p[2]];
                w.life.crops.push(Crop {
                    p: c,
                    kind,
                    stage: stage as u8,
                    growth: 0.,
                });
                w.set(c[0], c[1], c[2], 61);
            }
        }
        w.player = [60., 13., 69., 0., -0.55];
        w.creative = true;
    }
    w.sync_bag();
    println!("V019_FARM_FIXTURE {}", name);
}
