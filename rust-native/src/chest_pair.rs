//! Paired chest view: two independent persisted27slot stores, one atomic54slot UI.
use crate::{
    bag::{Bag, Stack},
    container_world::Contents,
    containers::move_stack,
    world::World,
};
impl World {
    pub fn chest_keys(&self, i: usize) -> Vec<[i32; 3]> {
        let Some(o) = self.objects.get(i).filter(|o| o.kind == 16) else {
            return vec![];
        };
        let axis = if o.facing < 2 { 0 } else { 2 };
        let neighbors = |p: [i32; 3]| {
            self.objects
                .iter()
                .filter(|b| {
                    b.kind == 16
                        && b.facing == o.facing
                        && b.p[1] == p[1]
                        && (b.p[axis] - p[axis]).abs() == 1
                        && b.p[2 - axis] == p[2 - axis]
                })
                .map(|b| b.p)
                .collect::<Vec<_>>()
        };
        let n = neighbors(o.p);
        let mut keys = vec![o.p];
        if n.len() == 1 && neighbors(n[0]) == vec![o.p] {
            keys.push(n[0]);
            keys.sort();
        }
        keys
    }
    pub fn paired_chest_click(
        &mut self,
        i: usize,
        index: usize,
        one: bool,
        quick: bool,
    ) -> Result<(), &'static str> {
        let keys = self.chest_keys(i);
        if keys.len() != 2 {
            return Err("NOT A DOUBLE CHEST");
        };
        let mut bag = self.bag.clone();
        bag.validate()?;
        let mut chests = vec![];
        for p in &keys {
            let Some(Contents::Chest(c)) = self.containers.entries.get(p) else {
                return Err("MISSING CHEST STORE");
            };
            chests.push(c.clone());
        }
        let mut slots: Vec<Stack> = chests.iter().flat_map(|c| c.slots).collect();
        if index >= 90 {
            return Err("INVALID SLOT");
        }
        if index < 54 {
            if quick {
                move_stack(&mut slots[index], &mut bag.slots, u16::MAX)?;
            } else {
                let mut b = Bag::default();
                b.slots[0] = slots[index];
                b.cursor = bag.cursor;
                b.click(0, one)?;
                slots[index] = b.slots[0];
                bag.cursor = b.cursor;
            }
        } else {
            let b = index - 54;
            if quick {
                move_stack(&mut bag.slots[b], &mut slots, u16::MAX)?;
            } else {
                bag.click(b, one)?;
            }
        }
        for (k, c) in chests.iter_mut().enumerate() {
            c.slots.copy_from_slice(&slots[k * 27..k * 27 + 27]);
            c.reclaim()?;
            c.validate()?;
        }
        bag.validate()?;
        for (p, c) in keys.into_iter().zip(chests) {
            self.containers.entries.insert(p, Contents::Chest(c));
        }
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        println!("DOUBLE_CHEST_ACTION slot={} quick={}", index, quick);
        Ok(())
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.creative = false;
    w.player = [60.5, 10., 65.5, 0., 0.];
    w.place_object([60, 10, 60], 16).unwrap();
    w.place_object([61, 10, 60], 16).unwrap();
    w.enable_containers().unwrap();
    assert_eq!(w.chest_keys(0), w.chest_keys(1));
    assert_eq!(w.container_slots(0).unwrap().len(), 54);
    let stack = |id, count, wear| Stack { id, count, wear };
    w.bag.slots[0] = stack(4, 64, 0);
    w.bag.slots[1] = stack(241, 1, 17);
    w.sync_bag();
    w.container_click(0, 54, false, true).unwrap();
    w.container_click(1, 55, false, true).unwrap();
    assert_eq!(w.bag.total(4), 0);
    assert_eq!(w.bag.total(241), 0);
    w.bag.cursor = stack(64, 32, 0);
    w.container_click(1, 53, false, false).unwrap();
    assert_eq!(w.container_slots(0).unwrap()[53], stack(64, 32, 0));
    let path = dir.join("v020-double-chest.bin");
    w.save(&path)?;
    let mut r = World::load(&path)?;
    assert_eq!(r.container_slots(1), w.container_slots(0));
    assert_eq!(r.bag, w.bag);
    r.container_click(1, 1, false, true).unwrap();
    assert_eq!(r.bag.slots.iter().find(|s| s.id == 241).unwrap().wear, 17);
    let before = (r.bag.clone(), r.containers.clone());
    assert!(r.container_click(0, 90, false, true).is_err());
    assert_eq!((r.bag.clone(), r.containers.clone()), before);
    assert!(r.place_object([62, 10, 60], 16).is_err());
    assert_eq!(r.objects.len(), 2);
    r.bag.slots.fill(stack(3, 64, 0));
    r.sync_bag();
    let before = (r.bag.clone(), r.containers.clone());
    assert!(r.container_click(0, 53, false, true).is_err());
    assert_eq!((r.bag.clone(), r.containers.clone()), before);
    for p in [[60, 10, 60], [61, 10, 60]] {
        if let Some(Contents::Chest(c)) = r.containers.entries.get_mut(&p) {
            c.slots.fill(Stack::default());
        }
    }
    r.break_object_legacy([60, 10, 60]).unwrap();
    assert_eq!(r.chest_keys(0).len(), 1);
    assert_eq!(r.container_slots(0).unwrap().len(), 27);
    r.save(&path)?;
    assert_eq!(World::load(&path)?.objects.len(), 1);
    println!("V020_DOUBLE_CHEST54_BOTH_HALVES_ATOMIC_TRANSFER_WEAR_LASTSLOT_FULLBAG_TRIPLE_REJECT_SAVE_REOPEN_SPLIT_PASS");
    Ok(())
}
