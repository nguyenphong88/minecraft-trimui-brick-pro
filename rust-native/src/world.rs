use std::{
    fs,
    io::{self, Write},
    path::Path,
};
pub const X: i32 = 512;
pub const Y: i32 = 48;
pub const Z: i32 = 512;
pub const CHUNK: i32 = 16;
pub const SAVE_VERSION: u32 = 38;
pub const VOLUME: usize = (X * Y * Z) as usize;
pub use crate::content::{COLORS, NAMES};
#[derive(Clone)]
pub struct World {
    pub links: Vec<crate::rift::Link>,
    pub wing: crate::wing::Wing,
    pub gear: crate::gear::Gear,
    pub life: crate::world_life::Life,
    pub job_sites: Vec<([i32; 3], u8)>,
    pub raining: bool,
    pub economy: crate::trading::Economy,
    pub routes: [crate::navigation::Route; crate::actors::MAX_ACTORS],
    pub leaf_fx: Vec<([f32; 3], f32)>,
    pub foliage: crate::foliage::Pending,
    pub containers: crate::container_world::Store,
    pub grid: crate::crafting_grid::Grid,
    pub hunger: crate::survival::Hunger,
    pub food_state: crate::production::FoodState,
    pub sleep: Option<crate::lifestyle::Sleep>,
    pub bag: crate::bag::Bag,
    pub combat: crate::mobs::Combat,
    pub visual_edits: Vec<[i32; 2]>,
    pub lights: Vec<[i32; 3]>,
    pub oxygen: f32,
    pub drown_clock: f32,
    pub fluid: crate::water::Fluid,
    pub seed: u64,
    pub blocks: Vec<u8>,
    pub player: [f32; 5],
    pub selected: u8,
    pub dirty: bool,
    pub inventory: [u16; 64],
    pub tools: [u16; 3],
    pub creative: bool,
    pub health: u8,
    pub game_time: f32,
    pub spawn: [f32; 3],
    pub migrated_v1: bool,
    pub loaded_version: u32,
    pub expanded_legacy: bool,
    pub tags: crate::hatch::Tags,
    pub enchants: crate::enchant::Enchants,
    pub effects: crate::alchemy::Effects,
    pub automation: crate::automation::Automation,
    pub transport: crate::transport_env::Transport,
    pub nether: crate::nether_combat::NetherCombat,
    pub actors: Vec<crate::actors::Actor>,
    pub objects: Vec<crate::objects::Object>,
}
fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn noise(x: i32, z: i32, seed: u64) -> i32 {
    (hash(seed ^ (x as u64).wrapping_mul(0x9e3779b9) ^ (z as u64).wrapping_mul(0x85ebca6b)) % 10)
        as i32
}
pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ (*b as u64)).wrapping_mul(0x100000001b3)
    })
}
impl World {
    pub fn index(x: i32, y: i32, z: i32) -> usize {
        ((y * Z + z) * X + x) as usize
    }
    pub fn inside(x: i32, y: i32, z: i32) -> bool {
        x >= 0 && x < X && y >= 0 && y < Y && z >= 0 && z < Z
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if Self::inside(x, y, z) {
            self.blocks[Self::index(x, y, z)]
        } else {
            0
        }
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        if !Self::inside(x, y, z) || y == 0 || id > crate::content::MAX_BLOCK {
            return false;
        }
        let i = Self::index(x, y, z);
        if self.blocks[i] == id {
            return false;
        }
        let old = self.blocks[i];
        let cell = [x, y, z];
        if self.life.enabled {
            if old == 60 && id != 60 && self.life.crops.iter().any(|c| c.p == [x, y + 1, z]) {
                return false;
            }
            if id == 60 && old != 60 && self.life.soils.len() >= crate::world_life::MAX_FIELDS {
                return false;
            }
            if id == 61 && old != 61 && !self.life.crops.iter().any(|c| c.p == cell) {
                return false;
            }
        }

        if matches!(id, 47..=49 | 95..=97)
            && !matches!(old, 47..=49 | 95..=97)
            && self.job_sites.len() >= 128
        {
            return false;
        }
        if matches!(old, 47..=49 | 95..=97) {
            self.job_sites.retain(|(p, _)| *p != [x, y, z]);
        }
        if matches!(id, 47..=49 | 95..=97) {
            self.job_sites.push(([x, y, z], id));
            self.job_sites.sort_by_key(|x| x.0);
        }
        self.blocks[i] = id;
        if id != old && matches!(old, 56 | 77 | 119 | 120) && !(old == 119 && id == 120) {
            crate::gates::collapse(self, cell, old);
        }
        if matches!(old, 5 | 65) && !matches!(id, 5 | 65)
            || crate::foliage::leaf(old) && !crate::foliage::leaf(id)
        {
            self.schedule_leaf_near(cell);
        }
        if self.life.enabled {
            if old == 60 && id != 60 {
                self.life.soils.retain(|s| s.p != cell);
            }
            if old == 61 && id != 61 {
                self.life.crops.retain(|c| c.p != cell);
            }
            if id == 60 && old != 60 {
                self.life.soils.push(crate::world_life::Soil {
                    p: cell,
                    moisture: 0,
                    dry: 0.,
                });
            }
        }

        if matches!(old, 10 | 20 | 75 | 76 | 126 | 131 | 146 | 153 | 154) {
            self.lights.retain(|p| *p != [x, y, z]);
        }
        if matches!(id, 10 | 20 | 75 | 76 | 126 | 131 | 146 | 153 | 154) && self.lights.len() < 2048 {
            self.lights.push([x, y, z]);
        }
        if crate::water::is(old)
            || crate::water::is(id)
            || [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ]
            .iter()
            .any(|d| crate::water::is(self.get(x + d[0], y + d[1], z + d[2])))
        {
            self.fluid.around([x, y, z]);
        }
        self.dirty = true;
        true
    }
    pub fn blank(seed: u64) -> Self {
        Self {
            gear: crate::gear::Gear::default(),
            life: crate::world_life::Life::default(),
            job_sites: Vec::new(),
            raining: false,
            economy: crate::trading::Economy::default(),
            routes: [crate::navigation::Route::default(); crate::actors::MAX_ACTORS],
            leaf_fx: Vec::new(),
            foliage: crate::foliage::Pending::default(),
            containers: crate::container_world::Store::default(),
            grid: crate::crafting_grid::Grid::default(),
            hunger: crate::survival::Hunger::default(),
            food_state: crate::production::FoodState::default(),
            sleep: None,
            bag: crate::bag::Bag::default(),
            combat: crate::mobs::Combat::default(),
            visual_edits: Vec::new(),
            lights: Vec::new(),
            oxygen: 15.,
            drown_clock: 0.,
            fluid: crate::water::Fluid::default(),
            seed,
            blocks: vec![0; VOLUME],
            player: [48.5, 22., 60.5, 0., -0.15],
            selected: 2,
            links: Vec::new(),
            wing: Default::default(),
            dirty: true,
            inventory: [0; 64],
            tools: [0; 3],
            creative: false,
            health: 20,
            game_time: 90.,
            spawn: [48.5, 14., 60.5],
            migrated_v1: false,
            loaded_version: SAVE_VERSION,
            expanded_legacy: false,
            tags: Default::default(),
            enchants: Default::default(),
            effects: Default::default(),
            automation: Default::default(),
            transport: Default::default(),
            nether: Default::default(),
            actors: Vec::new(),
            objects: Vec::new(),
        }
    }
    pub fn generate(seed: u64) -> Self {
        let mut w = Self::blank(seed);
        // Walk contiguous rows in layer order. A 512-wide vertical column strides 256 KiB.
        let mut heights = vec![0u8; (X * Z) as usize];
        for z in 0..Z {
            for x in 0..X {
                let a = x / 8;
                let b = z / 8;
                let tx = x % 8;
                let tz = z % 8;
                let n0 = noise(a, b, seed) * (8 - tx) + noise(a + 1, b, seed) * tx;
                let n1 = noise(a, b + 1, seed) * (8 - tx) + noise(a + 1, b + 1, seed) * tx;
                let h = 7 + (n0 * (8 - tz) + n1 * tz) / 64;
                heights[(z * X + x) as usize] = h as u8;
            }
        }
        for (y, layer) in w
            .blocks
            .chunks_exact_mut(heights.len())
            .take(17)
            .enumerate()
        {
            for (voxel, &h) in layer.iter_mut().zip(&heights) {
                let h = h as usize;
                *voxel = if y > h {
                    0
                } else if y == h {
                    1
                } else if y + 3 > h {
                    2
                } else {
                    3
                };
            }
        }
        for z in (5..Z - 5).step_by(7) {
            for x in (5..X - 5).step_by(7) {
                if noise(x, z, seed) > 3 {
                    continue;
                }
                let h = w.top(x, z);
                for y in h + 1..=h + 4 {
                    w.blocks[Self::index(x, y, z)] = 5
                }
                for yy in h + 3..=h + 6 {
                    for zz in z - 2..=z + 2 {
                        for xx in x - 2..=x + 2 {
                            if (xx - x).abs() + (zz - z).abs() + (yy - (h + 4)).abs() <= 4
                                && w.get(xx, yy, zz) == 0
                            {
                                w.blocks[Self::index(xx, yy, zz)] = 6
                            }
                        }
                    }
                }
            }
        }
        for y in 2..10 {
            for z in 1..Z - 1 {
                for x in 1..X - 1 {
                    if w.get(x, y, z) == 3
                        && hash(
                            seed ^ (x as u64 * 73856093)
                                ^ (z as u64 * 19349663)
                                ^ (y as u64 * 83492791),
                        ) % 43
                            == 0
                    {
                        w.blocks[Self::index(x, y, z)] =
                            if hash(seed ^ (x as u64 * 17) ^ (z as u64 * 31) ^ (y as u64)) % 3 == 0
                            {
                                44
                            } else {
                                13
                            }
                    }
                }
            }
        }
        // New worlds only: a small stepped cave. Loaded terrain is never regenerated.
        for step in 0..9 {
            for x in 20..23 {
                let z = 30 + step;
                let floor = (w.top(x, z) - step).max(2);
                for y in floor + 1..=floor + 3 {
                    w.blocks[Self::index(x, y, z)] = 0
                }
            }
        }
        let floor = (w.top(21, 38) - 8).max(2);
        for z in 36..42 {
            for x in 19..26 {
                for y in floor + 1..=floor + 4 {
                    if Self::inside(x, y, z) {
                        w.blocks[Self::index(x, y, z)] = 0
                    }
                }
            }
        }
        // Broad desert plateau and rocky ridge beyond the original world square.
        for z in 1..Z - 1 {
            if (80..=125).contains(&z) {
                continue;
            }
            let x0 = if z < 80 { 111 } else { 86 };
            let mut levels = [0u8; X as usize];
            if z < 80 {
                for y in 1..=22 {
                    let p = Self::index(0, y, z);
                    for (x, &v) in w.blocks[p..p + X as usize].iter().enumerate() {
                        if crate::content::solid(v) {
                            levels[x] = y.min(20) as u8
                        }
                    }
                }
            } else {
                for x in x0..X - 1 {
                    levels[x as usize] = (17 + noise(x / 9, z / 9, seed) / 2).min(Y - 8) as u8;
                }
            }
            for y in 1..=22 {
                let p = Self::index(0, y, z);
                for x in x0 as usize..(X - 1) as usize {
                    let h = levels[x] as i32;
                    w.blocks[p + x] = if y > h {
                        0
                    } else if z < 80 && y > h - 4 {
                        4
                    } else {
                        3
                    };
                }
            }
        }
        for z in 8..115 {
            for x in 100..X - 8 {
                let n = hash(seed ^ (x as u64 * 7919) ^ (z as u64 * 104729));
                if n % 29 != 0 {
                    continue;
                }
                let h = w.top(x, z);
                if h < Y - 2 && w.get(x, h, z) == 1 && w.get(x, h + 1, z) == 0 && n % 29 == 0 {
                    w.blocks[Self::index(x, h + 1, z)] = if n % 3 == 0 { 22 } else { 21 };
                }
            }
        }
        for z in 35..44 {
            for x in 130..140 {
                let h = 9;
                for y in h..Y {
                    w.blocks[Self::index(x, y, z)] = if y == h {
                        4
                    } else if y == h + 1 {
                        23
                    } else {
                        0
                    };
                }
            }
        }
        crate::frontier::deposits(&mut w);
        w.player[1] = (w.top(48, 60) + 1) as f32;
        w.spawn = [w.player[0], w.player[1], w.player[2]];
        w.actors = crate::actors::initial(&w);
        w.seed_fluids();
        w
    }
    pub fn creature_tour(&mut self, step: usize) -> Result<(), &'static str> {
        let choices: Vec<_> = self
            .actors
            .iter()
            .filter(|a| a.kind >= 2 && a.health > 0)
            .collect();
        if choices.is_empty() {
            return Err("NO CREATURE NEAR THIS WORLD");
        };
        let a = choices[step % choices.len()];
        for (dx, dz, yaw) in [
            (0., 2.8, 0.),
            (0., -2.8, std::f32::consts::PI),
            (2.8, 0., std::f32::consts::FRAC_PI_2),
            (-2.8, 0., -std::f32::consts::FRAC_PI_2),
        ] {
            let p = [a.pos[0] + dx, a.pos[1], a.pos[2] + dz];
            if !self.blocked(p) && !self.actor_blocks_player(p) {
                self.player = [p[0], p[1], p[2], yaw, 0.];
                self.dirty = true;
                return Ok(());
            }
        }
        Err("NO SAFE SPOT BESIDE CREATURE")
    }
    pub fn tour_position(&self, cx: i32, cz: i32) -> [f32; 5] {
        let mut best = (cx, cz, self.top(cx, cz), i32::MAX);
        for z in (cz - 12).max(2)..=(cz + 12).min(Z - 3) {
            for x in (cx - 12).max(2)..=(cx + 12).min(X - 3) {
                let h = self.top(x, z);
                let distance = (x - cx).pow(2) + (z - cz).pow(2);
                if h > best.2 || (h == best.2 && distance < best.3) {
                    best = (x, z, h, distance);
                }
            }
        }
        [
            best.0 as f32 + 0.5,
            (best.2 + 1) as f32,
            best.1 as f32 + 0.5,
            -0.75,
            -0.08,
        ]
    }
    pub fn top(&self, x: i32, z: i32) -> i32 {
        (0..Y)
            .rev()
            .find(|&y| crate::content::solid(self.get(x, y, z)))
            .unwrap_or(0)
    }
    pub fn blocked(&self, p: [f32; 3]) -> bool {
        if p.iter().any(|v| !v.is_finite())
            || p[0] < 0.3
            || p[0] > (X as f32 - 0.3)
            || p[2] < 0.3
            || p[2] > (Z as f32 - 0.3)
            || p[1] < 1.
        {
            return true;
        }
        for y in (p[1] + 0.001).floor() as i32..=(p[1] + 1.75).floor() as i32 {
            for z in (p[2] - 0.28).floor() as i32..=(p[2] + 0.28).floor() as i32 {
                for x in (p[0] - 0.28).floor() as i32..=(p[0] + 0.28).floor() as i32 {
                    if self.shape_collides(
                        self.get(x, y, z),
                        [x, y, z],
                        [p[0] - 0.28, p[1], p[2] - 0.28],
                        [p[0] + 0.28, p[1] + 1.75, p[2] + 0.28],
                    ) {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn ray(&self, eye: [f32; 3], dir: [f32; 3]) -> Option<([i32; 3], [i32; 3])> {
        let mut cell = eye.map(|v| v.floor() as i32);
        let step = dir.map(|d| if d >= 0. { 1 } else { -1 });
        let delta = dir.map(|d| {
            if d.abs() > 1e-8 {
                1. / d.abs()
            } else {
                f32::INFINITY
            }
        });
        let mut t = [0.; 3];
        for i in 0..3 {
            t[i] = if dir[i].abs() < 1e-8 {
                f32::INFINITY
            } else {
                ((cell[i] + if step[i] > 0 { 1 } else { 0 }) as f32 - eye[i]) / dir[i]
            };
        }
        let mut previous = cell;
        for _ in 0..64 {
            let id = self.get(cell[0], cell[1], cell[2]);
            if id != 0 {
                let hit = if matches!(id, 19 | 25 | 27 | 28) {
                    self.object_at(cell)
                        .map(|i| {
                            let o = &self.objects[i];
                            let (a, b) = o.door(cell[1] > o.p[1]).bounds();
                            crate::actors::ray_box(
                                eye,
                                dir,
                                std::array::from_fn(|k| cell[k] as f32 + a[k]),
                                std::array::from_fn(|k| cell[k] as f32 + b[k]),
                            )
                            .map(|t| t <= 5.)
                            .unwrap_or(false)
                        })
                        .unwrap_or(true)
                } else if id == 61 {
                    crate::actors::ray_box(
                        eye,
                        dir,
                        [
                            cell[0] as f32 + 0.1,
                            cell[1] as f32 - 0.0625,
                            cell[2] as f32 + 0.1,
                        ],
                        [
                            cell[0] as f32 + 0.9,
                            cell[1] as f32 - 0.0625 + crate::farming::height(self, cell),
                            cell[2] as f32 + 0.9,
                        ],
                    )
                    .is_some_and(|t| t <= 5.)
                } else {
                    true
                };
                if hit {
                    return Some((cell, previous));
                }
            }
            let axis = if t[0] < t[1] && t[0] < t[2] {
                0
            } else if t[1] < t[2] {
                1
            } else {
                2
            };
            if t[axis] > 5. {
                return None;
            }
            previous = cell;
            cell[axis] += step[axis];
            t[axis] += delta[axis];
        }
        None
    }
    pub fn save(&mut self, path: &Path) -> io::Result<()> {
        self.commit(path, false)
    }
    pub(crate) fn commit(&mut self, path: &Path, incremental: bool) -> io::Result<()> {
        let save_at = std::time::Instant::now();
        if self.containers.enabled {
            self.enable_containers().map_err(io::Error::other)?;
        }

        let mut data = Vec::with_capacity(VOLUME + 128 * 1024);
        data.extend_from_slice(b"BRKRST01");
        data.extend_from_slice(&SAVE_VERSION.to_le_bytes());
        data.extend_from_slice(&self.seed.to_le_bytes());
        for d in [X, Y, Z] {
            data.extend_from_slice(&(d as u32).to_le_bytes())
        }
        for f in self.player {
            data.extend_from_slice(&f.to_le_bytes())
        }
        data.push(self.selected);
        data.extend_from_slice(&self.blocks);
        data.extend_from_slice(b"BRKINV02");
        data.push(self.creative as u8);
        data.push(self.health);
        for n in self.inventory.iter().take(16) {
            data.extend_from_slice(&n.to_le_bytes())
        }
        for n in self.tools {
            data.extend_from_slice(&n.to_le_bytes())
        }
        data.extend_from_slice(&self.game_time.to_le_bytes());
        for f in self.spawn {
            data.extend_from_slice(&f.to_le_bytes())
        }
        if self.actors.len() > crate::actors::MAX_ACTORS {
            return Err(io::Error::other("too many actors"));
        }
        let actor_bytes = crate::actors::encode(&self.actors);
        crate::actors::decode(&actor_bytes).map_err(io::Error::other)?;
        data.extend_from_slice(&actor_bytes);
        for n in self.inventory.iter().skip(16).take(16) {
            data.extend_from_slice(&n.to_le_bytes());
        }
        let objects = crate::objects::encode(&self.objects);
        crate::objects::decode(&objects, self).map_err(io::Error::other)?;
        data.extend_from_slice(&objects);
        if !self.oxygen.is_finite()
            || !(0.0..=15.0).contains(&self.oxygen)
            || !self.drown_clock.is_finite()
            || !(0.0..=2.0).contains(&self.drown_clock)
            || !self.fluid.elapsed.is_finite()
            || !(0.0..=0.25).contains(&self.fluid.elapsed)
        {
            return Err(io::Error::other("invalidair/fluidclock"));
        }
        self.bag.validate().map_err(io::Error::other)?;
        data.extend_from_slice(&self.fluid.encode());
        data.extend_from_slice(&crate::bag::encode(&self.bag));
        data.extend_from_slice(&crate::mobs::encode(&self.combat).map_err(io::Error::other)?);
        data.extend_from_slice(b"BRKAIR01");
        data.extend_from_slice(&self.oxygen.to_le_bytes());
        data.extend_from_slice(&self.drown_clock.to_le_bytes());
        data.extend_from_slice(&self.fluid.elapsed.to_le_bytes());
        let store = self
            .containers
            .encode(&self.objects)
            .map_err(io::Error::other)?;
        data.extend_from_slice(&store);
        data.extend_from_slice(&(store.len() as u32).to_le_bytes());
        self.validate_farming_world().map_err(io::Error::other)?;
        let life = self.life.encode().map_err(io::Error::other)?;
        data.extend_from_slice(&life);
        data.extend_from_slice(&(life.len() as u32).to_le_bytes());
        data.extend_from_slice(&self.economy.encode().map_err(io::Error::other)?);
        data.extend_from_slice(&self.grid.encode().map_err(io::Error::other)?);
        data.extend_from_slice(&self.hunger.encode().map_err(io::Error::other)?);
        data.extend_from_slice(&self.food_state.encode().map_err(io::Error::other)?);
        data.extend_from_slice(&self.gear.encode().map_err(io::Error::other)?);
        crate::hatch::encode(&self.tags, &mut data)?;
        self.enchants.encode(&mut data)?;
        self.effects.encode(&mut data)?;
        self.automation.encode(&mut data)?;
        self.transport.encode(&mut data)?;
        self.nether.encode(&mut data)?;
        crate::rift::encode(self, &mut data)?;
        let encode_us = save_at.elapsed().as_micros();
        let hash_at = std::time::Instant::now();
        let sum = checksum(&data);
        let hash_us = hash_at.elapsed().as_micros();
        let backup_at = std::time::Instant::now();
        data.extend_from_slice(&sum.to_le_bytes());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?
        }
        if (self.loaded_version < SAVE_VERSION || self.expanded_legacy) && path.exists() {
            // Preserve the old base byte-for-byte. If it has a journal, also retain its fully replayed image before commit.
            let old = fs::read(path)?;
            let mut backup = path.with_extension(format!("v{}-backup.bin", self.loaded_version));
            if backup.exists() && fs::read(&backup)? != old {
                backup = path.with_extension(format!(
                    "v{}-{:016x}.bin",
                    self.loaded_version,
                    checksum(&old)
                ));
            }
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&backup)
            {
                Ok(mut f) => {
                    f.write_all(&old)?;
                    f.sync_all()?;
                    println!(
                        "V{}_SAVE_BACKUP_CREATED {}",
                        self.loaded_version,
                        backup.display()
                    );
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    if fs::read(&backup)? != old {
                        return Err(io::Error::other(
                            "existing v1 backup differs; migration stopped",
                        ));
                    }
                }
                Err(e) => return Err(e),
            }
            let pages = path.with_extension("pages");
            if matches!(self.loaded_version, 27 | 28) && pages.try_exists()? {
                let restored = crate::delta::restore(path, old)?;
                let target = backup.with_extension("recovered.bin");
                match fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&target)
                {
                    Ok(mut file) => {
                        file.write_all(&restored)?;
                        file.sync_all()?;
                    }
                    Err(e)
                        if e.kind() == io::ErrorKind::AlreadyExists
                            && fs::read(&target)? == restored => {}
                    Err(e) => return Err(e),
                }
            }
        }
        let backup_us = backup_at.elapsed().as_micros();
        if incremental
            && self.loaded_version == SAVE_VERSION
            && !self.expanded_legacy
            && crate::delta::write(path, &data)?
        {
            self.dirty = false;
            return Ok(());
        }
        let write_at = std::time::Instant::now();
        let tmp = path.with_extension("tmp");
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&data)?;
        let write_us = write_at.elapsed().as_micros();
        let sync_at = std::time::Instant::now();
        f.sync_all()?;
        let fsync_us = sync_at.elapsed().as_micros();
        let commit_at = std::time::Instant::now();
        drop(f);
        fs::rename(&tmp, path)?;
        crate::delta::retire(path)?;
        #[cfg(unix)]
        if let Some(parent) = path.parent() {
            fs::File::open(parent)?.sync_all()?
        }
        println!("SAVE_PROFILE thread={} bytes={} encode_us={} hash_us={} backup_us={} write_us={} fsync_us={} commit_us={} total_us={}",std::thread::current().name().unwrap_or("unnamed"),data.len(),encode_us,hash_us,backup_us,write_us,fsync_us,commit_at.elapsed().as_micros(),save_at.elapsed().as_micros());
        self.dirty = false;
        self.migrated_v1 = false;
        self.loaded_version = SAVE_VERSION;
        self.expanded_legacy = false;
        Ok(())
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        let size = fs::metadata(path)?.len();
        if size < 61
            || size
                > (53
                    + VOLUME
                    + 72
                    + crate::actors::BYTES
                    + 34
                    + crate::objects::MAX * 96
                    + 20
                    + crate::bag::BYTES
                    + crate::mobs::BYTES
                    + 20
                    + crate::survival::BYTES
                    + 4000000
                    + crate::crafting_grid::BYTES
                    + VOLUME * 4) as u64
        {
            return Err(io::Error::other("wrong save size"));
        }
        let data = crate::delta::restore(path, fs::read(path)?)?;
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid/corrupt BrickRust save; preserved without overwrite",
            )
        };
        let version = u32::from_le_bytes(data[8..12].try_into().unwrap());
        let dims: Vec<u32> = (0..3)
            .map(|i| u32::from_le_bytes(data[20 + i * 4..24 + i * 4].try_into().unwrap()))
            .collect();
        if dims != [96, 48, 96]
            && dims != [192, 48, 192]
            && dims != [384, 48, 384]
            && dims != [X as u32, Y as u32, Z as u32]
        {
            return Err(invalid());
        }
        let old_x = dims[0] as usize;
        let old_z = dims[2] as usize;
        let actor_bytes = if version < 23 {
            481
        } else if version < 27 {
            961
        } else {
            crate::actors::BYTES
        };
        let mob_bytes = if version < 23 {
            556
        } else if version < 27 {
            652
        } else {
            crate::mobs::BYTES
        };
        let base = 53 + old_x * Y as usize * old_z;
        if &data[..8] != b"BRKRST01"
            || !(1..=SAVE_VERSION).contains(&version)
            || if version < 5 {
                data.len()
                    != base
                        + 8
                        + match version {
                            1 => 0,
                            2 => 64,
                            3 => 64 + 193,
                            _ => 64 + actor_bytes,
                        }
            } else {
                data.len()
                    < base
                        + 64
                        + actor_bytes
                        + 34
                        + 8
                        + if version >= 6 { 20 } else { 0 }
                        + if version >= 7 {
                            crate::bag::BYTES + mob_bytes + 20
                        } else {
                            0
                        }
            }
        {
            return Err(invalid());
        }
        let end = data.len() - 8;
        if checksum(&data[..end]) != u64::from_le_bytes(data[end..].try_into().unwrap()) {
            return Err(invalid());
        }
        let (wing, links, end) = if version >= 30 {
            crate::rift::decode(
                &data,
                end,
                u64::from_le_bytes(data[12..20].try_into().unwrap()),
            )?
        } else {
            (Default::default(), Vec::new(), end)
        };
        if version >= 30 && end < base + 64 + actor_bytes + 34 + crate::bag::BYTES + mob_bytes + 40
        {
            return Err(invalid());
        }
        let (nether, end) = if version >= 38 {
            crate::nether_combat::NetherCombat::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (transport, end) = if version >= 37 {
            crate::transport_env::Transport::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (automation, end) = if version >= 36 {
            crate::automation::Automation::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (effects, end) = if version >= 34 {
            crate::alchemy::Effects::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (enchants, end) = if version >= 33 {
            crate::enchant::Enchants::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (tags, end) = if version >= 31 {
            crate::hatch::decode(&data, end)?
        } else {
            (Default::default(), end)
        };
        let (gear, end) = if version >= 22 {
            let start = end.checked_sub(crate::gear::BYTES).ok_or_else(invalid)?;
            (
                crate::gear::Gear::decode(&data[start..end]).map_err(io::Error::other)?,
                start,
            )
        } else {
            (crate::gear::Gear::default(), end)
        };
        let food_state = if version >= 17 {
            if end < crate::production::STATE_BYTES {
                return Err(invalid());
            }
            crate::production::FoodState::decode(&data[end - crate::production::STATE_BYTES..end])
                .map_err(io::Error::other)?
        } else {
            crate::production::FoodState::default()
        };
        let end = end
            - if version >= 17 {
                crate::production::STATE_BYTES
            } else {
                0
            };
        let hunger = if version >= 9 {
            crate::survival::Hunger::decode(&data[end - crate::survival::BYTES..end])
                .map_err(io::Error::other)?
        } else {
            crate::survival::Hunger::default()
        };
        let end = end
            - if version >= 9 {
                crate::survival::BYTES
            } else {
                0
            };
        let grid = if version >= 10 {
            crate::crafting_grid::Grid::decode(&data[end - crate::crafting_grid::BYTES..end])
                .map_err(io::Error::other)?
        } else {
            crate::crafting_grid::Grid::default()
        };
        let end = end
            - if version >= 10 {
                crate::crafting_grid::BYTES
            } else {
                0
            };
        let economy_bytes = if (14..23).contains(&version) {
            377
        } else if version >= 23 && version < 27 {
            725
        } else if version >= 27 {
            crate::trading::BYTES
        } else {
            crate::trading::LEGACY_BYTES
        };
        let (economy, end) = if version >= 12 {
            if end < economy_bytes {
                return Err(invalid());
            }
            (
                crate::trading::Economy::decode(&data[end - economy_bytes..end])
                    .map_err(io::Error::other)?,
                end - economy_bytes,
            )
        } else {
            (crate::trading::Economy::default(), end)
        };
        let (life, end) = if version >= 15 {
            if end < 4 {
                return Err(invalid());
            }
            let len = u32::from_le_bytes(data[end - 4..end].try_into().unwrap()) as usize;
            if len > 12000 || len + 4 > end {
                return Err(invalid());
            }
            let start = end - 4 - len;
            (
                crate::world_life::Life::decode(&data[start..end - 4]).map_err(io::Error::other)?,
                start,
            )
        } else {
            (crate::world_life::Life::default(), end)
        };
        let (containers, end) = if version >= 11 {
            let len = u32::from_le_bytes(data[end - 4..end].try_into().unwrap()) as usize;
            if len > 4000000 || len + 4 > end {
                return Err(invalid());
            };
            let start = end - 4 - len;
            (
                crate::container_world::Store::decode(&data[start..end - 4])
                    .map_err(io::Error::other)?,
                start,
            )
        } else {
            (crate::container_world::Store::default(), end)
        };
        let mut player = [0.; 5];
        for i in 0..5 {
            player[i] = f32::from_le_bytes(data[32 + i * 4..36 + i * 4].try_into().unwrap());
            if !player[i].is_finite() {
                return Err(invalid());
            }
        }
        let selected = data[52];
        let mut blocks = data[53..base].to_vec();
        if !crate::content::placeable(selected)
            || blocks.iter().any(|&b| {
                b == 14
                    || b == 15
                    || b > if version == 1 {
                        7
                    } else {
                        if version < 5 {
                            13
                        } else {
                            if version >= 34 {
                                crate::content::MAX_BLOCK
                            } else if version == 33 {
                                123
                            } else if version == 32 {
                                122
                            } else if version >= 29 {
                                121
                            } else if version >= 26 {
                                114
                            } else if version >= 25 {
                                110
                            } else if version >= 24 {
                                104
                            } else if version >= 23 {
                                96
                            } else if version >= 21 {
                                78
                            } else if version == 20 {
                                66
                            } else if version >= 6 {
                                62
                            } else {
                                28
                            }
                        }
                    }
            })
        {
            return Err(invalid());
        }
        if player[0] < 0.3
            || player[0] > X as f32 - 0.3
            || player[2] < 0.3
            || player[2] > Z as f32 - 0.3
            || player[1] < 1.
            || player[1] > Y as f32 + 16.
            || player[4].abs() > 1.5
        {
            return Err(invalid());
        }
        let expanded_legacy = old_x != X as usize;
        if expanded_legacy {
            let seed = u64::from_le_bytes(data[12..20].try_into().unwrap());
            let mut expanded = if crate::highlands::applies(seed) {
                vec![0u8; VOLUME]
            } else if let Some(slot) = (3u8..9).find(|&k| crate::realms::seed(k) == seed) {
                crate::realms::generate(slot).blocks
            } else {
                Self::generate(seed).blocks
            };
            for y in 0..Y as usize {
                for z in 0..old_z {
                    let from = (y * old_z + z) * old_x;
                    let to = Self::index(0, y as i32, z as i32);
                    expanded[to..to + old_x].copy_from_slice(&blocks[from..from + old_x]);
                }
            }
            blocks = expanded;
            println!(
                "LEGACY_WORLD_EXPANDED old={}x48x{} new={}x48x{} original_voxels_preserved",
                old_x, old_z, X, Z
            );
        }
        let mut w = Self {
            gear: crate::gear::Gear::default(),
            life: crate::world_life::Life::default(),
            job_sites: Vec::new(),
            raining: false,
            economy: crate::trading::Economy::default(),
            routes: [crate::navigation::Route::default(); crate::actors::MAX_ACTORS],
            leaf_fx: Vec::new(),
            foliage: crate::foliage::Pending::default(),
            containers: crate::container_world::Store::default(),
            grid: crate::crafting_grid::Grid::default(),
            hunger: crate::survival::Hunger::default(),
            food_state: crate::production::FoodState::default(),
            sleep: None,
            bag: crate::bag::Bag::default(),
            combat: crate::mobs::Combat::default(),
            visual_edits: Vec::new(),
            lights: Vec::new(),
            oxygen: 15.,
            drown_clock: 0.,
            fluid: crate::water::Fluid::default(),
            seed: u64::from_le_bytes(data[12..20].try_into().unwrap()),
            blocks,
            player,
            selected,
            links,
            wing,
            dirty: false,
            inventory: [0; 64],
            tools: [0; 3],
            creative: version == 1,
            health: 20,
            game_time: 90.,
            spawn: [player[0], player[1], player[2]],
            migrated_v1: version == 1,
            loaded_version: version,
            expanded_legacy,
            tags,
            enchants,
            effects,
            automation,
            transport,
            nether,
            actors: Vec::new(),
            objects: Vec::new(),
        };
        w.hunger = hunger;
        w.food_state = food_state;
        w.grid = grid;
        w.containers = containers;
        w.economy = economy;
        w.life = life;
        w.validate_farming_world().map_err(io::Error::other)?;
        if version >= 2 {
            let meta = &data[base..end];
            if &meta[..8] != b"BRKINV02" || meta[8] > 1 || meta[9] == 0 || meta[9] > 20 {
                return Err(invalid());
            }
            w.creative = meta[8] != 0;
            w.health = meta[9];
            for i in 0..16 {
                w.inventory[i] =
                    u16::from_le_bytes(meta[10 + i * 2..12 + i * 2].try_into().unwrap());
                if w.inventory[i]
                    > if version >= 7 {
                        4096
                    } else {
                        crate::content::STACK_MAX
                    }
                {
                    return Err(invalid());
                }
            }
            for i in 0..3 {
                w.tools[i] = u16::from_le_bytes(meta[42 + i * 2..44 + i * 2].try_into().unwrap());
                if w.tools[i] > crate::content::TOOL_MAX[i] {
                    return Err(invalid());
                }
            }
            w.game_time = f32::from_le_bytes(meta[48..52].try_into().unwrap());
            for i in 0..3 {
                w.spawn[i] = f32::from_le_bytes(meta[52 + i * 4..56 + i * 4].try_into().unwrap())
            }
            if !w.game_time.is_finite()
                || w.game_time < 0.
                || w.game_time >= 600.
                || w.spawn.iter().any(|f| !f.is_finite())
                || w.spawn[0] < 0.3
                || w.spawn[0] > X as f32 - 0.3
                || w.spawn[2] < 0.3
                || w.spawn[2] > Z as f32 - 0.3
                || w.spawn[1] < 1.
                || w.spawn[1] > Y as f32 + 16.
            {
                return Err(invalid());
            }
        }
        w.actors = if version >= 3 {
            crate::actors::decode(
                &data[base + 64..base + 64 + if version == 3 { 193 } else { actor_bytes }],
            )
            .map_err(io::Error::other)?
        } else {
            crate::actors::initial(&w)
        };
        if version >= 5 {
            let ext = base + 64 + actor_bytes;
            for i in 0..16 {
                w.inventory[16 + i] =
                    u16::from_le_bytes(data[ext + i * 2..ext + i * 2 + 2].try_into().unwrap());
                if w.inventory[16 + i] > if version >= 7 { 4096 } else { 999 } {
                    return Err(invalid());
                }
            }
            let count = u16::from_le_bytes(data[ext + 32..ext + 34].try_into().unwrap()) as usize;
            if count > crate::objects::MAX {
                return Err(invalid());
            }
            let object_end = ext + 34 + count * 96;
            let expected_tail = if version >= 7 {
                20 + crate::bag::BYTES + mob_bytes + 20
            } else if version >= 6 {
                20
            } else {
                0
            };
            if object_end > end || end - object_end < expected_tail {
                return Err(invalid());
            }
            if version < 7 && object_end + expected_tail != end {
                return Err(invalid());
            }
            w.objects = crate::objects::decode(&data[ext + 32..object_end], &w)
                .map_err(io::Error::other)?;
        }
        w.containers
            .validate(&w.objects)
            .map_err(io::Error::other)?;
        if version == 3 {
            crate::actors::add_new_species(&mut w);
        }
        for (i, b) in w.blocks.iter().enumerate() {
            if matches!(*b, 47..=49 | 95..=97) {
                if w.job_sites.len() >= 128 {
                    return Err(invalid());
                }
                w.job_sites.push((
                    [
                        (i % X as usize) as i32,
                        (i / (X * Z) as usize) as i32,
                        ((i / X as usize) % Z as usize) as i32,
                    ],
                    *b,
                ));
            }
        }
        w.job_sites.sort_by_key(|x| x.0);
        if expanded_legacy && crate::highlands::applies(w.seed) {
            crate::highlands::expand(&mut w, false).map_err(io::Error::other)?;
        }
        w.seed_fluids();
        if version >= 7 {
            let ai_start = end - 20 - mob_bytes;
            let bag_start = ai_start - crate::bag::BYTES;
            w.combat = crate::mobs::decode(&data[ai_start..end - 20]).map_err(io::Error::other)?;
            w.bag = crate::bag::decode(&data[bag_start..ai_start]).map_err(io::Error::other)?;
            let ext = base + 64 + actor_bytes;
            let count = u16::from_le_bytes(data[ext + 32..ext + 34].try_into().unwrap()) as usize;
            let queue_start = ext + 34 + count * 96;
            w.fluid
                .restore_dimensions(&data[queue_start..bag_start], old_x, old_z)
                .map_err(io::Error::other)?;
            w.sync_bag();
        }
        if version >= 6 {
            let tail = &data[end - 20..end];
            if &tail[..8] != b"BRKAIR01" {
                return Err(invalid());
            }
            w.oxygen = f32::from_le_bytes(tail[8..12].try_into().unwrap());
            w.drown_clock = f32::from_le_bytes(tail[12..16].try_into().unwrap());
            w.fluid.elapsed = f32::from_le_bytes(tail[16..20].try_into().unwrap());
            if !w.oxygen.is_finite()
                || !(0.0..=15.0).contains(&w.oxygen)
                || !w.drown_clock.is_finite()
                || !(0.0..=2.0).contains(&w.drown_clock)
                || !w.fluid.elapsed.is_finite()
                || !(0.0..=0.25).contains(&w.fluid.elapsed)
            {
                return Err(invalid());
            }
        }
        w.gear = gear;
        if version <= 7 {
            let p = [w.player[0], w.player[1], w.player[2]];
            let cell = p.map(|v| v.floor() as i32);
            if matches!(w.get(cell[0], cell[1], cell[2]), 18 | 26)
                && p[1] - cell[1] as f32 >= 0.45
                && p[1] - (cell[1] as f32) < 9. / 16.
            {
                let next = [p[0], cell[1] as f32 + 9. / 16. + 0.002, p[2]];
                if !w.blocked(next) {
                    w.player[..3].copy_from_slice(&next);
                    println!("LEGACY_BED_TOP_PLAYER_RAISED_SAFE");
                }
            }
        }
        Ok(w)
    }
}
pub fn direction(yaw: f32, pitch: f32) -> [f32; 3] {
    [
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    ]
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join("contract-world.bin");
    if path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "self-test refuses existing world",
        ));
    }
    let mut a = World::generate(4040);
    let b = World::generate(4040);
    let scenic = a.tour_position(145, 145);
    assert!(!a.blocked([scenic[0], scenic[1], scenic[2]]));
    assert!(a
        .ray(
            [scenic[0], scenic[1] + 1.6, scenic[2]],
            direction(scenic[3], scenic[4])
        )
        .is_none());
    println!("BRICKRUST_TOUR_CLEAR_VIEW_SAFE_PEAK_PASS");
    assert!(!a.blocked([a.player[0], a.player[1], a.player[2]]));
    assert_eq!(a.blocks, b.blocks);
    assert_ne!(a.blocks, World::generate(4041).blocks);
    assert!(!a.set(0, 0, 0, 0));
    assert!(a.blocked([48., 1., 60.]));
    assert!(!a.blocked([48., 40., 60.]));
    assert!(a.set(48, 30, 48, 7));
    let hit = a.ray([48.5, 30.5, 52.5], [0., 0., -1.]).unwrap();
    assert_eq!(hit.0, [48, 30, 48]);
    assert_eq!(hit.1, [48, 30, 49]);
    assert!(a.ray([48., 45., 48.], [0., 1., 0.]).is_none());
    a.player = [45.5, 30., 50.5, 0.4, -0.2];
    a.selected = 5;
    a.inventory[5] = 123;
    a.tools[0] = 59;
    a.health = 13;
    a.game_time = 456.75;
    a.save(&path)?;
    let loaded = World::load(&path)?;
    assert_eq!(a.blocks, loaded.blocks);
    assert_eq!(a.player, loaded.player);
    assert_eq!(a.seed, loaded.seed);
    assert_eq!(a.selected, loaded.selected);
    assert_eq!(a.inventory, loaded.inventory);
    assert_eq!(a.tools, loaded.tools);
    assert_eq!(a.creative, loaded.creative);
    assert_eq!(a.health, loaded.health);
    assert_eq!(a.game_time, loaded.game_time);
    assert_eq!(a.spawn, loaded.spawn);
    assert_eq!(a.actors, loaded.actors);
    let mut v1 = fs::read(&path)?;
    v1[8..12].copy_from_slice(&1u32.to_le_bytes());
    v1.truncate(53 + VOLUME);
    for b in &mut v1[53..] {
        if *b > 7 {
            *b = 3
        }
    }
    let hash = checksum(&v1);
    v1.extend_from_slice(&hash.to_le_bytes());
    let legacy = dir.join("legacy.bin");
    fs::write(&legacy, &v1)?;
    let mut migrated = World::load(&legacy)?;
    assert!(migrated.creative && migrated.migrated_v1);
    assert_eq!(migrated.player, a.player);
    migrated.save(&legacy)?;
    assert_eq!(fs::read(legacy.with_extension("v1-backup.bin"))?, v1);
    let loaded = World::load(&legacy)?;
    assert!(loaded.creative && !loaded.migrated_v1);
    assert_eq!(loaded.player, a.player);
    assert_eq!(loaded.blocks, migrated.blocks);
    println!("BRICKRUST_V1_BACKUP_MIGRATION_V2_METADATA_PASS");
    let mut v2 = fs::read(&path)?;
    v2[8..12].copy_from_slice(&2u32.to_le_bytes());
    v2.truncate(53 + VOLUME + 64);
    for b in &mut v2[53..53 + VOLUME] {
        if *b > 13 {
            *b = 0;
        }
    }
    let crc = checksum(&v2);
    v2.extend_from_slice(&crc.to_le_bytes());
    let p2 = dir.join("legacy-v2.bin");
    fs::write(&p2, &v2)?;
    let mut from2 = World::load(&p2)?;
    assert_eq!(from2.inventory, a.inventory);
    assert_eq!(from2.tools, a.tools);
    assert_eq!(from2.health, a.health);
    assert_eq!(from2.creative, a.creative);
    from2.save(&p2)?;
    assert_eq!(fs::read(p2.with_extension("v2-backup.bin"))?, v2);
    assert_eq!(World::load(&p2)?.actors, from2.actors);
    println!("BRICKRUST_V2_BACKUP_V3_ACTOR_PERSISTENCE_PASS");
    // Real old-size v3 migration: preserve every original voxel including edited air, all metadata and actor state.
    // Build a real v3-compatible fixture, which cannot contain v7 iron ore.
    for b in &mut a.blocks {
        if *b == 44 || *b >= 63 {
            *b = 13;
        }
    }
    a.save(&path)?;
    let full = fs::read(&path)?;
    let mut old = full[..53].to_vec();
    old[20..24].copy_from_slice(&96u32.to_le_bytes());
    old[28..32].copy_from_slice(&96u32.to_le_bytes());
    for y in 0..Y {
        for z in 0..96 {
            let i = World::index(0, y, z);
            old.extend_from_slice(&a.blocks[i..i + 96]);
        }
    }
    old[8..12].copy_from_slice(&3u32.to_le_bytes());
    old.extend_from_slice(&full[53 + VOLUME..53 + VOLUME + 64]);
    let mut legacy = vec![0u8; 193];
    legacy[0] = a.actors.len().min(6) as u8;
    for i in 0..legacy[0] as usize {
        legacy[1 + i * 32..1 + (i + 1) * 32].copy_from_slice(
            &full[53 + VOLUME + 64 + 1 + i * 40..53 + VOLUME + 64 + 1 + i * 40 + 32],
        );
    }
    old.extend_from_slice(&legacy);
    let crc = checksum(&old);
    old.extend_from_slice(&crc.to_le_bytes());
    let p3 = dir.join("legacy-v3.bin");
    fs::write(&p3, &old)?;
    let mut expanded = World::load(&p3)?;
    assert!(expanded.expanded_legacy);
    assert_eq!(expanded.inventory, a.inventory);
    assert_eq!(expanded.actors.len(), 12);
    assert_eq!(expanded.actors[0].pos, a.actors[0].pos);
    for y in 0..Y {
        for z in 0..96 {
            for x in 0..96 {
                assert_eq!(expanded.get(x, y, z), a.get(x, y, z));
            }
        }
    }
    assert_ne!(expanded.get(170, 10, 170), 0);
    expanded.set(170, 30, 170, 7);
    expanded.save(&p3)?;
    assert_eq!(fs::read(p3.with_extension("v3-backup.bin"))?, old);
    let reopened = World::load(&p3)?;
    assert!(!reopened.expanded_legacy);
    assert_eq!(reopened.get(170, 30, 170), 7);
    assert_eq!(reopened.blocks, expanded.blocks);
    println!("BRICKRUST_WORLD192_LEGACY96_BACKUP_ALL_VOXELS_FAR_EDIT_REOPEN_PASS");
    let mut corrupt = fs::read(&path)?;
    corrupt[100] ^= 1;
    fs::write(dir.join("corrupt.bin"), &corrupt)?;
    assert!(World::load(&dir.join("corrupt.bin")).is_err());
    assert_eq!(fs::read(dir.join("corrupt.bin"))?, corrupt);
    println!(
        "BRICKRUST_WORLD_DETERMINISM_EDIT_RAY_COLLISION_SAVE_RELOAD_CORRUPTION_PASS bytes={}",
        VOLUME
    );
    Ok(())
}
