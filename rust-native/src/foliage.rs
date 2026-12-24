//! Bounded native leaf ticks. Block6=natural/unclassified legacy;62=player-placed persistent.
use crate::world::{World, X, Y, Z};
use std::collections::{BTreeSet, VecDeque};
pub const PLACED: u8 = 62;
pub const LIMIT: usize = 4096;
#[derive(Clone, Default)]
pub struct Pending {
    queue: VecDeque<([i32; 3], f32)>,
    keys: BTreeSet<[i32; 3]>,
    clock: f32,
    cursor: usize,
}
pub fn leaf(id: u8) -> bool {
    matches!(id, 6 | PLACED)
}
impl Pending {
    fn put(&mut self, p: [i32; 3], due: f32) {
        if self.queue.len() < LIMIT && self.keys.insert(p) {
            self.queue.push_back((p, due));
        }
    }
}
fn delay(w: &World, p: [i32; 3]) -> f32 {
    let x = (World::index(p[0], p[1], p[2]) as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ w.seed;
    1. + ((x ^ (x >> 32)) % 90) as f32 / 10.
}
const DIRS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
pub fn connected(w: &World, p: [i32; 3]) -> bool {
    let mut queue = [([0; 3], 0u8); 129];
    let (mut head, mut tail) = (0, 1);
    queue[0] = (p, 0);
    let mut seen = [false; 729];
    seen[364] = true;
    while head < tail {
        let (c, d) = queue[head];
        head += 1;
        if d >= 4 {
            continue;
        }
        for offset in DIRS {
            let q = std::array::from_fn(|i| c[i] + offset[i]);
            let id = w.get(q[0], q[1], q[2]);
            if matches!(id, 5 | 65) {
                return true;
            }
            if !leaf(id) || d + 1 >= 4 {
                continue;
            }
            let rel = std::array::from_fn::<_, 3, _>(|i| q[i] - p[i] + 4);
            if rel.iter().any(|v| !(0..9).contains(v)) {
                continue;
            }
            let key = ((rel[1] * 9 + rel[2]) * 9 + rel[0]) as usize;
            if !seen[key] {
                seen[key] = true;
                if tail < queue.len() {
                    queue[tail] = (q, d + 1);
                    tail += 1;
                }
            }
        }
    }
    false
}
impl World {
    pub fn schedule_leaf_near(&mut self, p: [i32; 3]) {
        for dy in -4i32..=4 {
            for dz in -4i32..=4 {
                for dx in -4i32..=4 {
                    if dx.abs() + dy.abs() + dz.abs() > 4 {
                        continue;
                    }
                    let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                    if self.get(q[0], q[1], q[2]) == 6 {
                        let due = self.game_time + delay(self, q);
                        self.foliage.put(q, due);
                    }
                }
            }
        }
    }
    pub fn tick_foliage(&mut self, dt: f32) -> Vec<[i32; 2]> {
        if !dt.is_finite() || dt <= 0. {
            return vec![];
        }
        self.foliage.clock += dt.min(0.1);
        if self.foliage.clock < 0.1 {
            return vec![];
        }
        self.foliage.clock = (self.foliage.clock - 0.1).min(0.1);
        // Reconcile only8 nearby columns per tick; resumes orphan leaves after reload without a world scan.
        for _ in 0..8 {
            let n = self.foliage.cursor % 4225;
            self.foliage.cursor = (n + 1) % 4225;
            let x = self.player[0].floor() as i32 - 32 + (n % 65) as i32;
            let z = self.player[2].floor() as i32 - 32 + (n / 65) as i32;
            if !(0..X).contains(&x) || !(0..Z).contains(&z) {
                continue;
            }
            for y in 1..Y {
                if self.get(x, y, z) == 6 {
                    let p = [x, y, z];
                    let due = self.game_time + delay(self, p);
                    self.foliage.put(p, due);
                }
            }
        }
        let mut changes = vec![];
        for _ in 0..2 {
            let Some((p, due)) = self.foliage.queue.pop_front() else {
                break;
            };
            self.foliage.keys.remove(&p);
            if due > self.game_time {
                self.foliage.put(p, due);
                continue;
            }
            if self.get(p[0], p[1], p[2]) != 6 || connected(self, p) {
                continue;
            }
            // Native sapling subset, not full Bedrock leaf loot/enchantment tables.
            let drops = self.life.enabled
                && (self
                    .food_state
                    .rng
                    .wrapping_add(World::index(p[0], p[1], p[2]) as u32)
                    % 20
                    == 0);
            if drops {
                let stack = crate::bag::Stack {
                    id: 24,
                    count: 1,
                    wear: 0,
                };
                if self
                    .life
                    .spawn(
                        stack,
                        p.map(|v| v as f32 + 0.5),
                        [0.; 3],
                        0.5,
                        crate::world_life::LOOT_LIMIT,
                    )
                    .is_err()
                {
                    self.foliage.put(p, self.game_time + 1.);
                    continue;
                }
                self.food_state.roll(100);
            }
            if self.set(p[0], p[1], p[2], 0) {
                if self.leaf_fx.len() >= 8 {
                    self.leaf_fx.remove(0);
                }
                self.leaf_fx
                    .push((p.map(|v| v as f32 + 0.5), self.game_time));
                let chunk = [p[0] / 16, p[2] / 16];
                if !changes.contains(&chunk) {
                    changes.push(chunk);
                }
            }
        }
        changes
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.enable_life();
    w.actors.clear();
    w.set(70, 20, 70, 5);
    for x in 71..=74 {
        w.set(x, 20, 70, 6);
    }
    assert!(connected(&w, [74, 20, 70]));
    w.set(75, 20, 70, 6);
    assert!(!connected(&w, [75, 20, 70]));
    w.set(75, 20, 70, 0);
    w.bag.slots.fill(crate::bag::Stack::default());
    w.bag.slots[0] = crate::bag::Stack {
        id: 6,
        count: 2,
        wear: 0,
    };
    w.sync_bag();
    w.creative = false;
    w.place([78, 20, 70]).unwrap();
    assert_eq!(w.get(78, 20, 70), PLACED);
    w.set(70, 20, 70, 0);
    let mut peak = 0;
    for _ in 0..240 {
        w.game_time += 0.1;
        let before = (71..=74).filter(|x| w.get(*x, 20, 70) == 6).count();
        w.tick_foliage(0.1);
        let after = (71..=74).filter(|x| w.get(*x, 20, 70) == 6).count();
        assert!(before.saturating_sub(after) <= 2);
        peak = peak.max(w.foliage.queue.len());
    }
    for x in 71..=74 {
        assert_eq!(w.get(x, 20, 70), 0);
    }
    assert_eq!(w.get(78, 20, 70), PLACED);
    assert!(peak <= LIMIT);
    w.save(&dir.join("leaf-world.bin"))?;
    let mut loaded = World::load(&dir.join("leaf-world.bin"))?;
    assert_eq!(loaded.get(78, 20, 70), PLACED);
    assert_eq!(loaded.mine([78, 20, 70]).unwrap(), 6);
    drop(loaded);
    drop(w);
    // Real release18 migrates without rewriting any voxel and preserves its exact pre-upgrade file.
    let p = dir.join("actual-v18.bin");
    let original = std::fs::read(&p)?;
    let mut w = World::load(&p)?;
    assert_eq!(w.loaded_version, 18);
    let hash = crate::world::checksum(&w.blocks);
    let bag = w.bag.clone();
    w.save(&p)?;
    assert_eq!(std::fs::read(p.with_extension("v18-backup.bin"))?, original);
    drop(w);
    let w = World::load(&p)?;
    assert_eq!(w.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(crate::world::checksum(&w.blocks), hash);
    assert_eq!(w.bag, bag);
    println!(
        "V024_LEAF_DISTANCE4_GRADUAL_BUDGET2_PLACED62_SAVE19_MINEITEM6_ACTUAL18_BYTEBACKUP_PASS"
    );
    Ok(())
}

pub fn fixture(w: &mut World, s: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.enable_life();
    w.creative = true;
    w.actors.clear();
    w.bag.slots.fill(crate::bag::Stack::default());
    w.player = [60.5, 10., 65.5, 0., -0.1];
    s.rain = false;
    s.third_person = false;
    s.front_camera = false;
    match name {
        "waterabove" | "waterbelow" | "waterup" | "watergap" => {
            for y in 9..=13 {
                for z in 56..=66 {
                    for x in 55..=66 {
                        w.set(x, y, z, 23);
                    }
                }
            }
            w.player = if name == "waterabove" {
                [60.5, 14.5, 64.5, 0., -0.5]
            } else if name == "watergap" {
                [60.5, 10.33, 64.5, 0., -0.1]
            } else if name == "waterup" {
                [60.5, 10., 64.5, 0., 0.9]
            } else {
                [60.5, 10., 64.5, 0., -0.1]
            };
        }
        "leafbefore" | "leafdecay" => {
            for y in 10..=13 {
                w.set(60, y, 61, 5);
            }
            for y in 13..=14 {
                for z in 60..=62 {
                    for x in 59..=61 {
                        if w.get(x, y, z) != 5 {
                            w.set(x, y, z, 6);
                        }
                    }
                }
            }
            w.set(64, 14, 61, PLACED);
        }
        "grass" => {
            w.set(60, 11, 62, 21);
        }
        "reachnear" => {
            w.player[4] = 0.;
            w.set(60, 11, 60, 3);
        }
        "reachfar" => {
            w.player[4] = 0.;
            w.set(60, 11, 59, 3);
        }
        _ => {}
    }
    w.sync_bag();
}
