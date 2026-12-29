use crate::world::{World, VOLUME, X, Y, Z};
use std::collections::VecDeque;
pub fn washable(id: u8) -> bool {
    matches!(id, 20..=22 | 61)
}
fn traversable(id: u8) -> bool {
    id == 0 || washable(id) || is(id) && id != 23
}
pub fn is(id: u8) -> bool {
    id == 23 || (29..=43).contains(&id)
}
pub fn level(id: u8) -> u8 {
    if id == 23 || id == 46 {
        0
    } else if is(id) {
        id - 28
    } else {
        255
    }
}
pub fn id(level: u8) -> u8 {
    if level == 0 {
        23
    } else {
        28 + level.min(15)
    }
}
pub fn height(id: u8) -> f32 {
    let n = level(id);
    if n >= 8 {
        1.
    } else {
        (8. - n as f32) / 9.
    }
}
#[derive(Clone)]
pub struct Fluid {
    q: VecDeque<u32>,
    bits: Vec<u8>,
    pub elapsed: f32,
    pub processed: u64,
}
impl Default for Fluid {
    fn default() -> Self {
        Self {
            q: VecDeque::new(),
            bits: vec![0; (VOLUME + 7) / 8],
            elapsed: 0.,
            processed: 0,
        }
    }
}
impl Fluid {
    pub fn enqueue(&mut self, p: [i32; 3]) {
        if !World::inside(p[0], p[1], p[2]) || p[1] == 0 {
            return;
        }
        let i = World::index(p[0], p[1], p[2]);
        let mask = 1 << (i % 8);
        if self.bits[i / 8] & mask == 0 {
            self.bits[i / 8] |= mask;
            self.q.push_back(i as u32)
        }
    }
    pub fn around(&mut self, p: [i32; 3]) {
        self.enqueue(p);
        for d in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            self.enqueue([p[0] + d[0], p[1] + d[1], p[2] + d[2]])
        }
    }
    pub fn pending(&self) -> usize {
        self.q.len()
    }
}
impl World {
    pub fn seed_fluids(&mut self) {
        self.fluid = Fluid::default();
        self.lights.clear();
        for y in 1..Y {
            for z in 0..Z {
                for x in 0..X {
                    if matches!(self.get(x, y, z), 10 | 20 | 75 | 76 | 126 | 131 | 146 | 153 | 154)
                        && self.lights.len() < 2048
                    {
                        self.lights.push([x, y, z]);
                    }
                    // A stable source only spreads down or sideways. Do not seed the whole ocean.
                    if self.get(x, y, z) == 23
                        && ![(0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)]
                            .iter()
                            .any(|&(dx, dy, dz)| {
                                let (a, b, c) = (x + dx, y + dy, z + dz);
                                World::inside(a, b, c)
                                    && (self.get(a, b, c) == 0 || washable(self.get(a, b, c)))
                            })
                    {
                        continue;
                    }
                    if is(self.get(x, y, z)) || self.get(x, y, z) == 46 {
                        self.fluid.around([x, y, z])
                    }
                }
            }
        }
    }
    pub fn water_at(&self, p: [f32; 3]) -> bool {
        let c = p.map(|v| v.floor() as i32);
        let b = self.get(c[0], c[1], c[2]);
        (is(b) || b == 46)
            && (b != 46 || p[1] - c[1] as f32 >= 0.5)
            && p[1] - (c[1] as f32)
                < if is(self.get(c[0], c[1] + 1, c[2])) {
                    1.
                } else {
                    height(b)
                }
    }
    pub fn tick_fluids(&mut self, dt: f32) -> Vec<[i32; 2]> {
        self.fluid.elapsed += dt.min(0.25);
        if self.fluid.elapsed < 0.25 {
            return vec![];
        }
        self.fluid.elapsed -= 0.25;
        let n = self.fluid.q.len().min(512);
        let mut edits = Vec::new();
        for _ in 0..n {
            let i = self.fluid.q.pop_front().unwrap() as usize;
            self.fluid.bits[i / 8] &= !(1 << (i % 8));
            self.fluid.processed += 1;
            let p = [
                (i % (X as usize)) as i32,
                (i / ((X * Z) as usize)) as i32,
                ((i / (X as usize)) % (Z as usize)) as i32,
            ];
            let [x, y, z] = p;
            let old = self.get(x, y, z);
            if old != 0 && !washable(old) && !is(old) {
                continue;
            }
            if old == 23 {
                continue;
            }
            let above = self.get(x, y + 1, z);
            let mut desired = 255;
            let mut sources = 0;
            if is(above) {
                desired = 8
            } else {
                for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                    let v = self.get(x + dx, y, z + dz);
                    if !is(v) && v != 46 {
                        continue;
                    }
                    if v == 23 || v == 46 {
                        sources += 1
                    }
                    let below = self.get(x + dx, y - 1, z + dz);
                    if (matches!(v, 23 | 46)
                        || below != 0 && (crate::content::solid(below) || below == 23))
                        && flows_toward(self, [x + dx, y, z + dz], p)
                    {
                        let l = level(v);
                        desired = desired.min(if l >= 8 { 1 } else { l + 1 })
                    }
                }
                if sources >= 2
                    && (crate::content::solid(self.get(x, y - 1, z)) || self.get(x, y - 1, z) == 23)
                {
                    desired = 0
                }
                if desired > 7 {
                    desired = 255
                }
            }
            let new = if desired == 255 { 0 } else { id(desired) };
            if old != new && (!washable(old) || is(new)) {
                if washable(old) && !self.creative {
                    if self.life.enabled && old == 61 {
                        if self.harvest_crop(p).is_err() {
                            self.fluid.enqueue(p);
                            continue;
                        }
                    } else if self.life.enabled {
                        if self
                            .life
                            .spawn(
                                crate::bag::Stack {
                                    id: old as u16,
                                    count: 1,
                                    wear: 0,
                                },
                                p.map(|v| v as f32 + 0.5),
                                [0., 2., 0.],
                                0.5,
                                crate::world_life::LOOT_LIMIT,
                            )
                            .is_err()
                        {
                            self.fluid.enqueue(p);
                            continue;
                        }
                    } else if self.bag.enabled {
                        if self
                            .bag
                            .add(crate::bag::Stack {
                                id: old as u16,
                                count: 1,
                                wear: 0,
                            })
                            .is_err()
                        {
                            self.fluid.enqueue(p);
                            continue;
                        }
                        self.sync_bag();
                    } else if self.inventory[old as usize] < crate::content::STACK_MAX {
                        self.inventory[old as usize] += 1;
                    } else {
                        self.fluid.enqueue(p);
                        continue;
                    }
                }
                self.set(x, y, z, new);
                if is(new) {
                    for rc in crate::forge::react_around(self, [x, y, z]) {
                        if !edits.contains(&rc) {
                            edits.push(rc);
                        }
                    }
                }
                let c = [x / 16, z / 16];
                if !edits.contains(&c) {
                    edits.push(c)
                }
                for [dx, dz] in [[-1, 0], [1, 0], [0, -1], [0, 1]] {
                    let cc = [(x + dx) / 16, (z + dz) / 16];
                    if !edits.contains(&cc) {
                        edits.push(cc);
                    }
                }
            }
        }
        edits
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = World::generate(4040);
    w.blocks.fill(0);
    w.objects.clear();
    w.actors.clear();
    w.fluid = Fluid::default();
    for z in 30..53 {
        for x in 30..53 {
            w.set(x, 9, z, 3);
        }
    }
    w.set(41, 10, 41, 23);
    for _ in 0..80 {
        w.tick_fluids(0.25);
    }
    assert_eq!(w.get(41, 10, 41), 23);
    assert!(is(w.get(42, 10, 41)));
    assert_eq!(w.get(49, 10, 41), 0);
    assert!(w.water_at([41.5, 10.1, 41.5]));
    assert!(!w.water_at([41.5, 10.95, 41.5]));
    w.set(41, 11, 41, 23);
    assert!(w.water_at([41.5, 10.95, 41.5]));
    w.set(41, 11, 41, 0);
    assert!(!w.water_at([41.5, 10.95, 41.5]));
    println!("V024_STACKED_WATER_FULL_VOLUME_NO_AIR_GAP_PASS");
    let path = dir.join("water-world.bin");
    w.save(&path)?;
    let mut load = World::load(&path)?;
    assert_eq!(load.blocks, w.blocks);
    assert_eq!(load.fluid.encode(), w.fluid.encode());
    w.set(41, 10, 41, 0);
    for _ in 0..160 {
        w.tick_fluids(0.25);
    }
    assert!(!is(w.get(42, 10, 41)));
    w.set(35, 14, 35, 23);
    for _ in 0..50 {
        w.tick_fluids(0.25);
    }
    assert!(is(w.get(35, 11, 35)));
    assert!(level(w.get(35, 11, 35)) >= 8);
    w.set(45, 10, 45, 23);
    w.set(47, 10, 45, 23);
    for _ in 0..50 {
        w.tick_fluids(0.25);
    }
    assert_eq!(w.get(46, 10, 45), 23);
    let mut dam = load.clone();
    dam.creative = true;
    dam.selected = 3;
    dam.player = [50.5, 30., 50.5, 0., 0.];
    assert!(is(dam.get(42, 10, 41)));
    dam.place([42, 10, 41]).unwrap();
    assert_eq!(dam.get(42, 10, 41), 3);
    dam.save(&dir.join("dam-world.bin"))?;
    assert_eq!(World::load(&dir.join("dam-world.bin"))?.get(42, 10, 41), 3);
    let before = load.blocks.clone();
    load.creative = false;
    assert!(load.mine([42, 10, 41]).is_err());
    assert_eq!(load.blocks, before);
    let mut craft = World::generate(4040);
    craft.player = [48.5, 30., 48.5, 0., 0.];
    craft.set(49, 30, 48, 9);
    craft.inventory[8] = 9;
    craft.inventory[29] = 3;
    craft.craft(13).unwrap();
    assert_eq!(craft.inventory[18], 1);
    assert_eq!(craft.inventory[29], 0);
    craft.craft(14).unwrap();
    assert_eq!(craft.inventory[19], 3);
    craft.creative = false;
    craft.actors[4].kind = 4;
    craft.actors[4].health = 1;
    craft.strike(4).unwrap();
    assert_eq!(craft.inventory[29], 1);
    craft.save(&dir.join("wool-world.bin"))?;
    assert_eq!(World::load(&dir.join("wool-world.bin"))?.inventory[29], 1);
    craft.player = [45.5, 30., 45.5, 0., 0.];
    craft.set(45, 31, 45, 23);
    craft.oxygen = 1.;
    craft.tick_breath(0.5);
    craft.fluid.elapsed = 0.125;
    craft.save(&dir.join("air-world.bin"))?;
    let mut air = World::load(&dir.join("air-world.bin"))?;
    assert_eq!(air.oxygen, 0.5);
    assert_eq!(air.fluid.elapsed, 0.125);
    for _ in 0..6 {
        air.tick_breath(0.5);
    }
    assert!(air.health < craft.health);
    air.player[0] += 2.;
    air.tick_breath(1.);
    assert!(air.oxygen > 0.);
    println!("BRICKRUST_OXYGEN_DROWN_RECOVER_TIMER_SAVE_REOPEN_PASS");
    println!("BRICKRUST_V09_WOOL_BED3PLANKS_DOOR3_ANIMAL_LOOT_SAVE_PASS");
    println!("BRICKRUST_WATER_SOURCE_LEVEL_FALL_RETRACT_REGENERATE_SAVE_REOPEN_PASS");
    Ok(())
}

pub fn corner(w: &World, x: i32, y: i32, z: i32, cx: i32, cz: i32) -> f32 {
    let mut sum = 0.;
    let mut weight = 0.;
    for zz in z + cz - 1..=z + cz {
        for xx in x + cx - 1..=x + cx {
            let b = w.get(xx, y, zz);
            if is(b) {
                if is(w.get(xx, y + 1, zz)) {
                    return 1.;
                }
                let n = if level(b) == 0 || level(b) >= 8 {
                    10.
                } else {
                    1.
                };
                sum += height(b) * n;
                weight += n;
            }
        }
    }
    if weight == 0. {
        0.
    } else {
        sum / weight
    }
}

impl World {
    pub fn tick_breath(&mut self, dt: f32) -> bool {
        let submerged = self.water_at([self.player[0], self.player[1] + 1.62, self.player[2]]);
        if self.creative {
            self.oxygen = 15.;
            self.drown_clock = 0.;
            return false;
        }
        if submerged {
            self.oxygen = (self.oxygen - dt).max(0.);
            self.dirty = true;
            if self.oxygen == 0. {
                self.drown_clock += dt;
                if self.drown_clock >= 2. {
                    self.drown_clock -= 2.;
                    self.health = self.health.saturating_sub(2);
                    if self.health == 0 {
                        self.return_home();
                        self.oxygen = 15.;
                        self.drown_clock = 0.;
                    }
                    return true;
                }
            }
        } else if self.oxygen < 15. {
            self.oxygen = (self.oxygen + dt * 4.).min(15.);
            self.drown_clock = 0.;
            self.dirty = true;
        }
        false
    }
}

impl Fluid {
    pub fn encode(&self) -> Vec<u8> {
        let mut b = b"BRKFLOW1".to_vec();
        b.extend_from_slice(&(self.q.len() as u32).to_le_bytes());
        b.extend_from_slice(&self.processed.to_le_bytes());
        for i in &self.q {
            b.extend_from_slice(&i.to_le_bytes())
        }
        b
    }
    pub fn restore(&mut self, b: &[u8]) -> Result<(), &'static str> {
        self.restore_dimensions(b, X as usize, Z as usize)
    }
    pub fn restore_dimensions(
        &mut self,
        b: &[u8],
        old_x: usize,
        old_z: usize,
    ) -> Result<(), &'static str> {
        let old_volume = old_x * old_z * Y as usize;
        if b.len() < 20 || &b[..8] != b"BRKFLOW1" {
            return Err("invalid fluid header");
        }
        let n = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        if n > old_volume || b.len() != 20 + n * 4 {
            return Err("invalid fluid queue length");
        }
        let mut f = Fluid::default();
        f.processed = u64::from_le_bytes(b[12..20].try_into().unwrap());
        for chunk in b[20..].chunks_exact(4) {
            let i = u32::from_le_bytes(chunk.try_into().unwrap()) as usize;
            if i >= old_volume || i / (old_x * old_z) == 0 {
                return Err("invalid fluid queue cell");
            }
            let i = World::index(
                (i % old_x) as i32,
                (i / (old_x * old_z)) as i32,
                ((i / old_x) % old_z) as i32,
            );
            if f.bits[i / 8] & (1 << (i % 8)) != 0 {
                return Err("invalid fluid queue cell");
            }
            f.q.push_back(i as u32);
            f.bits[i / 8] |= 1 << (i % 8)
        }
        *self = f;
        Ok(())
    }
}
impl World {
    pub fn bucket_use(
        &mut self,
        target: [i32; 3],
        adjacent: [i32; 3],
    ) -> Result<[i32; 3], &'static str> {
        if !self.bag.enabled {
            return Err("SLOTS REQUIRED");
        }
        let st = self.bag.active();
        let before = self.clone();
        let result = (|| {
            let (p, from, to, placed) = match st.id {
                32 => {
                    let b = self.get(target[0], target[1], target[2]);
                    if b == crate::forge::LAVA_BLOCK {
                        (target, 32, crate::forge::LAVA_BUCKET, 0u8)
                    } else if matches!(b, 23 | 46) {
                        (target, 32, 33, if b == 46 { 45 } else { 0 })
                    } else {
                        return Err("BUCKET NEEDS WATER OR LAVA");
                    }
                }
                33 => {
                    let p =
                        if matches!(self.get(target[0], target[1], target[2]), 23 | 29..=43 | 45) {
                            target
                        } else {
                            adjacent
                        };
                    if !World::inside(p[0], p[1], p[2])
                        || p[1] <= 0
                        || self.get(p[0], p[1], p[2]) != 0
                            && !crate::water::is(self.get(p[0], p[1], p[2]))
                            && self.get(p[0], p[1], p[2]) != 45
                    {
                        return Err("CANNOT EMPTY BUCKET HERE");
                    }
                    let dst = if self.get(p[0], p[1], p[2]) == 45 { 46 } else { 23 };
                    (p, 33, 32, dst)
                }
                crate::forge::LAVA_BUCKET => {
                    let tb = self.get(target[0], target[1], target[2]);
                    let p = if matches!(tb, 23 | 29..=43) || washable(tb) {
                        target
                    } else {
                        adjacent
                    };
                    let pb = self.get(p[0], p[1], p[2]);
                    if !World::inside(p[0], p[1], p[2])
                        || p[1] <= 0
                        || (pb != 0 && !crate::water::is(pb) && !washable(pb) && pb != crate::forge::LAVA_BLOCK)
                    {
                        return Err("CANNOT EMPTY BUCKET HERE");
                    }
                    let dst = if pb == 23 {
                        3 // Lava into water source -> Stone
                    } else if crate::water::is(pb) {
                        12 // Lava into flowing water -> Cobblestone
                    } else {
                        crate::forge::LAVA_BLOCK
                    };
                    (p, crate::forge::LAVA_BUCKET, 32, dst)
                }
                _ => return Err("HOLD A BUCKET"),
            };
            let _ = from;
            if !self.creative {
                let index = self.bag.hotbar as usize;
                self.bag.slots[index].count -= 1;
                if self.bag.slots[index].count == 0 {
                    self.bag.slots[index] = crate::bag::Stack {
                        id: to,
                        count: 1,
                        wear: 0,
                    }
                } else {
                    self.bag.add(crate::bag::Stack {
                        id: to,
                        count: 1,
                        wear: 0,
                    })?;
                }
            }
            self.set(p[0], p[1], p[2], placed);
            if placed == 23 || placed == 46 || placed == crate::forge::LAVA_BLOCK {
                let _ = crate::forge::react_around(self, p);
            }
            self.sync_bag();
            self.bag.validate()?;
            self.dirty = true;
            Ok(p)
        })();
        if result.is_err() {
            *self = before;
        }
        result
    }
}

// Four-cell slope search chooses the nearest downhill route; equal routes split.
fn slope_cost(w: &World, p: [i32; 3], depth: u8, previous: [i32; 3]) -> u8 {
    if p[1] > 1
        && (w.get(p[0], p[1] - 1, p[2]) == 0
            || washable(w.get(p[0], p[1] - 1, p[2]))
            || is(w.get(p[0], p[1] - 1, p[2])) && w.get(p[0], p[1] - 1, p[2]) != 23)
    {
        return depth;
    }
    if depth >= 4 {
        return 255;
    }
    let mut best = 255;
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        let q = [p[0] + dx, p[1], p[2] + dz];
        if q == previous || !World::inside(q[0], q[1], q[2]) {
            continue;
        }
        let b = w.get(q[0], q[1], q[2]);
        if traversable(b) {
            best = best.min(slope_cost(w, q, depth + 1, p));
        }
    }
    best
}
fn flows_toward(w: &World, from: [i32; 3], to: [i32; 3]) -> bool {
    let mut costs = [255u8; 4];
    let directions = [[1, 0], [-1, 0], [0, 1], [0, -1]];
    let mut at = None;
    for (i, [dx, dz]) in directions.into_iter().enumerate() {
        let q = [from[0] + dx, from[1], from[2] + dz];
        if q == to {
            at = Some(i)
        }
        let b = w.get(q[0], q[1], q[2]);
        if traversable(b) {
            costs[i] = slope_cost(w, q, 0, from);
        }
    }
    at.map(|i| costs[i] == *costs.iter().min().unwrap())
        .unwrap_or(false)
}
