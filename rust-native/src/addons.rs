//! BRMOD1 is a bounded data format, never a script or dynamic library.
use crate::content::{Output, Recipe};
use std::{
    io::Read,
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        OnceLock,
    },
};
const DEFAULT: &str = include_str!("../package-v037/Apps/BrickRust/mods/Trail.brmod");
pub struct Entry {
    pub label: String,
    color: [u8; 3],
    pattern: String,
    pub food: u8,
    out: u16,
    cost: Vec<(u16, u16)>,
    grid: Vec<u16>,
}
pub struct Herd {
    pub name: String,
    pub tint: [f32; 3],
    pub lure: u16,
    pub gift: u16,
    pub delay: u8,
    pub speed: f32,
}
pub struct Pack {
    items: Vec<Entry>,
    pub herd: Herd,
}
static INDEX: AtomicUsize = AtomicUsize::new(0);
static WORLDS: [OnceLock<Pack>; 3] = [const { OnceLock::new() }; 3];
pub fn select(slot: u8) {
    let i = slot as usize % 3;
    INDEX.store(i, Ordering::Relaxed);
    println!(
        "BRMOD1 world={} source={} herd={}",
        i + 1,
        if WORLDS[i].get().is_some() {
            "world"
        } else {
            "shared"
        },
        active().herd.name
    );
}
static PACK: OnceLock<Pack> = OnceLock::new();
pub fn active() -> &'static Pack {
    if let Some(p) = WORLDS[INDEX.load(Ordering::Relaxed)].get() {
        return p;
    }
    PACK.get_or_init(|| parse(DEFAULT).expect("bundled pack"))
}
pub fn item(id: u16) -> Option<&'static Entry> {
    if !(214..=221).contains(&id) {
        return None;
    }
    active().items.get((id - 214) as usize)
}
pub fn grid(ids: &[u16]) -> Option<usize> {
    active()
        .items
        .iter()
        .position(|i| i.grid == ids)
        .map(|i| i + 140)
}
pub struct RecipeBook;
pub static BOOK: RecipeBook = RecipeBook;
static BOOKS: [OnceLock<Vec<Recipe>>; 3] = [const { OnceLock::new() }; 3];
impl std::ops::Deref for RecipeBook {
    type Target = [Recipe];
    fn deref(&self) -> &Self::Target {
        let index = INDEX.load(Ordering::Relaxed);
        BOOKS[index].get_or_init(|| {
            let mut v = Vec::from(crate::content::BASE);
            for (i, e) in active().items.iter().enumerate() {
                v.push(Recipe {
                    name: &e.label,
                    cost: &e.cost,
                    output: Output::Item(214 + i as u16, e.out),
                    bench: false,
                });
            }
            v.extend(crate::gates::recipes());
            v.extend(crate::forge::recipes());
            v.extend(crate::enchant::recipes());
            v.extend(crate::redstone::recipes());
            v.extend(crate::alchemy::recipes());
            v.extend(crate::automation::recipes());
            v.extend(crate::transport_env::recipes());
            v.extend(crate::nether_combat::recipes());
            v
        })
    }
}
fn color(s: &str) -> Option<[u8; 3]> {
    if s.len() != 6 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
fn name(s: &str) -> Option<String> {
    (!s.is_empty()
        && s.len() <= 14
        && s.bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b' '))
    .then(|| s.to_string())
}
fn parse(text: &str) -> Option<Pack> {
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next()? != "BRMOD1" {
        return None;
    }
    let mut items: Vec<Entry> = Vec::new();
    for id in 214u16..=221 {
        let v: Vec<_> = lines.next()?.split('|').map(str::trim).collect();
        if v.len() != 7 || v[0].parse::<u16>().ok()? != id {
            return None;
        }
        let label = name(v[1])?;
        let color = color(v[2])?;
        let pattern = v[3].to_string();
        let food = v[4].parse::<u8>().ok()?;
        let out = v[5].parse::<u16>().ok()?;
        if food > 10
            || !(1..=16).contains(&out)
            || if id <= 217 {
                food != 0 || !matches!(v[3], "tile" | "band" | "star" | "brick")
            } else {
                !matches!(v[3], "gem" | "nut" | "loaf" | "bowl")
            }
        {
            return None;
        }
        let mut grid = Vec::new();
        let mut cost: Vec<(u16, u16)> = Vec::new();
        for token in v[6].split(',') {
            let k = token.parse::<u16>().ok()?;
            let def = crate::registry::item(k)?;
            if k > 221 || def.max_wear > 0 || grid.len() >= 4 || k == id {
                return None;
            }
            if let Some(e) = cost.iter_mut().find(|e| e.0 == k) {
                e.1 += 1
            } else {
                cost.push((k, 1))
            }
            grid.push(k);
        }
        grid.sort_unstable();
        if (id == 218 && grid != [5, 15, 29, 66])
            || (id != 218 && !grid.iter().any(|k| *k >= 214))
            || items.iter().any(|e| e.label == label || e.grid == grid)
        {
            return None;
        }
        items.push(Entry {
            label,
            color,
            pattern,
            food,
            out,
            cost,
            grid,
        });
    }
    // Reject circular recipes with no path from ordinary ingredients.
    let mut known = [false; 8];
    for _ in 0..8 {
        for (i, e) in items.iter().enumerate() {
            if e.grid.iter().all(|&k| k < 214 || known[(k - 214) as usize]) {
                known[i] = true;
            }
        }
    }
    if known.contains(&false) {
        return None;
    }
    let t: Vec<_> = lines.next()?.split('|').map(str::trim).collect();
    if lines.next().is_some() || t.len() != 7 || t[0] != "herd" {
        return None;
    }
    let lure = t[3].parse::<u16>().ok()?;
    let gift = t[4].parse::<u16>().ok()?;
    let delay = t[5].parse::<u8>().ok()?;
    let speed = t[6].parse::<u16>().ok()?;
    if !(218..=221).contains(&lure)
        || !(218..=221).contains(&gift)
        || !(10..=90).contains(&delay)
        || !(50..=150).contains(&speed)
    {
        return None;
    }
    Some(Pack {
        items,
        herd: Herd {
            name: name(t[1])?,
            tint: color(t[2])?.map(|c| c as f32 / 255.),
            lure,
            gift,
            delay,
            speed: speed as f32 / 100.,
        },
    })
}
fn load(p: &Path) -> Option<Pack> {
    let f = std::fs::File::open(p).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut s = String::new();
    f.take(4097).read_to_string(&mut s).ok()?;
    if s.len() > 4096 {
        return None;
    }
    parse(&s)
}
pub fn init(data: &Path) {
    for (i, world) in WORLDS.iter().enumerate() {
        let p = data.join(format!("mods/world-{}.brmod", i + 1));
        if let Some(pack) = load(&p) {
            let _ = world.set(pack);
        } else if p.exists() {
            println!("BRMOD1 rejected=world-{} fallback", i + 1)
        }
    }
    let custom = data.join("mods/active.brmod");
    let app = data.parent().unwrap_or(data).join("mods/Trail.brmod");
    for (key, p) in [("override", custom), ("app", app)] {
        if p.exists() {
            if let Some(pack) = load(&p) {
                let _ = PACK.set(pack);
                println!(
                    "BRMOD1 loaded={} slots=8 herd={}",
                    key,
                    PACK.get().unwrap().herd.name
                );
                return;
            }
            println!("BRMOD1 rejected={} fallback", key);
        }
    }
    println!(
        "BRMOD1 loaded=builtin slots=8 herd={}",
        PACK.get_or_init(|| parse(DEFAULT).unwrap()).herd.name
    );
}
pub fn paint(p: &mut [u8]) {
    for (i, e) in active().items.iter().enumerate() {
        for y in 0..16i32 {
            for x in 0..16i32 {
                let (dx, dy) = ((x - 8).abs(), (y - 8).abs());
                let d = dx * dx + dy * dy;
                let (show, edge, shine) = match e.pattern.as_str() {
                    "tile" => (true, x % 8 == 0 || y % 8 == 0, (dx + dy) % 8 == 4),
                    "brick" => (true, y % 4 == 0 || (x + y / 4 * 4) % 8 == 0, y % 4 == 1),
                    "band" => (
                        true,
                        x == 0 || y % 8 == 0,
                        y % 8 == 2 || x == 2 && y % 4 == 1,
                    ),
                    "star" => (true, x == 0 || y == 0, dx + dy == 5 || dx == 0 || dy == 0),
                    "gem" => (dx + dy < 7, dx + dy == 6, dx + dy == 3 || x == 6 && y < 9),
                    "nut" => (dx * dx * 2 + dy * dy < 36, y < 6, x == 6),
                    "loaf" => (d + dy * dy < 43, y > 10, (x + y) % 4 == 0 && y < 8),
                    _ => (
                        dy < 5 && dx < 7 - (y - 4) / 3,
                        y > 8,
                        y == 8 || (x + y) % 3 == 0 && y < 8,
                    ),
                };
                let pos = ((368 + y as usize) * 256 + i * 16 + x as usize) * 4;
                let light = if edge {
                    0.58
                } else if shine {
                    1.44
                } else {
                    1.12 - (x + y) as f32 * 0.009
                };
                for k in 0..3 {
                    p[pos + k] = (e.color[k] as f32 * light) as u8;
                }
                p[pos + 3] = if show { 255 } else { 0 };
            }
        }
    }
}
pub fn test(dir: &Path) {
    assert!(parse(DEFAULT).is_some());
    for s in [
        DEFAULT.replace("219,66,66", "218,8"),
        DEFAULT
            .replace("218,6\n", "220,6\n")
            .replace("219,66,66", "219,66"),
        DEFAULT.replace("218,8", "0,218"),
        DEFAULT.replace("214|", "999|"),
        DEFAULT.replace("|115", "|400"),
        DEFAULT.replace("214|MOSS", "214|<bad>"),
        DEFAULT.replace("|4|218,8", "|0|218,8"),
        format!("{}\nscript|bad", DEFAULT),
    ] {
        assert!(parse(&s).is_none(), "bad pack accepted");
    }
    let path = dir.join("test.brmod");
    std::fs::write(&path, DEFAULT.replace("MOSS INLAY", "FERN TILE")).unwrap();
    assert_eq!(load(&path).unwrap().items[0].label, "FERN TILE");
    std::fs::write(&path, vec![b' '; 4097]).unwrap();
    assert!(load(&path).is_none());
    let mut w = crate::v010::arena();
    w.creative = false;
    for i in 140..148 {
        w.bag.slots.fill(Default::default());
        w.grid.cells.fill(Default::default());
        let r = &BOOK[i];
        let mut j = 0;
        for &(k, n) in r.cost {
            for _ in 0..n {
                w.grid.cells[[0, 1, 3, 4][j]] = crate::gear::full(k as u16);
                j += 1;
            }
        }
        assert_eq!(w.grid.recipe(2), Some(i));
        w.grid_craft(true).unwrap();
        if let Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n)
        }
        w.bag.slots.fill(Default::default());
        for &(k, n) in r.cost {
            w.bag
                .add(crate::bag::Stack {
                    count: n,
                    ..crate::gear::full(k as u16)
                })
                .unwrap()
        }
        w.sync_bag();
        w.craft(i).unwrap();
    }
    for id in 214..218 {
        w.bag.hotbar = 0;
        w.bag.slots[0] = crate::gear::full(id);
        w.sync_bag();
        w.place([60, 10, 57]).unwrap();
        assert_eq!(w.get(60, 10, 57) as u16, id - 103);
        assert_eq!(w.mine([60, 10, 57]).unwrap() as u16, id);
    }
    println!("V032_MOD8_GRID_BOOK_BLOCKS_REJECT_PASS");
}
