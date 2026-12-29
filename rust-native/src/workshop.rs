//! Controller-first search, recipe batching and storage actions.
use crate::{
    bag::{self, Stack},
    container_world::Contents,
    content::{self, Output},
    game::Menu,
    world::World,
};
pub const GROUPS: [&str; 7] = [
    "ALL",
    "BUILD",
    "TOOLS",
    "FOOD",
    "MATERIAL",
    "OWNED",
    "CREATURES",
];
pub const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
fn group(id: u16) -> usize {
    if (225..=229).contains(&id) {
        return 6;
    }
    if crate::survival::food_profile(id).is_some() || (243..=246).contains(&id) {
        return 3;
    }
    if matches!(id,90|100..=124|140..=154|176|190|191|196|230|240..=242|257..=259|266..=268|271..=273) {
        2
    } else if matches!(id,1..=13|16..=24|29|38|44|47..=59|86|126..=137|155..=170|177..=186|201..=206|214..=217|231..=239|247..=256|262|263|269|270)
    {
        1
    } else {
        4
    }
}
#[derive(Default)]
pub struct Browser {
    mode: Option<Menu>,
    pub group: usize,
    pub ready: bool,
    pub query: String,
    pub typing: bool,
    pub tag: Option<usize>,
    pub key: usize,
    draft: String,
    pub rows: Vec<usize>,
    dirty: bool,
}
impl Browser {
    pub fn begin_tag(&mut self, i: usize, current: &str) {
        *self = Self {
            mode: Some(Menu::Catalog),
            typing: true,
            tag: Some(i),
            draft: current.to_owned(),
            ..Self::default()
        };
    }
    pub fn draft(&self) -> &str {
        &self.draft
    }
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }
    pub fn update(&mut self, menu: Menu, w: &World, cursor: &mut usize) {
        if !matches!(menu, Menu::Craft | Menu::Catalog) {
            self.mode = None;
            self.typing = false;
            return;
        }
        if self.mode != Some(menu) {
            *self = Self {
                mode: Some(menu),
                dirty: true,
                ..Self::default()
            };
        }
        if !self.dirty {
            return;
        }
        self.rows.clear();
        if menu == Menu::Catalog {
            for (i, &id) in bag::CATALOG.iter().enumerate() {
                if self.group != 0
                    && !(self.group == 5 && w.owned_count(id) > 0)
                    && self.group != group(id)
                {
                    continue;
                }
                if self.query.is_empty()
                    || bag::name(id).contains(&self.query)
                    || crate::registry::item(id).is_some_and(|it| {
                        it.key
                            .trim_start_matches("brickrust:")
                            .to_ascii_uppercase()
                            .contains(&self.query)
                    })
                {
                    self.rows.push(i);
                }
            }
        } else {
            for &i in content::CRAFT_BOOK {
                let r = &content::RECIPES[i];
                if self.ready && w.craft_ready(i).is_err() {
                    continue;
                }
                if self.query.is_empty()
                    || r.name.contains(&self.query)
                    || r.cost
                        .iter()
                        .any(|&(id, _)| bag::name(id as u16).contains(&self.query))
                {
                    self.rows.push(i);
                }
            }
        }
        *cursor = (*cursor).min(self.rows.len().saturating_sub(1));
        self.dirty = false;
    }
    pub fn input(&mut self, edge: &[bool; 15], cursor: &mut usize) -> bool {
        if self.typing {
            if edge[2] {
                self.typing = false;
            } else if edge[3] {
                self.query = self.draft.trim().to_owned();
                self.typing = false;
                self.dirty = true;
                *cursor = 0;
            } else if edge[1] {
                self.draft.pop();
            } else if edge[6] {
                self.draft.clear();
            } else if edge[7] && self.tag.is_some() {
                self.draft = "jeb_".into();
            } else if edge[0] && self.draft.len() < 16 {
                self.draft.push(LETTERS[self.key] as char);
            }
            return true;
        }
        if edge[3] {
            self.typing = true;
            self.key = 0;
            self.draft = self.query.clone();
            return true;
        }
        if self.mode == Some(Menu::Catalog) && edge[1] {
            self.group = (self.group + 1) % GROUPS.len();
            self.dirty = true;
            *cursor = 0;
            return true;
        }
        if self.mode == Some(Menu::Craft) && edge[6] {
            self.ready = !self.ready;
            self.dirty = true;
            *cursor = 0;
            return true;
        }
        false
    }
    pub fn navigate(&mut self, x: i32, y: i32) {
        self.key = (((self.key % 9) as i32 + x).rem_euclid(9)
            + 9 * ((self.key / 9) as i32 + y).rem_euclid(4)) as usize;
    }
}
impl World {
    // All trials touch a small bag snapshot. Never clone the terrain per recipe.
    pub fn craft_batch(&mut self, index: usize, limit: u16) -> Result<u16, &'static str> {
        if !self.bag.enabled || limit == 0 {
            return Err("SLOT INVENTORY REQUIRED");
        }
        self.can_craft(index)?;
        let r = &content::RECIPES[index];
        let output = match r.output {
            Output::Item(id, count) => Stack {
                id: id as u16,
                count,
                wear: crate::registry::initial_wear(id as u16),
            },
            Output::Tool(i) => Stack {
                id: 240 + i as u16,
                count: 1,
                wear: content::TOOL_MAX[i],
            },
            Output::Heal(_) => return Err("SINGLE USE ONLY"),
        };
        let mut bag = self.bag.clone();
        bag.validate()?;
        let mut n = 0;
        for _ in 0..limit.min(16) {
            let mut next = bag.clone();
            if !self.creative
                && r.cost
                    .iter()
                    .any(|&(id, c)| next.take(id as u16, c).is_err())
            {
                break;
            }
            if next.add(output).is_err() {
                break;
            }
            next.validate()?;
            bag = next;
            n += 1;
        }
        if n == 0 {
            return Err("INVENTORY FULL");
        }
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        Ok(n)
    }
    pub fn chest_tidy(&mut self, i: usize, deposit: bool) -> Result<u16, &'static str> {
        let keys = self.chest_keys(i);
        if !self.containers.enabled || !self.bag.enabled || keys.is_empty() || keys.len() > 2 {
            return Err("OPEN A CHEST");
        }
        let mut bag = self.bag.clone();
        bag.validate()?;
        let mut chests = Vec::new();
        let mut slots = vec![];
        for p in &keys {
            let Some(Contents::Chest(c)) = self.containers.entries.get(p) else {
                return Err("MISSING CHEST");
            };
            c.validate()?;
            chests.push(c.clone());
            slots.extend_from_slice(&c.slots);
        }
        let mut n = 0;
        if deposit {
            for st in &mut bag.slots[9..] {
                if st.count > 0 && slots.iter().any(|s| s.id == st.id && s.wear == st.wear) {
                    match crate::containers::move_stack(st, &mut slots, u16::MAX) {
                        Ok(k) => n += k,
                        Err("DESTINATION FULL") => {}
                        Err(e) => return Err(e),
                    }
                }
            }
            if n == 0 {
                return Err("NO MATCH OR CHEST FULL");
            }
        } else {
            let mut sorted = vec![Stack::default(); slots.len()];
            slots.sort_by_key(|s| (group(s.id), bag::name(s.id), s.id, s.wear));
            for st in slots.iter_mut().filter(|s| s.count > 0) {
                n += crate::containers::move_stack(st, &mut sorted, u16::MAX)?;
                if st.count != 0 {
                    return Err("NOT ENOUGH ROOM");
                }
            }
            slots = sorted;
        }
        for (j, c) in chests.iter_mut().enumerate() {
            c.slots.copy_from_slice(&slots[j * 27..j * 27 + 27]);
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
        Ok(n)
    }
}

impl World {
    pub fn duplicate_stack(&mut self, index: usize) -> Result<(), &'static str> {
        if !self.creative || !self.bag.enabled {
            return Err("CREATIVE ONLY");
        }
        self.bag.validate()?;
        let s = self
            .bag
            .slots
            .get(index)
            .copied()
            .ok_or("SELECT A BAG SLOT")?;
        if s.count == 0 {
            return Err("EMPTY SLOT");
        }
        if self.bag.cursor.count > 0 {
            return Err("EMPTY CURSOR FIRST");
        }
        self.bag.cursor = Stack {
            count: bag::limit(s.id),
            ..s
        };
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
}
fn stack(id: u16, count: u16) -> Stack {
    Stack {
        id,
        count,
        wear: crate::registry::initial_wear(id),
    }
}
pub fn setup(name: &str) -> World {
    let mut w = crate::v010::arena();
    w.player = [60.5, 10., 65.5, 0., 0.];
    w.creative = matches!(name, "keyboard" | "search" | "copy");
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = stack(5, 11);
    w.bag.slots[1] = stack(187, 6);
    w.bag.slots[2] = stack(66, 8);
    w.bag.slots[9] = stack(14, 22);
    w.bag.slots[11] = stack(14, 19);
    w.bag.slots[12] = stack(189, 3);
    w.sync_bag();
    if matches!(name, "deposit" | "sort" | "single") {
        w.place_object([60, 10, 60], 16).unwrap();
        if name != "single" {
            w.place_object([61, 10, 60], 16).unwrap();
        }
        w.enable_containers().unwrap();
        if let Some(Contents::Chest(c)) = w.containers.entries.get_mut(&[60, 10, 60]) {
            c.slots[2] = stack(14, 37);
            c.slots[7] = stack(5, 8);
            c.slots[15] = stack(14, 6);
            c.slots[17] = Stack {
                id: 241,
                count: 1,
                wear: 17,
            };
        }
    }
    w
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = setup("search");
    let mut b = Browser::default();
    let mut cursor = 0;
    let key = |n: usize| std::array::from_fn(|k| n == k);
    b.update(Menu::Catalog, &w, &mut cursor);
    assert_eq!(b.rows.len(), bag::CATALOG.len());
    b.input(&key(3), &mut cursor);
    b.navigate(-1, -1);
    assert_eq!(b.key, 35);
    for ch in b"MINT" {
        b.key = LETTERS.iter().position(|k| k == ch).unwrap();
        b.input(&key(0), &mut cursor);
    }
    b.input(&key(3), &mut cursor);
    b.update(Menu::Catalog, &w, &mut cursor);
    assert_eq!(b.rows.len(), 4);
    for &i in &b.rows {
        assert!(bag::name(bag::CATALOG[i]).contains("MINT"));
    }
    b.input(&key(3), &mut cursor);
    b.input(&key(6), &mut cursor);
    b.input(&key(2), &mut cursor);
    assert_eq!(b.query, "MINT");
    b.query.clear();
    let mut all: Vec<usize> = vec![];
    for category in 1..=5 {
        b.input(&key(1), &mut cursor);
        b.update(Menu::Catalog, &w, &mut cursor);
        assert_eq!(b.group, category);
        assert!(!b.rows.is_empty());
        if category < 5 {
            all.extend(&b.rows);
        } else {
            assert!(b.rows.iter().all(|&i| w.owned_count(bag::CATALOG[i]) > 0));
        }
    }
    all.sort();
    assert_eq!(all, (0..bag::CATALOG.len()).collect::<Vec<usize>>());
    b.query = "ZZZ".into();
    b.invalidate();
    b.update(Menu::Catalog, &w, &mut cursor);
    assert!(b.rows.is_empty() && cursor == 0);
    w.duplicate_stack(0).unwrap();
    assert_eq!(w.bag.cursor, stack(5, 64));
    assert!(w.duplicate_stack(1).is_err());
    assert_eq!(w.bag.slots[0], stack(5, 11));
    println!("V031_KEYS_CATALOG_198_DUPLICATE_PASS");
    let mut w = setup("batch");
    assert!(w.duplicate_stack(0).is_err());
    b.update(Menu::Craft, &w, &mut cursor);
    b.input(&key(6), &mut cursor);
    b.update(Menu::Craft, &w, &mut cursor);
    assert!(b.rows.contains(&0) && b.rows.iter().all(|&i| w.craft_ready(i).is_ok()));
    assert_eq!(w.craft_batch(0, 16).unwrap(), 11);
    assert_eq!(w.bag.total(8), 44);
    assert_eq!(w.craft_batch(1, 99).unwrap(), 16);
    assert_eq!(w.bag.total(15), 64);
    assert!(w.craft_batch(3, 1).is_err());
    w.set(60, 10, 63, 9);
    assert_eq!(w.craft_batch(3, 16).unwrap(), 4);
    assert_eq!(w.bag.total(240), 4);
    w.bag.validate().unwrap();
    w.bag.slots.fill(stack(4, 64));
    w.bag.slots[0] = stack(5, 4);
    w.bag.slots[1] = stack(8, 60);
    w.sync_bag();
    assert_eq!(w.craft_batch(0, 16).unwrap(), 1);
    assert_eq!(w.bag.total(5), 3);
    let save = w.bag.clone();
    assert!(w.craft_batch(0, 16).is_err());
    assert_eq!(w.bag, save);
    println!("V030_READY_BATCH16_CAPACITY_TOOL_PASS");
    for name in ["single", "deposit"] {
        let mut w = setup(name);
        let count = if name == "single" { 27 } else { 54 };
        let i = if count == 27 { 0 } else { 1 };
        let hot = w.bag.slots[..9].to_vec();
        w.bag.cursor = stack(14, 3);
        assert_eq!(w.chest_tidy(i, true).unwrap(), 41);
        assert_eq!(hot, w.bag.slots[..9]);
        assert_eq!(w.bag.slots[12], stack(189, 3));
        assert_eq!(w.bag.cursor, stack(14, 3));
        let stable = w.containers.clone();
        assert!(w.chest_tidy(0, true).is_err());
        assert_eq!(w.containers, stable);
        w.chest_tidy(i, false).unwrap();
        let slots = w.container_slots(0).unwrap();
        assert_eq!(slots.len(), count);
        assert_eq!(
            slots
                .iter()
                .filter(|s| s.id == 14)
                .map(|s| s.count)
                .sum::<u16>(),
            84
        );
        assert_eq!(slots.iter().find(|s| s.id == 241).unwrap().wear, 17);
        let path = dir.join(format!("{}-chest.bin", name));
        w.save(&path)?;
        let r = World::load(&path)?;
        assert_eq!(r.bag, w.bag);
        assert_eq!(r.container_slots(i).unwrap(), slots);
    }
    println!("V030_STORE_SORT_27_54_REOPEN_PASS");
    Ok(())
}
