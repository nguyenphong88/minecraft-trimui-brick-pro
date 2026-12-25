//! Sunmeadow. Herd state is stored in the two reserved bytes of each actor.
use crate::{
    actors::{solid, Actor, MAX_ACTORS},
    bag::Stack,
    container_world::Contents,
    mobs::distance,
    village::{cottage, landscape, object, put},
    world::World,
};
const CHEST: [i32; 3] = [94, 14, 104];
fn stack(id: u16, count: u16) -> Stack {
    Stack {
        count,
        ..crate::gear::full(id)
    }
}
fn feed(a: &Actor) -> (u16, &'static str) {
    match a.kind {
        4 | 9 => (66, "WHEAT"),
        10 => {
            let k = crate::addons::active().herd.lure;
            (k, crate::bag::name(k))
        }
        5 => (75, "CARROT"),
        6 => (88, "SEEDS"),
        7 => (187, "MINT"),
        _ => (0, ""),
    }
}
fn harvest(a: &Actor) -> Option<(u16, u16, u16, u8, &'static str)> {
    Some(match a.kind {
        4 => (196, 29, 2, 75, "WOOL"),
        6 => (0, 193, 1, 45, "EGG"),
        9 => (84, 195, 1, 60, "MILK"),
        10 => {
            let h = &crate::addons::active().herd;
            (0, h.gift, 1, h.delay, crate::bag::name(h.gift))
        }
        _ => return None,
    })
}
impl World {
    pub fn herd_hint(&self, i: usize) -> Option<String> {
        let a = self.actors.get(i)?;
        let (food, name) = feed(a);
        if food == 0 {
            return None;
        }
        if a.young > 0 {
            return Some(format!("YOUNG {}S  B {}", a.young, name));
        }
        if a.rest > 0 {
            return Some(format!("REST {}S", a.rest));
        }
        if self.bag.active().id == food {
            return Some(format!("B PAIR  2 {}", name));
        }
        Some(
            match a.kind {
                4 => "B SHEARS / WHEAT",
                6 => "B EMPTY HAND / SEEDS",
                9 => "B BOTTLE / WHEAT",
                10 => "B EMPTY HAND / FEED",
                5 => "B PAIR  2 CARROT",
                _ => "B PAIR  2 MINT",
            }
            .into(),
        )
    }
    pub fn herd_action(&self, i: usize) -> bool {
        let Some(a) = self.actors.get(i) else {
            return false;
        };
        let food = feed(a).0;
        let held = self.bag.active().id;
        self.life.enabled
            && self.bag.enabled
            && a.health > 0
            && food != 0
            && (held == food || harvest(a).is_some_and(|h| h.0 == held))
    }
    pub(crate) fn room_for(&self, i: usize, p: [f32; 3], a: &Actor) -> bool {
        let r = a.radius();
        !solid(self, p, r, a.height())
            && distance(p, [self.player[0], self.player[1], self.player[2]]) > r + 0.35
            && self
                .actors
                .iter()
                .enumerate()
                .all(|(j, b)| i == j || b.health == 0 || distance(p, b.pos) > r + b.radius())
    }
    pub fn tick_herd(&mut self) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.health == 0 || a.young == 0 && a.rest == 0 {
                continue;
            }
            if a.young == 1 {
                let mut adult = a.clone();
                adult.young = 0;
                if !self.room_for(i, a.pos, &adult) {
                    continue;
                }
            }
            let a = &mut self.actors[i];
            a.rest = a.rest.saturating_sub(1);
            a.young = a.young.saturating_sub(1);
            self.dirty = true;
        }
    }
    pub fn tend(&mut self, i: usize) -> Result<&'static str, &'static str> {
        if !self.herd_action(i) {
            return Err("NO ANIMAL ACTION");
        }
        let a = &self.actors[i];
        if a.rest > 0 {
            return Err("ANIMAL RESTING");
        }
        let mut bag = self.bag.clone();
        let item = bag.active().id;
        let msg = if item == feed(a).0 {
            if a.young > 0 {
                if a.young <= 1 {
                    return Err("NEEDS SPACE");
                }
                if !self.creative {
                    bag.take(item, 1)?;
                }
                self.actors[i].young = a.young.saturating_sub(30).max(1);
                "YOUNG FED"
            } else {
                if self.actors.len() >= MAX_ACTORS {
                    return Err("HERD LIMIT");
                }
                let j = self
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(j, b)| {
                        *j != i
                            && b.kind == a.kind
                            && b.health > 0
                            && b.young == 0
                            && b.rest == 0
                            && distance(a.pos, b.pos) < 6.
                            && self.visible(
                                [a.pos[0], a.pos[1] + 0.5, a.pos[2]],
                                [b.pos[0], b.pos[1] + 0.5, b.pos[2]],
                            )
                    })
                    .min_by(|(_, b), (_, c)| {
                        distance(a.pos, b.pos).total_cmp(&distance(a.pos, c.pos))
                    })
                    .map(|(j, _)| j)
                    .ok_or("NEED A NEARBY PAIR")?;
                let mut child = a.clone();
                child.young = 120;
                child.health = a.max_health();
                child.cooldown = 0.;
                child.vy = 0.;
                child.walk = 0.;
                let [x, y, z] = a.pos.map(|c| c.floor() as i32);
                child.pos = [
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                    (-1, -1),
                ]
                .into_iter()
                .map(|(dx, dz)| [x + dx, y, z + dz])
                .filter(|&[x, y, z]| {
                    crate::content::opaque(self.get(x, y - 1, z)) && self.get(x, y, z) == 0
                })
                .map(|[x, y, z]| [x as f32 + 0.5, y as f32, z as f32 + 0.5])
                .find(|p| self.room_for(MAX_ACTORS, *p, &child))
                .ok_or("NEED FREE GROUND")?;
                if !self.creative {
                    bag.take(item, 2)?;
                }
                self.actors[i].rest = 60;
                self.actors[j].rest = 60;
                self.actors.push(child);
                "NEWBORN IN HERD"
            }
        } else {
            if a.young > 0 {
                return Err("TOO YOUNG");
            }
            let (tool, mut id, n, t, mut label) = harvest(a).ok_or("NO PRODUCE")?;
            if a.kind == 4 && self.tags[i] == "jeb_" {
                id = crate::art_pack::RAINBOW_WOOL_ITEM;
                label = "RAINBOW WOOL";
            }
            if !self.creative {
                let s = &mut bag.slots[bag.hotbar as usize];
                if tool == 196 {
                    s.wear = s.wear.saturating_sub(1);
                    if s.wear == 0 {
                        *s = Stack::default();
                    }
                } else if tool == 84 {
                    s.count -= 1;
                    if s.count == 0 {
                        *s = Stack::default();
                    }
                }
            }
            bag.add(stack(id, n))?;
            self.actors[i].rest = t;
            label
        };
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        Ok(msg)
    }
    pub fn garden_action(&self, p: [i32; 3]) -> bool {
        self.life.enabled
            && self.bag.enabled
            && match self.get(p[0], p[1], p[2]) {
                105 => matches!(
                    self.bag.active().id,
                    0 | 6 | 66 | 75..=77 | 88 | 187 | 197 | 198
                ),
                61 => {
                    self.bag.active().count == 0
                        && self.life.crops.iter().any(|c| c.p == p && c.kind >= 5)
                }
                _ => false,
            }
    }
    pub fn garden_use(&mut self, p: [i32; 3]) -> Result<&'static str, &'static str> {
        if !self.garden_action(p) {
            return Err("NO GARDEN ACTION");
        }
        let mut bag = self.bag.clone();
        let msg = if self.get(p[0], p[1], p[2]) == 105 {
            let id = bag.active().id;
            if id == 0 || !self.creative && bag.total(id) < 4 {
                return Err("USE 4 LEAVES OR CROPS");
            }
            if !self.creative {
                bag.take(id, 4)?;
            }
            bag.add(stack(91, 1))?;
            "COMPOST READY"
        } else {
            let c = self
                .life
                .crops
                .iter_mut()
                .find(|c| c.p == p)
                .ok_or("NO CROP")?;
            if c.stage < 7 {
                return Err("NOT RIPE");
            }
            bag.add(stack(if c.kind == 5 { 197 } else { 198 }, 2))?;
            c.stage = 3;
            c.growth = 0.;
            "PICKED - WILL REGROW"
        };
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        Ok(msg)
    }
}
pub fn generate(w: &mut World) {
    w.objects.clear();
    w.job_sites.clear();
    w.actors.clear();
    w.game_time = 110.;
    landscape(w, 6);
    layout(w);
}
pub(crate) fn layout(w: &mut World) {
    w.player = [96.5, 14., 108.5, 0., -0.12];
    w.spawn = [96.5, 14., 108.5];
    w.enable_economy();
    w.enable_life();
    object(w, CHEST, 16, 0);
    put(w, 93, 14, 104, 9);
    put(w, 95, 14, 104, 105);
    object(w, [92, 14, 104], 17, 0);
    cottage(w, 89, 81, 1, 0, 3);
    cottage(w, 104, 81, 1, 1, 3);
    for z in 87..=115 {
        for x in 95..=97 {
            put(w, x, 13, z, 107);
        }
    }
    for x in 77..=115 {
        for z in [89, 103, 110] {
            put(w, x, 13, z, 85);
        }
    }
    for x in [90, 102] {
        for z in [90, 102, 109] {
            for y in 14..=16 {
                put(w, x, y, z, 108);
            }
            w.set(x, 17, z, 75);
        }
    }
    for (k, x) in [84, 108].into_iter().enumerate() {
        for z in 92..=99 {
            put(w, x, 13, z, 23);
            for dx in [-3, -2, -1, 1, 2, 3] {
                let kind = if k == 0 {
                    (z - 92) % 4
                } else {
                    [4, 5, 6, 5][((z - 92) % 4) as usize]
                };
                w.set(x + dx, 13, z, 60);
                w.life.crops.push(crate::world_life::Crop {
                    p: [x + dx, 14, z],
                    kind: kind as u8,
                    stage: if dx == 1 { 4 } else { 7 },
                    growth: 0.,
                });
                w.set(x + dx, 14, z, 61);
            }
        }
    }
    // Open-sided dairy, loft and tiled gables.
    for dx in -5i32..=5 {
        for z in 74..=85 {
            let h = 19 + (5 - dx.abs()) / 2;
            put(w, 96 + dx, h, z, if z % 3 == 0 { 109 } else { 110 });
            if z == 75 || z == 84 {
                for y in 19..h {
                    put(w, 96 + dx, y, z, if dx == 0 { 109 } else { 108 });
                }
            }
        }
    }
    for x in [73, 119] {
        for z in [83, 92, 101, 110] {
            for y in 14..=18 {
                put(w, x, y, z, 5);
            }
            for dx in -2i32..=2 {
                for dz in -2i32..=2 {
                    for dy in -1i32..=1 {
                        if dx.abs() + dz.abs() + dy.abs() * 2 <= 4 && (dx != 0 || dz != 0 || dy > 0)
                        {
                            put(w, x + dx, 18 + dy, z + dz, 6);
                        }
                    }
                }
            }
        }
    }
    for x in [92, 100] {
        for z in [76, 83] {
            for y in 14..19 {
                put(w, x, y, z, 108);
            }
        }
    }
    for x in 93..=99 {
        for y in 14..=18 {
            put(w, x, y, 76, if y == 16 { 51 } else { 110 });
        }
    }
    for x in 93..=95 {
        for y in 14..=14 + (95 - x) {
            put(w, x, y, 78, 106);
        }
    }
    for x in [93, 99] {
        w.set(x, 17, 83, 75);
    }
    let base = crate::actors::initial(w);
    for (i, x) in [89, 104].into_iter().enumerate() {
        let mut a = base[6].clone();
        a.pos = [x as f32 + 0.5, 14., 87.5];
        a.yaw = std::f32::consts::PI;
        w.actors.push(a);
        let t = &mut w.economy.traders[i];
        t.identity = (i + 1) as u32;
        t.job = Some(w.job_sites[i].0);
        t.profession = crate::trading::job_profession(w.job_sites[i].1);
    }
    for (i, kind) in [9, 4, 5, 6, 7].into_iter().enumerate() {
        let x = 96 + [0, -6, 6, -12, 12][i];
        let z = if i == 0 { 96 } else { 114 };
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                if (dx.abs() == 3 || dz.abs() == 3)
                    && !(dx == 0 && dz == if i == 0 { 3 } else { -3 })
                {
                    put(
                        w,
                        x + dx,
                        14,
                        z + dz,
                        if (dx + dz) % 4 == 0 { 106 } else { 108 },
                    );
                }
            }
        }
        for side in [-1., 1.] {
            let mut a = base[8].clone();
            a.kind = kind;
            a.health = a.max_health();
            a.pos = [x as f32 + 0.5 + side, 14., z as f32 + 0.5];
            a.yaw = if i == 0 { std::f32::consts::PI } else { 0. };
            a.phase = i as f32;
            w.actors.push(a);
        }
    }
    w.enable_containers().unwrap();
    if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&CHEST) {
        for (i, (id, n)) in [
            (196, 1),
            (84, 6),
            (66, 16),
            (75, 8),
            (88, 8),
            (187, 8),
            (197, 8),
            (198, 8),
            (77, 8),
            (91, 8),
            (6, 16),
            (14, 12),
            (193, 4),
            (67, 6),
            (37, 4),
            (15, 8),
            (51, 6),
            (29, 8),
            (201, 2),
            (202, 8),
            (203, 16),
            (204, 16),
            (205, 16),
            (206, 16),
            (76, 6),
            (195, 1),
            (194, 3),
        ]
        .into_iter()
        .enumerate()
        {
            c.slots[i] = stack(id, n);
        }
    }
    w.seed_fluids();
    w.dirty = true;
}
pub fn paint(p: &mut [u8]) {
    for t in 326usize..368 {
        if (347..352).contains(&t) {
            continue;
        }
        for y in 0..16i32 {
            for x in 0..16i32 {
                let dx = x - 8;
                let dy = y - 8;
                let d = dx * dx + dy * dy;
                let light =
                    ((x * 17 + y * 37 + x * y * 13) % 27) - 13 + if x + y < 14 { 10 } else { 0 };
                let c: u32 = match t {
                    334 => {
                        if y == 0 || y == 8 || x == 0 || x == 15 {
                            0x503220
                        } else if y < 4 {
                            0x759139
                        } else {
                            0xb37138
                        }
                    }
                    335 => {
                        if x == 3 || x == 12 {
                            0x934737
                        } else if (x * 3 + y) % 5 == 1 {
                            0xffdd6c
                        } else {
                            0xd5a339
                        }
                    }
                    336 => {
                        if x % 8 == 0 || y % 8 == 0 {
                            0x325546
                        } else if dx.abs() + dy.abs() < 6 {
                            0xa6d484
                        } else {
                            0x488868
                        }
                    }
                    337 => {
                        if y % 4 == 0 || (x + y / 4 * 6) % 16 == 0 {
                            0x26485b
                        } else {
                            0x477e95
                        }
                    }
                    338 => {
                        if (dx.abs() + dy.abs()) % 6 < 2 {
                            0xc56e31
                        } else {
                            0xf1cb62
                        }
                    }
                    339 => {
                        if y % 5 == 0 || (x + y / 5 * 4) % 8 == 0 {
                            0xe4b887
                        } else {
                            0xae4031
                        }
                    }
                    352..=367 => {
                        let k = (t - 352) / 4;
                        let s = ((t - 352) % 4) as i32;
                        let top = 10 - 3 * s;
                        if y < top {
                            0
                        } else if s == 3
                            && ((dx + 4).pow(2) + (y - 8).pow(2) < if k == 2 { 6 } else { 10 }
                                || (dx - 3).pow(2) + (y - 5).pow(2) < 8)
                        {
                            [0xb7275a, 0x76efaf, 0xbc1647, 0xf44321][k]
                        } else if dx.abs() <= 1 {
                            0x4f912d
                        } else if (y + if dx > 0 { x } else { 16 - x }) % 6 < 3
                            && dx.abs() < 3 + s
                            && y < 14
                        {
                            if (x + y) % 2 == 0 {
                                0x72b731
                            } else {
                                0x34843e
                            }
                        } else {
                            0
                        }
                    }
                    326 => {
                        if d + dy * dy / 3 < 38 && dx.abs() <= 4 + y / 9 {
                            if x + y < 17 {
                                0xfff3cc
                            } else {
                                0xd59e63
                            }
                        } else {
                            0
                        }
                    }
                    327 => {
                        if d < 9 {
                            0xffb61e
                        } else if d + dy * dy / 2 < 44 {
                            0xfff7d2
                        } else {
                            0
                        }
                    }
                    328 | 341 => {
                        if (y == 2 && dx.abs() < 4) || (y > 3 && y < 13 && dx.abs() == 4) {
                            0x82b9ca
                        } else if y > 2 && y < 14 && dx.abs() <= if y < 6 { 2 } else { 4 } {
                            if t == 328 {
                                0xfffbed
                            } else {
                                0xf686ac
                            }
                        } else {
                            0
                        }
                    }
                    329 => {
                        if y < 10 && ((dx - dy).abs() < 2 || (dx + dy).abs() < 2) && dx.abs() < 6 {
                            0xb9dce1
                        } else if y >= 9 && ((dx.abs() - 3).pow(2) + (y - 11).pow(2) - 5).abs() <= 3
                        {
                            0xdb5028
                        } else {
                            0
                        }
                    }
                    330 | 331 | 346 => {
                        if y < 6 && dx.abs() < 4 - (4 - y).abs() {
                            0x53903c
                        } else if d < 36 {
                            if t == 330 {
                                if (x + y) % 4 == 0 {
                                    0xf25176
                                } else {
                                    0xa50e47
                                }
                            } else if t == 346 {
                                0xa13719
                            } else {
                                0xf3411f
                            }
                        } else {
                            0
                        }
                    }
                    332 | 333 | 340 | 342 => {
                        if dy >= -3 && dy <= 5 && dx.abs() < 7 - (dy + 3) / 3 {
                            if y <= 7 {
                                [0xeb551f, 0xbe2658, 0xf7cc4d, 0x982752][match t {
                                    332 => 0,
                                    333 => 1,
                                    340 => 2,
                                    _ => 3,
                                }]
                            } else if y == 8 {
                                0xffdea0
                            } else {
                                0x9e5227
                            }
                        } else {
                            0
                        }
                    }
                    343..=345 => {
                        if d < 40 {
                            if (x + 3 * y) % 7 == 0 {
                                0x743019
                            } else if t == 344 && y == 8 {
                                0x73b047
                            } else if t == 343 {
                                0xeb9631
                            } else if t == 344 {
                                0xf9d592
                            } else {
                                0xc98e4b
                            }
                        } else {
                            0
                        }
                    }
                    _ => 0,
                };
                let i = ((t / 16 * 16 + y as usize) * 256 + t % 16 * 16 + x as usize) * 4;
                for j in 0..3 {
                    p[i + j] = ((((c >> (16 - 8 * j)) & 255) as i32 + light).clamp(0, 255)) as u8;
                }
                p[i + 3] = if c == 0 { 0 } else { 255 };
            }
        }
    }
}
pub fn scene(w: &mut World, slot: &mut u8, s: &mut crate::settings::Settings, n: &str) {
    *slot = 21;
    *w = crate::realms::generate(21);
    s.rain = false;
    s.weather_mode = 1;
    s.third_person = false;
    w.player = match n {
        "garden" => [107.5, 15.2, 102., 0., -0.52],
        "herd" | "calf" => [96.5, 14., 99., 0., -0.31],
        "pantry" => [94.5, 14., 107., 0., -0.4],
        _ => [96.5, 20., 110.5, 0., -0.46],
    };
    w.bag.slots.fill(Stack::default());
    w.bag.hotbar = 0;
    for (i, id) in [66, 196, 84, 193, 197, 198, 201, 202, 211]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = stack(id, if i == 0 { 6 } else { 1 });
    }
    w.sync_bag();
    if n == "calf" {
        w.tend(2).unwrap();
        w.player = [96.5, 14., 98.6, 0., -0.42];
    }
    println!("V031_CAPTURE {}", n);
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::storage::{active, slot_path, switch};
    use std::fs;
    let data = dir.join("meadow");
    fs::create_dir_all(&data)?;
    let old = fs::read("/seed/actual-v24.bin")?;
    let file = slot_path(&data, 18);
    fs::write(&file, &old)?;
    let mut before = World::load(&file)?;
    assert_eq!(before.loaded_version, 24);
    let sum = crate::world::checksum(&before.blocks);
    let mut v = switch(&data, 18, &mut before, 21)?;
    assert_eq!(fs::read(file.with_extension("v24-backup.bin"))?, old);
    assert_eq!(active(&data)?, 21);
    for i in 0..3 {
        assert_eq!(crate::realms::target(i, 9), Some(i + 21));
        assert_eq!(crate::realms::cursor(i + 21), 9);
    }
    assert_eq!(v.actors.len(), 12);
    assert_eq!(v.life.crops.len(), 96);
    for a in &v.actors {
        assert!(
            !solid(&v, a.pos, a.radius(), a.height()),
            "spawn {:?}",
            a.pos
        )
    }
    for i in 0..2 {
        assert!(v.job_valid(&v.economy.traders[i]));
    }
    let chest = v.object_at(CHEST).unwrap();
    assert_eq!(v.container_slots(chest).unwrap()[0].wear, 64);
    v.creative = false;
    v.bag.hotbar = 0;
    v.bag.slots.fill(Stack::default());
    fn held(v: &mut World, id: u16, n: u16) {
        v.bag.slots[0] = if n == 0 {
            Stack::default()
        } else {
            stack(id, n)
        };
        v.sync_bag();
    }
    held(&mut v, 66, 1);
    assert!(v.tend(2).is_err());
    assert_eq!(v.actors.len(), 12);
    for (i, id) in [(2, 66), (4, 66), (6, 75), (8, 88), (10, 187)] {
        held(&mut v, id, 2);
        v.tend(i).unwrap();
        assert_eq!(v.bag.active().count, 0);
        assert_eq!(v.actors[i].rest, 60);
    }
    assert_eq!(v.actors.len(), 17);
    held(&mut v, 66, 1);
    v.tend(12).unwrap();
    assert_eq!(v.actors[12].young, 90);
    let fruit = [106, 14, 93];
    assert_eq!(v.garden_use(fruit), Ok("PICKED - WILL REGROW"));
    assert_eq!(v.bag.total(197), 2);
    let mut back = switch(&data, 21, &mut v, 18)?;
    assert_eq!(crate::world::checksum(&back.blocks), sum);
    assert_eq!(back.bag.total(197), 2);
    let mut w = switch(&data, 18, &mut back, 21)?;
    assert_eq!(w.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(w.actors, v.actors);
    assert_eq!(w.life.crops, v.life.crops);
    println!("V031_V24_BACKUP_HERD_CROPS_REOPEN_PASS");
    for _ in 0..2400 {
        w.tick_farming(0.05);
    }
    assert!(w.actors.iter().all(|a| a.young == 0 && a.rest == 0));
    held(&mut w, 0, 0);
    w.garden_use(fruit).unwrap();
    w.bag.slots.fill(stack(8, 64));
    held(&mut w, 196, 1);
    assert!(w.tend(4).is_err());
    assert_eq!(w.bag.active().wear, 64);
    assert_eq!(w.actors[4].rest, 0);
    w.bag.slots.fill(Stack::default());
    held(&mut w, 196, 1);
    w.tend(4).unwrap();
    assert_eq!(w.bag.total(29), 2);
    assert_eq!(w.bag.active().wear, 63);
    held(&mut w, 84, 1);
    w.tend(2).unwrap();
    assert_eq!(w.bag.active().id, 195);
    w.food_state.remaining = 5.;
    w.eat_selected().unwrap();
    assert_eq!(w.food_state.remaining, 0.);
    assert_eq!(w.bag.active().id, 84);
    held(&mut w, 0, 0);
    w.tend(8).unwrap();
    assert_eq!(w.bag.total(193), 1);
    held(&mut w, 0, 0);
    assert!(w.tend(8).is_err());
    held(&mut w, 6, 4);
    w.garden_use([95, 14, 104]).unwrap();
    assert_eq!(w.bag.total(91), 1);
    for _ in 0..120 {
        w.tick_actors(0.04);
    }
    w.save(&slot_path(&data, 21))?;
    assert_eq!(World::load(&slot_path(&data, 21))?.actors, w.actors);
    println!("V031_PRODUCE_FEED_MILK_COMPOST_ROLLBACK_PASS");
    for (id, out) in [(193, 194), (198, 213)] {
        let mut f = crate::containers::Furnace {
            input: stack(id, 1),
            fuel: stack(14, 1),
            ..Default::default()
        };
        for _ in 0..210 {
            f.tick().unwrap();
        }
        assert_eq!(f.output, stack(out, 1));
    }
    let mut iron = crate::crafting_grid::Grid::default();
    for (i, id) in [(0, 37), (3, 37), (6, 15)] {
        iron.cells[i] = stack(id, 1);
    }
    assert_eq!(iron.recipe(3), Some(54));
    assert_eq!(crate::containers::smelt(193), Some(194));
    assert_eq!(crate::containers::smelt(198), Some(213));
    for id in [
        194, 195, 197, 198, 199, 200, 207, 208, 209, 210, 211, 212, 213,
    ] {
        assert!(crate::survival::food_profile(id).is_some());
    }
    let mut w = crate::v010::arena();
    w.creative = false;
    w.set(63, 10, 60, 9);
    for i in 123..140 {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        let mut j = 0;
        let r = &crate::content::RECIPES[i];
        for &(id, n) in r.cost {
            for _ in 0..n {
                w.grid.cells[[0, 1, 3, 4][j]] = crate::gear::full(id as u16);
                j += 1;
            }
        }
        assert_eq!(w.grid.recipe(2), Some(i));
        w.grid_craft(true).unwrap();
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n);
        }
    }
    for id in 201..=206 {
        w.bag.slots[0] = crate::gear::full(id);
        w.bag.hotbar = 0;
        w.sync_bag();
        w.place([60, 10, 57]).unwrap();
        assert_eq!(w.get(60, 10, 57), (id - 96) as u8);
        assert_eq!(w.mine([60, 10, 57]).unwrap() as u16, id);
    }

    for (kind, id) in [(3, 77), (4, 187), (5, 197), (6, 198)] {
        w.enable_life();
        let x = 52 + kind as i32;
        w.set(x, 9, 54, 60);
        held(&mut w, id, 1);
        w.farm_use([x, 9, 54]).unwrap();
        assert_eq!(w.life.crops.last().unwrap().kind, kind);
    }
    println!("V031_BLOCK6_CRAFT17_FOOD13_PASS");
    Ok(())
}
