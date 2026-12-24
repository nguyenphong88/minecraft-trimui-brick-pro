use crate::world::World;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Stack {
    pub id: u16,
    pub count: u16,
    pub wear: u16,
}
pub fn limit(id: u16) -> u16 {
    crate::registry::item(id).map_or(0, |d| d.stack_limit)
}
pub fn valid(s: Stack) -> bool {
    if s.count == 0 {
        return s == Stack::default();
    }
    crate::registry::ItemId::from_legacy(s.id).is_some()
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bag {
    pub enabled: bool,
    pub slots: [Stack; 36],
    pub cursor: Stack,
    pub hotbar: u8,
    pub overflow: [u16; 64],
}
impl Default for Bag {
    fn default() -> Self {
        Self {
            enabled: false,
            slots: [Stack::default(); 36],
            cursor: Stack::default(),
            hotbar: 0,
            overflow: [0; 64],
        }
    }
}
impl Bag {
    pub fn active(&self) -> Stack {
        self.slots[self.hotbar.min(8) as usize]
    }
    pub fn add(&mut self, mut s: Stack) -> Result<(), &'static str> {
        if s.count == 0 {
            return Ok(());
        }
        let backup = self.clone();
        if !valid(Stack { count: 1, ..s }) || !crate::registry::valid_wear(s.id, s.wear) {
            return Err("INVALID ITEM");
        }
        let cap = limit(s.id);
        if cap == 0 {
            return Err("INVALID ITEM");
        }
        for x in &mut self.slots {
            if x.id == s.id && x.wear == s.wear && x.count < cap {
                let n = (cap - x.count).min(s.count);
                x.count += n;
                s.count -= n;
            }
        }
        for x in &mut self.slots {
            if s.count == 0 {
                break;
            }
            if x.count == 0 {
                let n = cap.min(s.count);
                *x = Stack { count: n, ..s };
                s.count -= n;
            }
        }
        if s.count > 0 {
            *self = backup;
            return Err("INVENTORY FULL");
        }
        Ok(())
    }
    pub fn take(&mut self, id: u16, mut n: u16) -> Result<(), &'static str> {
        let have = self.total(id);
        if have < n {
            return Err("NOT ENOUGH ITEMS");
        }
        for x in self
            .slots
            .iter_mut()
            .chain(std::iter::once(&mut self.cursor))
        {
            if x.id == id {
                let k = x.count.min(n);
                x.count -= k;
                n -= k;
                if x.count == 0 {
                    *x = Stack::default()
                }
            }
        }
        Ok(())
    }
    pub fn total(&self, id: u16) -> u16 {
        self.slots
            .iter()
            .chain(std::iter::once(&self.cursor))
            .filter(|s| s.id == id)
            .map(|s| s.count)
            .sum()
    }
    pub fn click(&mut self, index: usize, one: bool) -> Result<(), &'static str> {
        if index >= 36 {
            return Err("INVALID SLOT");
        }
        let s = &mut self.slots[index];
        if self.cursor.count == 0 {
            if one {
                let n = (s.count + 1) / 2;
                self.cursor = Stack { count: n, ..*s };
                s.count -= n;
                if s.count == 0 {
                    *s = Stack::default()
                }
            } else {
                std::mem::swap(s, &mut self.cursor)
            }
        } else if s.count == 0 || s.id == self.cursor.id && s.wear == self.cursor.wear {
            let n = (limit(self.cursor.id) - s.count).min(if one { 1 } else { self.cursor.count });
            if n == 0 {
                return Err("STACK FULL");
            }
            if s.count == 0 {
                *s = Stack {
                    count: 0,
                    ..self.cursor
                }
            }
            s.count += n;
            self.cursor.count -= n;
            if self.cursor.count == 0 {
                self.cursor = Stack::default()
            }
        } else if !one {
            std::mem::swap(s, &mut self.cursor)
        } else {
            return Err("DIFFERENT ITEM");
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.hotbar > 8 {
            return Err("invalid hotbar");
        }
        for s in self.slots.iter().chain(std::iter::once(&self.cursor)) {
            if !valid(*s)
                || s.count > limit(s.id)
                || s.count > 0 && !crate::registry::valid_wear(s.id, s.wear)
            {
                return Err("invalid stack");
            }
        }
        Ok(())
    }
}
impl World {
    pub fn enable_slots(&mut self) {
        if self.bag.enabled {
            return;
        }
        let counts = self.inventory;
        let tools = self.tools;
        self.bag = Bag::default();
        self.bag.enabled = true;
        for (id, n) in counts.iter().enumerate().skip(1) {
            let mut left = *n;
            while left > 0 {
                let k = left.min(limit(id as u16).max(1));
                if self
                    .bag
                    .add(Stack {
                        id: id as u16,
                        count: k,
                        wear: 0,
                    })
                    .is_err()
                {
                    break;
                }
                left -= k;
            }
            self.bag.overflow[id] = left;
        }
        for (i, wear) in tools.iter().enumerate() {
            if *wear > 0
                && self
                    .bag
                    .add(Stack {
                        id: 240 + i as u16,
                        count: 1,
                        wear: *wear,
                    })
                    .is_err()
            {
                self.bag.overflow[60 + i] = *wear;
            }
        }
        if let Some(index) = self
            .bag
            .slots
            .iter()
            .position(|s| s.id == self.selected as u16 && s.count > 0)
        {
            if index < 9 {
                self.bag.hotbar = index as u8;
            } else {
                self.bag.slots.swap(0, index);
                self.bag.hotbar = 0;
            }
        }
        for a in &mut self.actors {
            if a.kind == 0 && a.health == 4 || a.kind == 1 && a.health == 8 {
                a.health = 20;
            }
        }
        self.sync_bag();
        self.dirty = true;
        println!("INVENTORY_SLOTS_ENABLED slots36 hotbar9 overflow_preserved=true");
    }
    pub fn sync_bag(&mut self) {
        if !self.bag.enabled {
            return;
        }
        self.inventory.fill(0);
        for s in self
            .bag
            .slots
            .iter()
            .chain(std::iter::once(&self.bag.cursor))
        {
            if s.id < 64 {
                self.inventory[s.id as usize] += s.count;
            }
        }
        self.tools = [0; 3];
        let active = self.bag.active();
        if (240..=242).contains(&active.id) {
            self.tools[(active.id - 240) as usize] = active.wear;
        }
        if crate::content::placeable(active.id as u8) {
            self.selected = active.id as u8;
        }
    }
    pub fn bag_reconcile(&mut self, before: &World) -> Result<(), &'static str> {
        if !self.bag.enabled {
            return Ok(());
        }
        for id in 1..64 {
            let old = before.inventory[id];
            let new = self.inventory[id];
            if new < old {
                self.bag.take(id as u16, old - new)?;
            }
        }
        for id in 1..64 {
            let old = before.inventory[id];
            let new = self.inventory[id];
            if new > old {
                self.bag.add(Stack {
                    id: id as u16,
                    count: new - old,
                    wear: 0,
                })?;
            }
        }
        for i in 0..3 {
            if self.tools[i] < before.tools[i] && self.bag.active() == before.bag.active() {
                let damage = before.tools[i] - self.tools[i];
                let s = &mut self.bag.slots[self.bag.hotbar as usize];
                if s.id == 240 + i as u16 {
                    s.wear = s.wear.saturating_sub(damage);
                    if s.wear == 0 {
                        *s = Stack::default()
                    }
                }
            }
        }
        self.sync_bag();
        self.bag.validate()?;
        Ok(())
    }
    pub fn bag_transaction<T>(
        &mut self,
        f: impl FnOnce(&mut World) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        if !self.bag.enabled {
            return f(self);
        }
        let before = self.clone();
        match f(self) {
            Ok(v) => match self.bag_reconcile(&before) {
                Ok(()) => Ok(v),
                Err(e) => {
                    *self = before;
                    Err(e)
                }
            },
            Err(e) => {
                *self = before;
                Err(e)
            }
        }
    }
    pub fn reclaim_overflow(&mut self) {
        for id in 1..64 {
            if self.bag.overflow[id] == 0 {
                continue;
            }
            let s = if id >= 60 {
                Stack {
                    id: 240 + (id - 60) as u16,
                    count: 1,
                    wear: self.bag.overflow[id],
                }
            } else {
                Stack {
                    id: id as u16,
                    count: 1,
                    wear: 0,
                }
            };
            if self.bag.add(s).is_ok() {
                if id >= 60 {
                    self.bag.overflow[id] = 0
                } else {
                    self.bag.overflow[id] -= 1;
                }
            }
        }
        self.sync_bag();
        self.dirty = true;
    }
    pub fn rotate_hotbar(&mut self, step: i32) {
        self.bag.hotbar = (self.bag.hotbar as i32 + step).rem_euclid(9) as u8;
        self.sync_bag();
        self.dirty = true;
    }
}
pub const BYTES: usize = 8 + 4 + 37 * 6 + 128;
pub fn encode(b: &Bag) -> Vec<u8> {
    let mut out = b"BRKSLOT1".to_vec();
    out.extend_from_slice(&[b.enabled as u8, b.hotbar, 0, 0]);
    for s in b.slots.iter().chain(std::iter::once(&b.cursor)) {
        for n in [s.id, s.count, s.wear] {
            out.extend_from_slice(&n.to_le_bytes())
        }
    }
    for n in b.overflow {
        out.extend_from_slice(&n.to_le_bytes())
    }
    out
}
pub fn decode(b: &[u8]) -> Result<Bag, &'static str> {
    if b.len() != BYTES || &b[..8] != b"BRKSLOT1" || b[8] > 1 || b[10..12] != [0, 0] {
        return Err("invalid slots header");
    }
    let mut out = Bag::default();
    out.enabled = b[8] == 1;
    out.hotbar = b[9];
    let mut i = 12;
    for s in out.slots.iter_mut().chain(std::iter::once(&mut out.cursor)) {
        let mut n = [0u16; 3];
        for v in &mut n {
            *v = u16::from_le_bytes(b[i..i + 2].try_into().unwrap());
            i += 2;
        }
        *s = Stack {
            id: n[0],
            count: n[1],
            wear: n[2],
        };
    }
    for n in &mut out.overflow {
        *n = u16::from_le_bytes(b[i..i + 2].try_into().unwrap());
        i += 2;
    }
    out.validate()?;
    Ok(out)
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut b = Bag::default();
    b.enabled = true;
    b.add(Stack {
        id: 4,
        count: 130,
        wear: 0,
    })
    .unwrap();
    assert_eq!(
        [b.slots[0].count, b.slots[1].count, b.slots[2].count],
        [64, 64, 2]
    );
    b.click(0, true).unwrap();
    assert_eq!(b.cursor.count, 32);
    b.click(2, true).unwrap();
    assert_eq!(b.slots[2].count, 3);
    assert_eq!(b.total(4), 130);
    assert_eq!(decode(&encode(&b)).unwrap(), b);
    b.add(Stack {
        id: 8,
        count: 120,
        wear: 0,
    })
    .unwrap();
    b.add(Stack {
        id: 32,
        count: 17,
        wear: 0,
    })
    .unwrap();
    let totals = [b.total(4), b.total(8), b.total(32)];
    let mut rng = 4040u32;
    for _ in 0..4096 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let _ = b.click((rng as usize >> 8) % 36, rng & 1 != 0);
        b.validate().unwrap();
        assert_eq!([b.total(4), b.total(8), b.total(32)], totals);
    }
    for s in &mut b.slots {
        *s = Stack {
            id: 3,
            count: 64,
            wear: 0,
        }
    }
    let old = b.clone();
    assert!(b
        .add(Stack {
            id: 4,
            count: 1,
            wear: 0
        })
        .is_err());
    assert_eq!(b, old);
    let mut w = World::generate(4040);
    w.inventory[4] = 999;
    w.inventory[5] = 999;
    w.inventory[8] = 999;
    w.tools[0] = 60;
    w.selected = 8;
    w.enable_slots();
    assert_eq!(w.bag.active().id, 8);
    assert_eq!(w.selected, 8);
    assert!(w.bag.overflow.iter().any(|n| *n > 0));
    for (id, count) in [(4, 999), (5, 999), (8, 999)] {
        assert_eq!(w.bag.total(id) + w.bag.overflow[id as usize], count)
    }
    w.save(&dir.join("slots-world.bin"))?;
    let loaded = World::load(&dir.join("slots-world.bin"))?;
    assert_eq!(loaded.bag, w.bag);
    println!("BRICKRUST_SLOT36_STACK64_SPLIT_MERGE_FULL_ROLLBACK_OVERFLOW_SAVE_PASS");
    Ok(())
}

impl World {
    pub fn inventory_action(&mut self, index: usize, action: u8) -> Result<(), &'static str> {
        if index >= 36 {
            return Err("INVALID SLOT");
        }
        self.bag.validate()?;
        match action {
            0 | 1 => self.bag.click(index, action == 1)?,
            2 => self.bag.slots.swap(index, self.bag.hotbar as usize),
            3 if self.creative => {
                let mut list = crate::content::PLACEABLE.to_vec();
                list.extend_from_slice(&[32, 33, 37]);
                let current = self.bag.slots[index].id as u8;
                let at = list
                    .iter()
                    .position(|v| *v == current)
                    .map(|n| (n + 1) % list.len())
                    .unwrap_or(0);
                let id = list[at];
                self.bag.slots[index] = Stack {
                    id: id as u16,
                    count: limit(id as u16),
                    wear: 0,
                };
            }
            4 => self.reclaim_overflow(),
            5 => self.bag.quick_move(index)?,
            6 => self.bag.collect_same()?,
            _ => return Err("INVALID ACTION"),
        }
        self.bag.validate()?;
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
}

pub fn name(id: u16) -> &'static str {
    if let Some(n) = crate::expansion::name(id) {
        return n;
    }
    match id {
        240 => "WOOD PICK",
        241 => "STONE PICK",
        242 => "STONE AXE",
        32 => "BUCKET",
        33 => "WATER BUCKET",
        34 => "GUNPOWDER",
        35 => "BONE",
        36 => "ARROW",
        37 => "IRON INGOT",
        38 => "SLAB",
        39 => "EMERALD",
        _ => crate::content::NAMES
            .get(id as usize)
            .copied()
            .unwrap_or("UNKNOWN"),
    }
}

impl World {
    pub fn close_inventory(&mut self) {
        if !self.bag.enabled {
            return;
        }
        let carried = self.bag.cursor;
        if carried.count > 0 && self.bag.add(carried).is_ok() {
            self.bag.cursor = Stack::default();
        }
        self.reclaim_overflow();
        self.sync_bag();
        self.dirty = true;
    }
}

pub const CATALOG: [u16; crate::registry::ITEMS.len()] = native_catalog();
const fn native_catalog() -> [u16; crate::registry::ITEMS.len()] {
    let mut out = [0; crate::registry::ITEMS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = crate::registry::ITEMS[i].id.legacy();
        i += 1;
    }
    out
}
impl World {
    pub fn catalog_give(&mut self, index: usize) -> Result<(), &'static str> {
        if !self.creative {
            return Err("CREATIVE ONLY");
        }
        let id = *CATALOG.get(index).ok_or("INVALID ITEM")?;
        self.bag.slots[self.bag.hotbar as usize] = Stack {
            id,
            count: limit(id),
            wear: crate::registry::initial_wear(id),
        };
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
}

impl World {
    pub fn owned_count(&self, id: u16) -> u32 {
        if self.bag.enabled {
            let held = self.bag.total(id) as u32;
            let overflow = if id < 60 {
                self.bag.overflow[id as usize] as u32
            } else if (240..=242).contains(&id) {
                u32::from(self.bag.overflow[60 + (id - 240) as usize] > 0)
            } else {
                0
            };
            held + overflow
        } else if id < 64 {
            self.inventory[id as usize] as u32
        } else {
            0
        }
    }
}
