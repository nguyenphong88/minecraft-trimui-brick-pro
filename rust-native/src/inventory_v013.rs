//! Inventory interactions preserve ID, count and remaining tool durability.
use crate::bag::{limit, Bag, Stack};
impl Bag {
    pub fn quick_move(&mut self, index: usize) -> Result<(), &'static str> {
        self.validate()?;
        if index >= 36 {
            return Err("INVALID SLOT");
        }
        if self.cursor.count > 0 {
            return Err("PUT CURSOR STACK DOWN FIRST");
        }
        let src = self.slots[index];
        if src.count == 0 {
            return Err("EMPTY SLOT");
        }
        let mut left = src.count;
        let range = if index < 9 { 9..36 } else { 0..9 };
        // Fill compatible existing stacks before using an empty slot.
        for dest in range.clone() {
            let s = &mut self.slots[dest];
            if s.id == src.id && s.wear == src.wear {
                let n = (limit(src.id) - s.count).min(left);
                s.count += n;
                left -= n;
            }
        }
        for dest in range {
            if left == 0 {
                break;
            }
            if self.slots[dest].count == 0 {
                let n = limit(src.id).min(left);
                self.slots[dest] = Stack { count: n, ..src };
                left -= n;
            }
        }
        if left == src.count {
            return Err("DESTINATION FULL");
        }
        self.slots[index] = if left == 0 {
            Stack::default()
        } else {
            Stack { count: left, ..src }
        };
        Ok(())
    }
    pub fn collect_same(&mut self) -> Result<(), &'static str> {
        self.validate()?;
        if self.cursor.count == 0 {
            return Err("PICK UP A STACK FIRST");
        }
        let cap = limit(self.cursor.id);
        if self.cursor.count == cap {
            return Err("CURSOR STACK FULL");
        }
        let before = self.cursor.count;
        for src in &mut self.slots {
            if src.id == self.cursor.id && src.wear == self.cursor.wear {
                let n = (cap - self.cursor.count).min(src.count);
                self.cursor.count += n;
                src.count -= n;
                if src.count == 0 {
                    *src = Stack::default()
                }
            }
        }
        if before == self.cursor.count {
            return Err("NO MATCHING STACKS");
        }
        Ok(())
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::world::World;
    let mut b = Bag::default();
    b.enabled = true;
    b.slots[0] = Stack {
        id: 4,
        count: 64,
        wear: 0,
    };
    b.slots[9] = Stack {
        id: 4,
        count: 60,
        wear: 0,
    };
    b.quick_move(0).unwrap();
    assert_eq!(b.slots[9].count, 64);
    assert_eq!(b.slots[10].count, 60);
    assert_eq!(b.total(4), 124);
    b.quick_move(10).unwrap();
    assert_eq!(b.slots[0].count, 60);
    assert_eq!(b.total(4), 124);
    b.click(0, true).unwrap();
    assert_eq!(b.cursor.count, 30);
    b.collect_same().unwrap();
    assert_eq!(b.cursor.count, 64);
    assert_eq!(b.total(4), 124);
    let old = b.clone();
    assert!(b.quick_move(9).is_err());
    assert_eq!(b, old);
    b.cursor = Stack::default();
    b.slots.fill(Stack {
        id: 3,
        count: 64,
        wear: 0,
    });
    b.slots[9] = Stack {
        id: 4,
        count: 20,
        wear: 0,
    };
    let old = b.clone();
    assert!(b.quick_move(9).is_err());
    assert_eq!(b, old);
    // Partial shift leaves remainder; never discards what cannot fit.
    b.slots[0] = Stack {
        id: 4,
        count: 62,
        wear: 0,
    };
    b.quick_move(9).unwrap();
    assert_eq!(b.slots[0].count, 64);
    assert_eq!(b.slots[9].count, 18);
    b.slots[1] = Stack {
        id: 240,
        count: 1,
        wear: 17,
    };
    b.slots[2] = Stack {
        id: 240,
        count: 1,
        wear: 59,
    };
    b.slots[10] = Stack::default();
    b.quick_move(1).unwrap();
    assert_eq!(
        b.slots[10],
        Stack {
            id: 240,
            count: 1,
            wear: 17
        }
    );
    assert_eq!(b.slots[2].wear, 59);
    assert!(b.quick_move(36).is_err());
    // Deterministic stress across all operations; preserve totals AND wear multiset.
    let mut b = Bag::default();
    b.enabled = true;
    for (i, s) in b.slots.iter_mut().enumerate() {
        *s = if i % 7 == 0 {
            Stack {
                id: 240,
                count: 1,
                wear: 1 + i as u16,
            }
        } else {
            Stack {
                id: if i % 2 == 0 { 4 } else { 29 },
                count: 1 + (i as u16 * 3) % 64,
                wear: 0,
            }
        }
    }
    fn signature(b: &Bag) -> std::collections::BTreeMap<(u16, u16), u32> {
        let mut m = std::collections::BTreeMap::new();
        for s in b.slots.iter().chain(std::iter::once(&b.cursor)) {
            if s.count > 0 {
                *m.entry((s.id, s.wear)).or_default() += s.count as u32
            }
        }
        m
    }
    let expected = signature(&b);
    let mut rng = 4040u32;
    for _ in 0..8192 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = ((rng >> 8) % 36) as usize;
        let _ = match rng % 4 {
            0 => b.quick_move(i),
            1 => b.collect_same(),
            _ => b.click(i, rng & 16 != 0),
        };
        b.validate().unwrap();
        assert_eq!(signature(&b), expected);
    }
    let mut w = World::generate(4040);
    w.bag = b;
    w.sync_bag();
    let path = dir.join("v013-inventory.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(w.bag, reopened.bag);
    assert_eq!(signature(&reopened.bag), expected);
    assert_eq!(crate::bag::CATALOG.len(), crate::registry::ITEMS.len());
    for d in crate::registry::ITEMS {
        assert_eq!(
            crate::bag::CATALOG
                .iter()
                .filter(|id| **id == d.id.legacy())
                .count(),
            1
        )
    }
    println!("V013_QUICKMOVE_PARTIAL_FULL_CURSOR_COLLECT_WEAR_8192_CONSERVATION_SAVE_REOPEN_CATALOG_ALL37_PASS");
    Ok(())
}

// Deterministic disposable scenes for actual SDL button -> menu -> inventory -> save tests.
pub fn fixture(w: &mut crate::world::World, name: &str) {
    *w = crate::v010::arena();
    w.actors.clear();
    w.creative = true;
    w.bag = Bag::default();
    w.bag.enabled = true;
    w.bag.slots[0] = Stack {
        id: 4,
        count: 64,
        wear: 0,
    };
    w.bag.slots[9] = Stack {
        id: 4,
        count: 60,
        wear: 0,
    };
    w.bag.slots[1] = Stack {
        id: 240,
        count: 1,
        wear: 17,
    };
    w.bag.slots[2] = Stack {
        id: 240,
        count: 1,
        wear: 59,
    };
    w.bag.slots[3] = Stack {
        id: 241,
        count: 1,
        wear: 1,
    };
    if name == "collect" {
        w.bag.slots[0].count = 10;
        w.bag.cursor = Stack {
            id: 4,
            count: 2,
            wear: 0,
        };
    }
    w.sync_bag();
    println!("V013_INVENTORY_FIXTURE {}", name);
}
