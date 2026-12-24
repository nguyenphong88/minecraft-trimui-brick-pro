use crate::{
    bag::{limit, Bag, Stack},
    containers::{move_stack, Chest, Furnace},
    world::World,
};
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum Contents {
    Chest(Chest),
    Furnace {
        f: Furnace,
        overflow: Vec<(u8, Stack)>,
    },
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub enabled: bool,
    pub clock: f32,
    pub entries: BTreeMap<[i32; 3], Contents>,
}
fn split(id: u16, n: u16) -> Result<Vec<Stack>, &'static str> {
    if n == 0 {
        return Ok(vec![]);
    }
    let cap = limit(id);
    if cap == 0 {
        return Err("UNKNOWN LEGACY ITEM");
    };
    let mut left = n;
    let mut out = vec![];
    while left > 0 {
        let count = left.min(cap);
        out.push(Stack { id, count, wear: 0 });
        left -= count;
    }
    Ok(out)
}
impl World {
    pub fn enable_containers(&mut self) -> Result<(), &'static str> {
        // Stage all changes, including legacy fields, so malformed migration cannot partially commit.
        let mut store = self.containers.clone();
        let mut objects = self.objects.clone();
        store.enabled = true;
        for o in &mut objects {
            if !matches!(o.kind, 16 | 17) {
                continue;
            }
            if store.entries.contains_key(&o.p) {
                continue;
            }
            let content = if o.kind == 16 {
                Contents::Chest(Chest::from_legacy(&o.slots)?)
            } else {
                let mut f = Furnace::default();
                let mut overflow = vec![];
                for (slot, id, n) in [
                    (0, o.input as u16, o.input_n),
                    (1, 14, o.fuel),
                    (2, o.output as u16, o.output_n),
                ] {
                    let mut stacks = split(id, n)?;
                    if !stacks.is_empty() {
                        let first = stacks.remove(0);
                        match slot {
                            0 => f.input = first,
                            1 => f.fuel = first,
                            _ => f.output = first,
                        };
                        for s in stacks {
                            overflow.push((slot, s));
                        }
                    }
                }
                f.cook = (o.timer * 20.).floor().clamp(0., 199.) as u16;
                f.burn = (o.flags as u16 * 200).min(1600);
                f.validate()?;
                Contents::Furnace { f, overflow }
            };
            store.entries.insert(o.p, content);
            o.slots.fill(0);
            o.input = 0;
            o.output = 0;
            o.input_n = 0;
            o.output_n = 0;
            o.fuel = 0;
            o.timer = 0.;
            o.flags = 0;
        }
        store.validate(&objects)?;
        self.containers = store;
        self.objects = objects;
        Ok(())
    }
    pub fn container_slots(&self, i: usize) -> Option<Vec<Stack>> {
        let o = self.objects.get(i)?;
        Some(match self.containers.entries.get(&o.p)? {
            Contents::Chest(c) => {
                let keys = self.chest_keys(i);
                if keys.len() == 2 {
                    keys.iter()
                        .flat_map(|p| match self.containers.entries.get(p) {
                            Some(Contents::Chest(c)) => c.slots.to_vec(),
                            _ => vec![],
                        })
                        .collect()
                } else {
                    c.slots.to_vec()
                }
            }
            Contents::Furnace { f, .. } => vec![f.input, f.fuel, f.output],
        })
    }
    pub fn container_overflow(&self, i: usize) -> usize {
        self.objects
            .get(i)
            .and_then(|o| self.containers.entries.get(&o.p))
            .map_or(0, |c| match c {
                Contents::Chest(c) => c.legacy_overflow.len(),
                Contents::Furnace { overflow, .. } => overflow.len(),
            })
    }
    pub fn container_empty(&self, p: [i32; 3]) -> bool {
        self.containers.entries.get(&p).is_none_or(|c| match c {
            Contents::Chest(c) => {
                c.slots.iter().all(|s| s.count == 0) && c.legacy_overflow.is_empty()
            }
            Contents::Furnace { f, overflow } => {
                [f.input, f.fuel, f.output].iter().all(|s| s.count == 0)
                    && f.burn == 0
                    && overflow.is_empty()
            }
        })
    }
    pub fn container_click(
        &mut self,
        i: usize,
        index: usize,
        one: bool,
        quick: bool,
    ) -> Result<(), &'static str> {
        self.enable_containers()?;
        if self.chest_keys(i).len() == 2 {
            return self.paired_chest_click(i, index, one, quick);
        }
        let p = self.objects.get(i).ok_or("NO CONTAINER")?.p;
        let mut content = self
            .containers
            .entries
            .get(&p)
            .ok_or("NO CONTAINER")?
            .clone();
        let mut bag = self.bag.clone();
        bag.validate()?;
        let n = if matches!(&content, Contents::Chest(_)) {
            27
        } else {
            3
        };
        if index >= n + 36 {
            return Err("INVALID SLOT");
        }
        let mut slots = match &content {
            Contents::Chest(c) => c.slots.to_vec(),
            Contents::Furnace { f, .. } => vec![f.input, f.fuel, f.output],
        };
        let accept = |slot: usize, id: u16| -> bool {
            n == 27
                || slot == 0 && crate::containers::smelt(id).is_some()
                || slot == 1 && crate::production::fuel_ticks(id).is_some()
        };
        if index < n {
            if quick {
                move_stack(&mut slots[index], &mut bag.slots, u16::MAX)?;
            } else if n == 3 && index == 2 {
                let s = slots[index];
                if s.count == 0 {
                    return Err("NO OUTPUT");
                }
                let mut destination = [bag.cursor];
                move_stack(
                    &mut slots[index],
                    &mut destination,
                    if one { 1 } else { u16::MAX },
                )?;
                bag.cursor = destination[0];
            } else {
                if bag.cursor.count > 0 && !accept(index, bag.cursor.id) {
                    return Err("ITEM NOT ACCEPTED");
                }
                let mut temp = Bag::default();
                temp.slots[0] = slots[index];
                temp.cursor = bag.cursor;
                temp.click(0, one)?;
                slots[index] = temp.slots[0];
                bag.cursor = temp.cursor;
            }
        } else {
            let b = index - n;
            if quick {
                if n == 27 {
                    move_stack(&mut bag.slots[b], &mut slots, u16::MAX)?;
                } else {
                    let id = bag.slots[b].id;
                    let target = if accept(0, id) {
                        0
                    } else if accept(1, id) {
                        1
                    } else {
                        return Err("NOT FURNACE INPUT OR FUEL");
                    };
                    move_stack(
                        &mut bag.slots[b],
                        std::slice::from_mut(&mut slots[target]),
                        u16::MAX,
                    )?;
                }
            } else {
                bag.click(b, one)?;
            }
        }
        match &mut content {
            Contents::Chest(c) => {
                c.slots.copy_from_slice(&slots);
                c.reclaim()?;
            }
            Contents::Furnace { f, overflow } => {
                let changed_input = f.input.id != slots[0].id;
                f.input = slots[0];
                f.fuel = slots[1];
                f.output = slots[2];
                if changed_input {
                    f.cook = 0;
                }
                for (role, s) in overflow.iter_mut() {
                    let dest = match role {
                        0 => &mut f.input,
                        1 => &mut f.fuel,
                        _ => &mut f.output,
                    };
                    let _ = move_stack(s, std::slice::from_mut(dest), u16::MAX);
                }
                overflow.retain(|(_, s)| s.count > 0);
            }
        }
        bag.validate()?;
        self.containers.entries.insert(p, content);
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        println!("CONTAINER_ACTION kind={} slot={} quick={}", n, index, quick);
        Ok(())
    }
    pub fn tick_containers(&mut self, dt: f32) -> Vec<[i32; 2]> {
        if !self.containers.enabled || !dt.is_finite() || dt <= 0. {
            return vec![];
        }
        self.containers.clock += dt.min(3.);
        let mut ticks = 0;
        while self.containers.clock + 0.000001 >= 0.05 {
            self.containers.clock = (self.containers.clock - 0.05).max(0.);
            ticks += 1;
        }
        let mut edits = vec![];
        for (p, c) in &mut self.containers.entries {
            if let Contents::Furnace { f, .. } = c {
                let before = f.burn > 0;
                let produced_before = f.output.count;
                for _ in 0..ticks {
                    if f.tick().unwrap_or(false) {
                        self.dirty = true;
                    }
                }
                if !self.creative && f.output.count > produced_before {
                    self.gear.earn((f.output.count - produced_before) as u32);
                }
                if ticks > 0 && f.burn > 0 {
                    self.dirty = true;
                }
                if before != (f.burn > 0) {
                    edits.push([p[0] / 16, p[2] / 16]);
                }
            }
        }
        for o in &mut self.objects {
            if let Some(Contents::Furnace { f, .. }) = self.containers.entries.get(&o.p) {
                o.flags = u8::from(f.burn > 0);
                o.timer = f.cook as f32 / 20.;
            }
        }
        edits
    }
}
impl Store {
    pub fn validate(&self, objects: &[crate::objects::Object]) -> Result<(), &'static str> {
        if !self.clock.is_finite()
            || !(0.0..0.050001).contains(&self.clock)
            || self.entries.len() > 128
        {
            return Err("CONTAINER STORE LIMIT");
        }
        if !self.enabled && !self.entries.is_empty() {
            return Err("DISABLED CONTAINER DATA");
        }
        if self.enabled
            && objects.iter().filter(|o| matches!(o.kind, 16 | 17)).count() != self.entries.len()
        {
            return Err("CONTAINER COUNT");
        }
        if self.enabled
            && objects.iter().any(|o| {
                matches!(o.kind, 16 | 17)
                    && (o.slots.iter().any(|n| *n != 0)
                        || o.input != 0
                        || o.output != 0
                        || o.input_n != 0
                        || o.output_n != 0
                        || o.fuel != 0)
            })
        {
            return Err("DUPLICATE LEGACY CONTENTS");
        }
        for (p, c) in &self.entries {
            let kind = match c {
                Contents::Chest(c) => {
                    c.validate()?;
                    16
                }
                Contents::Furnace { f, overflow } => {
                    f.validate()?;
                    if overflow.len() > 4096 {
                        return Err("FURNACE OVERFLOW");
                    };
                    for (slot, s) in overflow {
                        if *slot > 2 || s.count == 0 {
                            return Err("OVERFLOW SLOT");
                        };
                        let mut b = Bag::default();
                        b.slots[0] = *s;
                        b.validate()?;
                    }
                    17
                }
            };
            if !objects.iter().any(|o| o.p == *p && o.kind == kind) {
                return Err("ORPHAN CONTAINER");
            }
        }
        Ok(())
    }
    pub fn encode(&self, objects: &[crate::objects::Object]) -> Result<Vec<u8>, &'static str> {
        self.validate(objects)?;
        let mut out = b"BRKSTO01".to_vec();
        out.push(self.enabled as u8);
        out.extend_from_slice(&self.clock.to_le_bytes());
        out.extend_from_slice(&(self.entries.len() as u16).to_le_bytes());
        for (p, c) in &self.entries {
            for n in p {
                out.extend_from_slice(&n.to_le_bytes());
            }
            let (kind, bytes) = match c {
                Contents::Chest(c) => (16, c.encode()?),
                Contents::Furnace { f, overflow } => {
                    let mut b = f.encode()?;
                    b.extend_from_slice(&(overflow.len() as u16).to_le_bytes());
                    for (slot, s) in overflow {
                        b.push(*slot);
                        for n in [s.id, s.count, s.wear] {
                            b.extend_from_slice(&n.to_le_bytes());
                        }
                    }
                    (17, b)
                }
            };
            out.push(kind);
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            out.extend_from_slice(&bytes);
        }
        Ok(out)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        struct R<'a> {
            b: &'a [u8],
            p: usize,
        }
        impl<'a> R<'a> {
            fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
                let s = self
                    .b
                    .get(self.p..self.p.checked_add(n).ok_or("SIZE")?)
                    .ok_or("TRUNCATED STORE")?;
                self.p += n;
                Ok(s)
            }
            fn u16(&mut self) -> Result<u16, &'static str> {
                Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
            }
            fn u32(&mut self) -> Result<u32, &'static str> {
                Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
            }
        }
        let mut r = R { b, p: 0 };
        if r.take(8)? != b"BRKSTO01" {
            return Err("STORE MAGIC");
        };
        let enabled = r.take(1)?[0];
        if enabled > 1 {
            return Err("STORE ENABLED");
        };
        let clock = f32::from_le_bytes(r.take(4)?.try_into().unwrap());
        let count = r.u16()? as usize;
        if count > 128 {
            return Err("STORE COUNT");
        };
        let mut out = Self {
            enabled: enabled == 1,
            clock,
            entries: BTreeMap::new(),
        };
        for _ in 0..count {
            let mut p = [0; 3];
            for n in &mut p {
                *n = r.u32()? as i32;
            }
            if !World::inside(p[0], p[1], p[2]) {
                return Err("STORE POSITION");
            };
            let kind = r.take(1)?[0];
            let len = r.u32()? as usize;
            if len > 30000 {
                return Err("RECORD BOUND");
            };
            let data = r.take(len)?;
            let content = match kind {
                16 => Contents::Chest(Chest::decode(data)?),
                17 => {
                    if data.len() < 40 {
                        return Err("FURNACE RECORD");
                    };
                    let f = Furnace::decode(&data[..38])?;
                    let n = u16::from_le_bytes(data[38..40].try_into().unwrap()) as usize;
                    if n > 4096 || data.len() != 40 + n * 7 {
                        return Err("FURNACE OVERFLOW SIZE");
                    };
                    let mut overflow = vec![];
                    for i in 0..n {
                        let o = 40 + i * 7;
                        overflow.push((
                            data[o],
                            Stack {
                                id: u16::from_le_bytes(data[o + 1..o + 3].try_into().unwrap()),
                                count: u16::from_le_bytes(data[o + 3..o + 5].try_into().unwrap()),
                                wear: u16::from_le_bytes(data[o + 5..o + 7].try_into().unwrap()),
                            },
                        ));
                    }
                    Contents::Furnace { f, overflow }
                }
                _ => return Err("STORE KIND"),
            };
            if out.entries.insert(p, content).is_some() {
                return Err("DUPLICATE CONTAINER");
            };
        }
        if r.p != b.len() {
            return Err("STORE TRAILING");
        };
        Ok(out)
    }
}

pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.creative = true;
    w.actors.clear();
    w.player = [65.5, 10., 65.5, 0., 0.];
    w.place_object([61, 10, 61], 16).unwrap();
    let c = w.object_at([61, 10, 61]).unwrap();
    w.objects[c].slots[4] = 999;
    w.objects[c].slots[18] = 999;
    w.place_object([63, 10, 61], 17).unwrap();
    let f = w.object_at([63, 10, 61]).unwrap();
    w.objects[f].input = 44;
    w.objects[f].input_n = 20;
    w.objects[f].fuel = 1;
    w.enable_containers().unwrap();
    assert_eq!(w.objects[c].slots, [0; 32]);
    assert!(w.container_overflow(c) > 0);
    let total = |w: &World, id: u16| -> u32 {
        let p = w.objects[c].p;
        if let Contents::Chest(c) = w.containers.entries.get(&p).unwrap() {
            c.slots
                .iter()
                .chain(c.legacy_overflow.iter())
                .filter(|s| s.id == id)
                .map(|s| s.count as u32)
                .sum()
        } else {
            0
        }
    };
    assert_eq!(total(&w, 4), 999);
    assert_eq!(total(&w, 18), 999);
    let path = dir.join("containers-world11.bin");
    w.save(&path)?;
    let mut next = World::load(&path)?;
    assert_eq!(next.containers, w.containers);
    assert!(next.break_object([61, 10, 61]).is_err());
    let stored = next.containers.clone();
    assert!(next.mine([61, 10, 61]).is_err());
    assert_eq!(next.containers, stored);
    // Cursor rejects furnaceoutputplacement, wrongfuel; invalidtransactions preserveallstate.
    next.bag.cursor = Stack {
        id: 4,
        count: 3,
        wear: 0,
    };
    let before = next.bag.clone();
    assert!(next.container_click(f, 1, false, false).is_err());
    assert_eq!(next.bag, before);
    next.bag.cursor = Stack::default();
    for _ in 0..100 {
        next.tick_objects(0.05);
    }
    let contents = next.containers.clone();
    next.save(&path)?;
    let mut next = World::load(&path)?;
    assert_eq!(next.containers, contents);
    for _ in 0..100 {
        next.tick_objects(0.05);
    }
    let fs = next.container_slots(f).unwrap();
    assert_eq!(
        fs[2],
        Stack {
            id: 37,
            count: 1,
            wear: 0
        }
    );
    next.container_click(f, 2, false, true).unwrap();
    assert_eq!(next.bag.total(37), 1);
    next.bag.cursor = Stack {
        id: 3,
        count: 1,
        wear: 0,
    };
    assert!(next.container_click(f, 2, false, false).is_err());
    // Store codec rejects duplicatepositions, trailing/truncatedandorphanreferences.
    let b = next.containers.encode(&next.objects).unwrap();
    assert!(Store::decode(&b[..b.len() - 1]).is_err());
    let mut bad = b.clone();
    bad.push(0);
    assert!(Store::decode(&bad).is_err());
    let store = Store::decode(&b).unwrap();
    assert!(store.validate(&[]).is_err());
    let old = dir.join("actual-v10.bin");
    if old.exists() {
        let bytes = std::fs::read(&old)?;
        let mut loaded = World::load(&old)?;
        let bag = loaded.bag.clone();
        let grid = loaded.grid.clone();
        loaded.enable_containers().unwrap();
        loaded.save(&old)?;
        assert_eq!(std::fs::read(old.with_extension("v10-backup.bin"))?, bytes);
        let back = World::load(&old)?;
        assert_eq!(back.bag, bag);
        assert_eq!(back.grid, grid);
    }
    let mut empty = crate::v010::arena();
    empty.actors.clear();
    empty.player = [65.5, 10., 65.5, 0., 0.];
    empty.creative = false;
    empty.bag = Bag::default();
    empty.bag.enabled = true;
    empty.place_object([61, 10, 61], 16).unwrap();
    empty.enable_containers().unwrap();
    empty.mine([61, 10, 61]).unwrap();
    assert!(empty.containers.entries.is_empty());
    assert!(empty.objects.is_empty());
    assert_eq!(empty.bag.total(16), 1);
    empty.save(&dir.join("empty-container-mined.bin"))?;
    println!("V016_WORLD_POSITION_CHEST27_LEGACY_OVERFLOW_FURNACE_BURN_SAVE_REOPEN_OUTPUT_TRANSACTION_V10BACKUP_V11_PASS");
    Ok(())
}
pub fn fixture(w: &mut World, name: &str) {
    *w = crate::v010::arena();
    w.creative = false;
    w.actors.clear();
    w.player = [60.5, 10., 65.5, 0., -0.3];
    w.bag = Bag::default();
    w.bag.enabled = true;
    let kind = if name.starts_with("chest") { 16 } else { 17 };
    w.place_object([60, 10, 62], kind).unwrap();
    if kind == 16 {
        w.objects[0].slots[4] = 130;
        w.objects[0].slots[18] = if name == "chestoverflow" { 80 } else { 2 };
        w.bag.slots[0] = Stack {
            id: 29,
            count: 16,
            wear: 0,
        };
    } else {
        w.bag.slots[0] = Stack {
            id: 44,
            count: 8,
            wear: 0,
        };
        w.bag.slots[1] = Stack {
            id: 14,
            count: 1,
            wear: 0,
        };
    }
    w.enable_containers().unwrap();
    w.sync_bag();
    println!("V016_CONTAINER_FIXTURE {}", name);
}
