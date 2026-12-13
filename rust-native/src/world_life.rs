//! Bounded native loose-item/world-life slice; not full Bedrock entity/POI parity.
use crate::{
    bag::Stack,
    world::{World, X, Y, Z},
};
pub const MAX_DROPS: usize = 128;
pub const LOOT_LIMIT: usize = 80;
pub const MAX_FIELDS: usize = 128;
#[derive(Clone, Debug, PartialEq)]
pub struct DropItem {
    pub serial: u32,
    pub stack: Stack,
    pub pos: [f32; 3],
    pub velocity: [f32; 3],
    pub age: u16,
    pub delay: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Soil {
    pub p: [i32; 3],
    pub moisture: u8,
    pub dry: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Crop {
    pub p: [i32; 3],
    pub kind: u8,
    pub stage: u8,
    pub growth: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Life {
    pub enabled: bool,
    pub next: u32,
    pub clock: f32,
    pub merge: f32,
    pub growth_clock: f32,
    pub drops: Vec<DropItem>,
    pub soils: Vec<Soil>,
    pub crops: Vec<Crop>,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            enabled: false,
            next: 1,
            clock: 0.,
            merge: 0.,
            growth_clock: 0.,
            drops: vec![],
            soils: vec![],
            crops: vec![],
        }
    }
}
fn valid_cell(p: [i32; 3]) -> bool {
    World::inside(p[0], p[1], p[2]) && p[1] > 0 && p[1] < Y
}
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}
impl Life {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.next == 0
            || self.drops.len() > MAX_DROPS
            || self.soils.len() > MAX_FIELDS
            || self.crops.len() > MAX_FIELDS
            || !self.clock.is_finite()
            || !(0. ..=0.05).contains(&self.clock)
            || !self.merge.is_finite()
            || !(0. ..=2.).contains(&self.merge)
            || !self.growth_clock.is_finite()
            || !(0. ..=1.).contains(&self.growth_clock)
        {
            return Err("WORLD LIFE LIMIT/CLOCK");
        }
        if !self.enabled && (self != &Self::default()) {
            return Err("DISABLED LIFE STATE");
        }
        let mut ids = std::collections::BTreeSet::new();
        for d in &self.drops {
            if d.serial == 0
                || d.serial >= self.next
                || !ids.insert(d.serial)
                || !crate::bag::valid(d.stack)
                || d.stack.count == 0
                || d.age > 6000
                || d.delay > 40
                || d.pos.iter().any(|v| !v.is_finite())
                || d.pos[0] < 0.125
                || d.pos[0] > X as f32 - 0.125
                || d.pos[2] < 0.125
                || d.pos[2] > Z as f32 - 0.125
                || d.pos[1] < 0.
                || d.pos[1] > Y as f32 + 16.
                || d.velocity.iter().any(|v| !v.is_finite() || v.abs() > 64.)
            {
                return Err("INVALID LOOSE ITEM");
            }
        }
        let mut cells = std::collections::BTreeSet::new();
        for s in &self.soils {
            if !valid_cell(s.p)
                || s.moisture > 7
                || !s.dry.is_finite()
                || !(0. ..=10.).contains(&s.dry)
                || !cells.insert(s.p)
            {
                return Err("INVALID FARMLAND");
            }
        }
        cells.clear();
        for c in &self.crops {
            if !valid_cell(c.p)
                || c.kind > 2
                || c.stage > 7
                || !c.growth.is_finite()
                || !(0. ..=120.).contains(&c.growth)
                || !cells.insert(c.p)
            {
                return Err("INVALID CROP");
            }
        }
        Ok(())
    }
    pub fn spawn(
        &mut self,
        stack: Stack,
        pos: [f32; 3],
        velocity: [f32; 3],
        delay: f32,
        cap: usize,
    ) -> Result<(), &'static str> {
        if !self.enabled
            || !delay.is_finite()
            || !(0. ..=2.).contains(&delay)
            || stack.count == 0
            || !crate::bag::valid(Stack {
                count: stack.count.min(crate::bag::limit(stack.id)),
                ..stack
            })
        {
            return Err("INVALID ITEM DROP");
        }
        let delay = (delay * 20.).round() as u16;
        let mut next = self.clone();
        let mut count = stack.count;
        let limit = crate::bag::limit(stack.id);
        for d in &mut next.drops {
            if d.stack.id == stack.id && d.stack.wear == stack.wear && distance(d.pos, pos) < 0.75 {
                let n = count.min(limit - d.stack.count);
                d.stack.count += n;
                count -= n;
                if n > 0 {
                    d.age = 0;
                    d.delay = d.delay.max(delay);
                }
                if count == 0 {
                    break;
                }
            }
        }
        while count > 0 {
            if next.drops.len() >= cap.min(MAX_DROPS) || next.next == u32::MAX {
                return Err("LOOSE ITEM LIMIT");
            }
            let n = count.min(limit);
            next.drops.push(DropItem {
                serial: next.next,
                stack: Stack { count: n, ..stack },
                pos,
                velocity,
                age: 0,
                delay,
            });
            next.next += 1;
            count -= n;
        }
        next.validate()?;
        *self = next;
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut b = b"BRKLIF01".to_vec();
        b.push(self.enabled as u8);
        b.extend(self.next.to_le_bytes());
        for f in [self.clock, self.merge, self.growth_clock] {
            b.extend(f.to_le_bytes());
        }
        b.extend((self.drops.len() as u16).to_le_bytes());
        for d in &self.drops {
            b.extend(d.serial.to_le_bytes());
            for n in [d.stack.id, d.stack.count, d.stack.wear] {
                b.extend(n.to_le_bytes());
            }
            for f in d.pos.into_iter().chain(d.velocity) {
                b.extend(f.to_le_bytes());
            }
            b.extend(d.age.to_le_bytes());
            b.extend(d.delay.to_le_bytes());
        }
        b.extend((self.soils.len() as u16).to_le_bytes());
        for s in &self.soils {
            for n in s.p {
                b.extend((n as u16).to_le_bytes());
            }
            b.push(s.moisture);
            b.extend(s.dry.to_le_bytes());
        }
        b.extend((self.crops.len() as u16).to_le_bytes());
        for c in &self.crops {
            for n in c.p {
                b.extend((n as u16).to_le_bytes());
            }
            b.extend([c.kind, c.stage]);
            b.extend(c.growth.to_le_bytes());
        }
        b.extend(crate::world::checksum(&b).to_le_bytes());
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() < 39
            || b.len() > 12000
            || &b[..8] != b"BRKLIF01"
            || b[8] > 1
            || crate::world::checksum(&b[..b.len() - 8])
                != u64::from_le_bytes(b[b.len() - 8..].try_into().unwrap())
        {
            return Err("WORLD LIFE CODEC");
        }
        struct Reader<'a> {
            b: &'a [u8],
            p: usize,
        }
        impl Reader<'_> {
            fn take<const N: usize>(&mut self) -> Result<[u8; N], &'static str> {
                let v = self
                    .b
                    .get(self.p..self.p + N)
                    .ok_or("LIFE TRUNCATED")?
                    .try_into()
                    .unwrap();
                self.p += N;
                Ok(v)
            }
            fn u16(&mut self) -> Result<u16, &'static str> {
                Ok(u16::from_le_bytes(self.take()?))
            }
            fn f32(&mut self) -> Result<f32, &'static str> {
                Ok(f32::from_le_bytes(self.take()?))
            }
            fn cell(&mut self) -> Result<[i32; 3], &'static str> {
                Ok([self.u16()? as i32, self.u16()? as i32, self.u16()? as i32])
            }
        }
        let mut r = Reader {
            b: &b[..b.len() - 8],
            p: 9,
        };
        let mut out = Self {
            enabled: b[8] != 0,
            next: u32::from_le_bytes(r.take()?),
            clock: r.f32()?,
            merge: r.f32()?,
            growth_clock: r.f32()?,
            ..Self::default()
        };
        let n = r.u16()? as usize;
        if n > MAX_DROPS {
            return Err("ITEM LIMIT");
        }
        for _ in 0..n {
            out.drops.push(DropItem {
                serial: u32::from_le_bytes(r.take()?),
                stack: Stack {
                    id: r.u16()?,
                    count: r.u16()?,
                    wear: r.u16()?,
                },
                pos: [r.f32()?, r.f32()?, r.f32()?],
                velocity: [r.f32()?, r.f32()?, r.f32()?],
                age: r.u16()?,
                delay: r.u16()?,
            });
        }
        let n = r.u16()? as usize;
        if n > MAX_FIELDS {
            return Err("FIELD LIMIT");
        }
        for _ in 0..n {
            out.soils.push(Soil {
                p: r.cell()?,
                moisture: r.take::<1>()?[0],
                dry: r.f32()?,
            });
        }
        let n = r.u16()? as usize;
        if n > MAX_FIELDS {
            return Err("CROP LIMIT");
        }
        for _ in 0..n {
            out.crops.push(Crop {
                p: r.cell()?,
                kind: r.take::<1>()?[0],
                stage: r.take::<1>()?[0],
                growth: r.f32()?,
            });
        }
        if r.p != r.b.len() {
            return Err("LIFE TRAILING");
        }
        out.validate()?;
        Ok(out)
    }
}
impl World {
    pub fn enable_life(&mut self) {
        self.enable_slots();
        self.life.enabled = true;
        self.dirty = true;
    }
    pub fn loot_transaction<T>(
        &mut self,
        pos: [f32; 3],
        f: impl FnOnce(&mut World) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        if !self.life.enabled {
            return self.bag_transaction(f);
        }
        let before = self.clone();
        let result = (|| {
            let value = f(self)?;
            for id in 1..64 {
                if self.inventory[id] > before.inventory[id] {
                    let s = Stack {
                        id: id as u16,
                        count: self.inventory[id] - before.inventory[id],
                        wear: 0,
                    };
                    self.life.spawn(s, pos, [0., 2., 0.], 0.5, LOOT_LIMIT)?;
                    self.inventory[id] = before.inventory[id];
                }
            }
            self.bag_reconcile(&before)?;
            Ok(value)
        })();
        if result.is_err() {
            *self = before;
        }
        result
    }
    pub fn drop_inventory_slot(&mut self, index: usize, one: bool) -> Result<(), &'static str> {
        if !self.life.enabled || index >= 36 {
            return Err("INVALID DROP SLOT");
        }
        let source = if self.bag.cursor.count > 0 {
            self.bag.cursor
        } else {
            self.bag.slots[index]
        };
        if source.count == 0 {
            return Err("EMPTY SLOT");
        }
        let count = if one { 1 } else { source.count };
        let dir = crate::world::direction(self.player[3], self.player[4]);
        let pos = [
            (self.player[0] + dir[0] * 0.35).clamp(0.125, X as f32 - 0.125),
            (self.player[1] + 1.1).clamp(0.25, Y as f32 + 15.),
            (self.player[2] + dir[2] * 0.35).clamp(0.125, Z as f32 - 0.125),
        ];
        self.life.spawn(
            Stack { count, ..source },
            pos,
            [dir[0] * 4., dir[1] * 4. + 1.5, dir[2] * 4.],
            2.,
            LOOT_LIMIT,
        )?;
        let slot = if self.bag.cursor.count > 0 {
            &mut self.bag.cursor
        } else {
            &mut self.bag.slots[index]
        };
        slot.count -= count;
        if slot.count == 0 {
            *slot = Stack::default();
        }
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
    pub fn drop_death_inventory(&mut self) -> bool {
        if !self.life.enabled || self.creative {
            return false;
        }
        let mut stash: Vec<Stack> = self
            .bag
            .slots
            .iter()
            .copied()
            .chain([self.bag.cursor])
            .chain(self.grid.cells)
            .filter(|s| s.count > 0)
            .collect();
        for (id, n) in self.bag.overflow.iter().enumerate() {
            if *n > 0 {
                stash.push(if (60..=62).contains(&id) {
                    Stack {
                        id: 240 + (id - 60) as u16,
                        count: 1,
                        wear: *n,
                    }
                } else {
                    Stack {
                        id: id as u16,
                        count: *n,
                        wear: 0,
                    }
                });
            }
        }
        let mut next = self.life.clone();
        let pos = [
            self.player[0],
            (self.player[1] + 0.5).clamp(0., Y as f32 + 16.),
            self.player[2],
        ];
        for (i, s) in stash.into_iter().enumerate() {
            let angle = i as f32 * 2.4;
            if next
                .spawn(
                    s,
                    pos,
                    [angle.sin() * 1.2, 2., angle.cos() * 1.2],
                    0.5,
                    MAX_DROPS,
                )
                .is_err()
            {
                println!("DEATH_DROP_CAPACITY_GUARD_BAG_PRESERVED");
                return false;
            }
        }
        self.life = next;
        self.bag.slots.fill(Stack::default());
        self.bag.cursor = Stack::default();
        self.bag.overflow.fill(0);
        self.grid.cells.fill(Stack::default());
        self.sync_bag();
        self.dirty = true;
        println!("DEATH_INVENTORY_DROPPED entities={}", self.life.drops.len());
        true
    }
    pub fn tick_loose_items(&mut self, dt: f32) -> (usize, usize) {
        if !self.life.enabled || !dt.is_finite() || dt <= 0. {
            return (0, 0);
        }
        self.life.clock += dt.min(0.05);
        let mut picked = 0;
        let mut expired = 0;
        while self.life.clock + 0.000001 >= 0.05 {
            self.life.clock = (self.life.clock - 0.05).max(0.);
            let mut drops = std::mem::take(&mut self.life.drops);
            for d in &mut drops {
                if (d.pos[0] - self.player[0]).hypot(d.pos[2] - self.player[2]) > 48. {
                    continue;
                }
                d.age = (d.age + 1).min(6000);
                d.delay = d.delay.saturating_sub(1);
                if d.age >= 6000 {
                    d.stack.count = 0;
                    expired += 1;
                    continue;
                }
                d.velocity[1] = (d.velocity[1] - 0.8).max(-20.);
                for axis in [0, 2, 1] {
                    let mut q = d.pos;
                    q[axis] += d.velocity[axis] * 0.05;
                    q[0] = q[0].clamp(0.125, X as f32 - 0.125);
                    q[2] = q[2].clamp(0.125, Z as f32 - 0.125);
                    q[1] = q[1].clamp(0.125, Y as f32 + 16.);
                    if crate::actors::solid(self, q, 0.125, 0.25) {
                        d.velocity[axis] = if axis == 1 {
                            -d.velocity[axis] * 0.2
                        } else {
                            0.
                        };
                        if d.velocity[axis].abs() < 0.3 {
                            d.velocity[axis] = 0.;
                        }
                    } else {
                        d.pos = q;
                    }
                }
                d.velocity[0] *= 0.98;
                d.velocity[2] *= 0.98;
                let p = [self.player[0], self.player[1], self.player[2]];
                if d.delay == 0
                    && self.health > 0
                    && (d.pos[0] - p[0]).abs() < 1.
                    && (d.pos[2] - p[2]).abs() < 1.
                    && d.pos[1] > p[1] - 0.5
                    && d.pos[1] < p[1] + 2.
                    && self.visible([p[0], p[1] + 1., p[2]], d.pos)
                {
                    let before = d.stack.count;
                    let _ =
                        crate::containers::move_stack(&mut d.stack, &mut self.bag.slots, u16::MAX);
                    picked += (before - d.stack.count) as usize;
                }
            }
            drops.retain(|d| d.stack.count > 0);
            self.life.drops = drops;
            self.life.merge += 0.05;
            if self.life.merge >= 2. {
                self.life.merge = 0.;
                let mut v = std::mem::take(&mut self.life.drops);
                for i in 0..v.len() {
                    for j in i + 1..v.len() {
                        let (a, b) = v.split_at_mut(j);
                        let a = &mut a[i];
                        let b = &mut b[0];
                        if a.stack.id == b.stack.id
                            && a.stack.wear == b.stack.wear
                            && distance(a.pos, b.pos) < 0.75
                        {
                            let n = b
                                .stack
                                .count
                                .min(crate::bag::limit(a.stack.id) - a.stack.count);
                            a.stack.count += n;
                            b.stack.count -= n;
                            if n > 0 {
                                a.age = a.age.min(b.age);
                                a.delay = a.delay.max(b.delay);
                            }
                        }
                    }
                }
                v.retain(|d| d.stack.count > 0);
                self.life.drops = v;
            }
            self.dirty = true;
        }
        if picked > 0 {
            self.sync_bag();
            println!("LOOSE_ITEM_PICKUP count={}", picked);
        }
        if expired > 0 {
            println!("LOOSE_ITEM_DESPAWN entities={}", expired);
        }
        (picked, expired)
    }
}

pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    fn arena() -> World {
        let mut w = crate::v010::arena();
        w.actors.clear();
        w.creative = false;
        w.player = [60.5, 10., 60.5, 0., 0.];
        w.bag = crate::bag::Bag::default();
        w.bag.enabled = true;
        w.sync_bag();
        w.enable_life();
        w
    }
    let mut w = arena();
    w.life
        .spawn(
            Stack {
                id: 64,
                count: 70,
                wear: 0,
            },
            [60.5, 10., 60.5],
            [0.; 3],
            0.5,
            LOOT_LIMIT,
        )
        .unwrap();
    assert_eq!(w.life.drops.len(), 2);
    for _ in 0..9 {
        w.tick_loose_items(0.05);
    }
    assert_eq!(w.bag.total(64), 0);
    w.tick_loose_items(0.05);
    assert_eq!(w.bag.total(64), 70);
    assert!(w.life.drops.is_empty());
    w.bag.slots.fill(Stack {
        id: 3,
        count: 64,
        wear: 0,
    });
    w.bag.slots[0] = Stack {
        id: 64,
        count: 63,
        wear: 0,
    };
    w.sync_bag();
    w.life
        .spawn(
            Stack {
                id: 64,
                count: 8,
                wear: 0,
            },
            [60.5, 10., 60.5],
            [0.; 3],
            0.,
            LOOT_LIMIT,
        )
        .unwrap();
    w.tick_loose_items(0.05);
    assert_eq!(w.life.drops[0].stack.count, 7);
    assert_eq!(w.bag.slots[0].count, 64);
    w.bag.slots[1] = Stack::default();
    w.tick_loose_items(0.05);
    assert!(w.life.drops.is_empty());
    assert_eq!(w.bag.total(64), 71);
    w.life
        .spawn(
            Stack {
                id: 241,
                count: 1,
                wear: 17,
            },
            [62.5, 10., 62.5],
            [0., 2., 0.],
            2.,
            LOOT_LIMIT,
        )
        .unwrap();
    let path = dir.join("v019-loose.bin");
    w.save(&path)?;
    let r = World::load(&path)?;
    assert_eq!(r.life, w.life);
    assert_eq!(r.bag, w.bag);
    std::fs::remove_file(path)?;
    let good = w.life.encode().unwrap();
    assert_eq!(Life::decode(&good).unwrap(), w.life);
    for i in 0..good.len() {
        let mut b = good.clone();
        b[i] ^= 1;
        assert!(Life::decode(&b).is_err());
    }
    let mut bad = good.clone();
    bad[31..33].copy_from_slice(&999u16.to_le_bytes());
    let n = bad.len();
    let h = crate::world::checksum(&bad[..n - 8]);
    bad[n - 8..].copy_from_slice(&h.to_le_bytes());
    assert!(Life::decode(&bad).is_err());
    let mut full = arena();
    for i in 0..LOOT_LIMIT {
        full.life
            .spawn(
                Stack {
                    id: 2,
                    count: 64,
                    wear: 0,
                },
                [20. + (i % 16) as f32 * 2., 10., 20. + (i / 16) as f32 * 2.],
                [0.; 3],
                0.,
                LOOT_LIMIT,
            )
            .unwrap();
    }
    full.bag.slots[0] = Stack {
        id: 240,
        count: 1,
        wear: 60,
    };
    full.sync_bag();
    full.set(62, 10, 60, 3);
    let before = (full.life.clone(), full.bag.clone());
    assert!(full.mine([62, 10, 60]).is_err());
    assert_eq!(full.get(62, 10, 60), 3);
    assert_eq!((full.life.clone(), full.bag.clone()), before);
    for i in LOOT_LIMIT..MAX_DROPS {
        full.life
            .spawn(
                Stack {
                    id: 2,
                    count: 64,
                    wear: 0,
                },
                [20. + (i % 16) as f32 * 2., 10., 20. + (i / 16) as f32 * 2.],
                [0.; 3],
                0.,
                MAX_DROPS,
            )
            .unwrap();
    }
    let old = full.bag.clone();
    assert!(!full.drop_death_inventory());
    assert_eq!(full.bag, old);
    let mut m = arena();
    m.bag.slots.fill(Stack {
        id: 2,
        count: 64,
        wear: 0,
    });
    m.bag.slots[0] = Stack {
        id: 240,
        count: 1,
        wear: 60,
    };
    m.sync_bag();
    m.set(62, 10, 60, 3);
    assert_eq!(m.mine([62, 10, 60]).unwrap(), 12);
    assert_eq!(m.bag.total(12), 0);
    assert_eq!(m.bag.slots[0].wear, 59);
    assert_eq!(m.life.drops[0].stack.id, 12);
    let mut death = arena();
    death.bag.slots[0] = Stack {
        id: 241,
        count: 1,
        wear: 17,
    };
    death.bag.slots[1] = Stack {
        id: 64,
        count: 16,
        wear: 0,
    };
    death.bag.cursor = Stack {
        id: 65,
        count: 2,
        wear: 0,
    };
    death.grid.cells[0] = Stack {
        id: 8,
        count: 3,
        wear: 0,
    };
    death.bag.overflow[4] = 130;
    death.spawn = [55.5, 10., 55.5];
    death.health = 0;
    let mut npc = World::generate(4040).actors[6].clone();
    npc.pos = [55.5, 10., 55.5];
    npc.health = 20;
    death.actors.push(npc);
    death.sync_bag();
    death.return_home();
    assert_eq!(death.health, 20);
    assert_eq!(death.actors[0].health, 20);
    assert!(!death.actor_blocks_player(death.player[..3].try_into().unwrap()));
    assert!(death.bag.slots.iter().all(|s| s.count == 0));
    assert_eq!(death.bag.cursor.count, 0);
    assert!(death.grid.cells.iter().all(|s| s.count == 0));
    assert!(death.bag.overflow.iter().all(|n| *n == 0));
    let total = |id: u16| {
        death
            .life
            .drops
            .iter()
            .filter(|d| d.stack.id == id)
            .map(|d| d.stack.count as u32)
            .sum::<u32>()
    };
    assert_eq!(total(64), 16);
    assert_eq!(total(65), 2);
    assert_eq!(total(8), 3);
    assert_eq!(total(4), 130);
    assert_eq!(
        death
            .life
            .drops
            .iter()
            .find(|d| d.stack.id == 241)
            .unwrap()
            .stack
            .wear,
        17
    );
    let mut ttl = arena();
    ttl.life
        .spawn(
            Stack {
                id: 4,
                count: 1,
                wear: 0,
            },
            [130.5, 10., 130.5],
            [0.; 3],
            2.,
            LOOT_LIMIT,
        )
        .unwrap();
    ttl.life.drops[0].age = 5999;
    ttl.tick_loose_items(0.05);
    assert_eq!(ttl.life.drops[0].age, 5999);
    ttl.player = [130.5, 10., 130.5, 0., 0.];
    assert_eq!(ttl.tick_loose_items(0.05).1, 1);
    assert!(ttl.life.drops.is_empty());
    let mut manual = arena();
    manual.bag.slots[0] = Stack {
        id: 241,
        count: 1,
        wear: 17,
    };
    manual.sync_bag();
    manual.drop_inventory_slot(0, false).unwrap();
    assert_eq!(manual.bag.slots[0].count, 0);
    assert_eq!(manual.life.drops[0].stack.wear, 17);
    assert_eq!(manual.life.drops[0].delay, 40);
    let mut water = arena();
    water.player = [65.5, 10., 65.5, 0., 0.];
    water.set(60, 10, 60, 23);
    water.set(61, 10, 60, 20);
    for _ in 0..20 {
        water.tick_fluids(0.25);
    }
    assert!(crate::water::is(water.get(61, 10, 60)));
    assert_eq!(water.bag.total(20), 0);
    assert_eq!(
        water
            .life
            .drops
            .iter()
            .filter(|d| d.stack.id == 20)
            .map(|d| d.stack.count)
            .sum::<u16>(),
        1
    );
    let p = dir.join("actual-v14.bin");
    if p.exists() {
        let bytes = std::fs::read(&p)?;
        let mut a = World::load(&p)?;
        assert_eq!(a.loaded_version, 14);
        let pin = (
            a.blocks.clone(),
            a.bag.clone(),
            a.containers.clone(),
            a.economy.clone(),
            a.actors.clone(),
            a.objects.clone(),
        );
        a.save(&p)?;
        let b = World::load(&p)?;
        assert_eq!(
            (
                b.blocks,
                b.bag,
                b.containers,
                b.economy,
                b.actors,
                b.objects
            ),
            pin
        );
        assert_eq!(std::fs::read(p.with_extension("v14-backup.bin"))?, bytes);
        std::fs::remove_file(p)?;
        println!("V019_ACTUAL_V14_BYTEBACKUP_BLOCKS_BAG_CONTAINERS_ECONOMY_ACTORS_PRESERVED_PASS");
    }
    println!("V019_LIFE_DELAY_PICKUP_PARTIAL_FULLBAG_WEAR_CODEC_CAP_ROLLBACK_DEATH_NPC_TTL_WATER_SAVE15_PASS");
    Ok(())
}
