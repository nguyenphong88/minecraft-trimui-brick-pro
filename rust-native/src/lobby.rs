//! Front page is independent of the simulation. No save is opened until Play.
use crate::{
    skin::Catalog,
    storage::{active, slot_path},
    world::{World, X, Z},
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Home,
    Library,
    Setup,
    Skins,
    Loading,
}
pub const STYLES: [&str; 7] = [
    "GENERATE",
    "FLAT GRASS",
    "VILLAGE",
    "MARKET",
    "RIVER WILDS",
    "SUNMEADOW",
    "GATE CAMP",
];
pub const INFO: [&str; 7] = [
    "RANDOM TERRAIN / EDIT SEED",
    "OPEN LAND FOR BUILDING",
    "ONE WORLD / VILLAGE START",
    "ONE WORLD / MARKET START",
    "ONE WORLD / BRIDGE START",
    "ONE WORLD / FARM START",
    "PORTAL TRIAL / KIT INCLUDED",
];
pub struct Lobby {
    pub page: Page,
    pub row: usize,
    pub free: [bool; 3],
    pub last: [Option<u8>; 3],
    pub current: Option<u8>,
    pub index: usize,
    pub style: usize,
    pub seed: u64,
    pub power: u32,
    pub creative: bool,
    pub skin: usize,
    pub error: &'static str,
    pending: Option<(u8, bool)>,
}
fn next_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        % 999999
        + 1
}
fn vacant(data: &Path, n: u8) -> bool {
    n < 3
        && (n..36).step_by(3).all(|k| {
            let p = slot_path(data, k);
            [
                p.clone(),
                p.with_extension("pages"),
                p.with_extension("tmp"),
                p.with_extension("pages.tmp"),
            ]
            .iter()
            .all(|p| matches!(p.try_exists(), Ok(false)))
        })
}
fn mark(data: &Path, slot: u8) -> io::Result<()> {
    let t = data.join("active-world.tmp");
    let mut file = fs::File::create(&t)?;
    writeln!(file, "{}", slot)?;
    file.sync_all()?;
    drop(file);
    fs::rename(t, data.join("active-world.txt"))?;
    #[cfg(unix)]
    fs::File::open(data)?.sync_all()?;
    remember(data, slot);
    Ok(())
}
pub fn remember(data: &Path, slot: u8) {
    let name = format!("last-region-{}", slot % 3 + 1);
    let tmp = data.join(format!("{}.tmp", name));
    if fs::write(&tmp, slot.to_string())
        .and_then(|_| fs::rename(tmp, data.join(format!("{}.txt", name))))
        .is_err()
    {
        println!("LAST_REGION_WRITE_WARNING {}", slot)
    }
}
pub(crate) fn ready(w: &mut World, fresh: bool) -> io::Result<()> {
    w.enable_slots();
    w.enable_containers().map_err(io::Error::other)?;
    w.enable_economy();
    let refresh = fresh || w.loaded_version < 16 || !w.life.enabled;
    w.enable_life();
    if refresh {
        w.prepare_hostile_spawns()
    }
    Ok(())
}
fn flat(seed: u64) -> World {
    let mut w = World::blank(seed);
    let area = (X * Z) as usize;
    w.blocks[..area * 11].fill(3);
    w.blocks[area * 11..area * 13].fill(2);
    w.blocks[area * 13..area * 14].fill(1);
    w.player = [256.5, 14., 256.5, 0., -0.16];
    w.spawn = [256.5, 14., 256.5];
    w
}
impl Lobby {
    pub fn new(data: &Path, skin: usize) -> Self {
        let current = active(data).ok().filter(|&k| slot_path(data, k).is_file());
        let free = std::array::from_fn(|n| vacant(data, n as u8));
        let last = std::array::from_fn(|i| {
            let n = i as u8;
            current
                .filter(|k| k % 3 == n)
                .or_else(|| {
                    fs::read_to_string(data.join(format!("last-region-{}.txt", i + 1)))
                        .ok()?
                        .trim()
                        .parse::<u8>()
                        .ok()
                        .filter(|&k| k < 36 && k % 3 == n && slot_path(data, k).is_file())
                })
                .or_else(|| (n..36).step_by(3).find(|&k| slot_path(data, k).is_file()))
        });
        Self {
            page: Page::Home,
            row: if current.is_some() { 0 } else { 1 },
            free,
            last,
            current,
            index: free.iter().position(|x| *x).unwrap_or(0),
            style: 2,
            creative: false,
            seed: next_seed(),
            power: 0,
            skin,
            error: "",
            pending: None,
        }
    }
    pub fn label(slot: u8) -> String {
        format!(
            "W{}  {}",
            slot % 3 + 1,
            crate::realms::NAMES[slot as usize / 3]
        )
    }
    pub fn move_by(&mut self, dy: i32, dx: i32) {
        self.error = "";
        let count = match self.page {
            Page::Home => 5,
            Page::Library => 3,
            Page::Setup => 5,
            _ => return,
        };
        self.row = (self.row as i32 + dy).rem_euclid(count) as usize;
        if self.page == Page::Setup && dx != 0 {
            match self.row {
                0 => {
                    for _ in 0..3 {
                        self.index = (self.index as i32 + dx).rem_euclid(3) as usize;
                        if self.free[self.index] {
                            break;
                        }
                    }
                }
                1 => self.creative = !self.creative,
                2 => self.style = (self.style as i32 + dx).rem_euclid(STYLES.len() as i32) as usize,
                3 if self.style == 0 => {
                    self.seed = (self.seed as i64 - 1 + dx as i64 * 10i64.pow(self.power))
                        .rem_euclid(999999) as u64
                        + 1
                }
                _ => {}
            }
        }
    }
    pub fn back(&mut self, selected: usize) {
        self.skin = selected;
        self.row = match self.page {
            Page::Setup => 1,
            Page::Library => 2,
            Page::Skins => 3,
            _ => return,
        };
        self.page = Page::Home;
        self.error = "";
    }
    fn schedule(&mut self, slot: u8, create: bool) {
        self.pending = Some((slot, create));
        self.page = Page::Loading;
        println!(
            "LOBBY_LOADING slot={} create={} style={} creative={}",
            slot, create, STYLES[self.style], self.creative
        );
    }
    pub fn confirm(&mut self, skins: &mut Catalog, data: &Path) -> bool {
        self.error = "";
        match self.page {
            Page::Home => match self.row {
                0 => {
                    if let Some(slot) = self.current {
                        self.schedule(slot, false)
                    } else {
                        self.error = "NO ACTIVE WORLD"
                    }
                }
                1 => {
                    if self.free.contains(&true) {
                        self.page = Page::Setup;
                        self.row = 0
                    } else {
                        self.error = "ALL 3 WORLDS IN USE"
                    }
                }
                2 => {
                    self.page = Page::Library;
                    self.row = 0
                }
                3 => {
                    self.page = Page::Skins;
                    self.skin = skins.selected
                }
                _ => return true,
            },
            Page::Library => {
                if let Some(slot) = self.last[self.row] {
                    self.schedule(slot, false)
                } else if self.free[self.row] {
                    self.index = self.row;
                    self.page = Page::Setup;
                    self.row = 1
                } else {
                    self.error = "SLOT RESERVED"
                }
            }
            Page::Skins => {
                if skins.entries[self.skin].0 == "No skin" {
                    self.error = "MISSING SKIN FILES";
                } else if skins.select(self.skin, data).is_ok() {
                    self.back(skins.selected);
                    println!("LOBBY_SKIN_APPLIED {}", self.skin)
                } else {
                    self.error = "SKIN SAVE FAILED"
                }
            }
            Page::Setup => {
                if self.row == 4 {
                    self.schedule(self.index as u8, true)
                } else if self.row == 3 {
                    if self.style == 0 {
                        self.seed = next_seed()
                    }
                } else {
                    self.move_by(0, 1)
                }
            }
            Page::Loading => {}
        }
        false
    }
    pub fn play(&mut self, data: &Path) -> io::Result<(u8, World)> {
        let (slot, create) = self
            .pending
            .take()
            .ok_or(io::Error::other("no selection"))?;
        crate::addons::select(slot);
        if !create {
            let mut w = World::load(&slot_path(data, slot))?;
            if slot >= 3 && w.seed != crate::realms::seed(slot) {
                return Err(io::Error::other("region mismatch"));
            }
            ready(&mut w, false)?;
            if self.current != Some(slot) {
                mark(data, slot)?
            }
            return Ok((slot, w));
        }
        if !vacant(data, slot) {
            return Err(io::Error::other("world already used"));
        }
        let shared = matches!(self.style, 2..=5);
        let target = slot + if shared { 24 } else { 0 };
        let mut surface = match self.style {
            0 => World::generate(self.seed),
            1 | 6 => flat(self.seed),
            _ => crate::realms::generate(target),
        };
        surface.creative = self.creative;
        if matches!(self.style, 0 | 6) {
            crate::gates::ruin(&mut surface);
        }
        ready(&mut surface, true)?;
        if self.style == 6 {
            crate::gates::camp(&mut surface);
        }
        if shared {
            crate::greenway::start(&mut surface, self.style);
        }
        if !vacant(data, slot) {
            return Err(io::Error::other("world occupied"));
        }
        surface.save(&slot_path(data, target))?;
        mark(data, target)?;
        Ok((target, surface))
    }
}

pub fn events(name: &str) -> &'static [usize] {
    match name {
        "skins" => &[11, 15, 11, 15, 0, 15, 11],
        "setup" | "start" => &[0, 15, 11, 15, 13, 15, 11, 15, 11, 15, 11, 15, 0, 15],
        "continue" => &[0, 15],
        "library" => &[11, 15, 11, 15, 0],
        _ => &[],
    }
}

pub fn test(data: &Path) -> io::Result<()> {
    fs::create_dir_all(data)?;
    let mut skins = Catalog::load(data);
    assert_eq!(skins.entries.len(), 2);
    assert!(skins.entries[0].1.slim && !skins.entries[1].1.slim);
    let mut a = Lobby::new(data, skins.selected);
    assert!(a.free.iter().all(|x| *x));
    a.row = 3;
    a.confirm(&mut skins, data);
    a.skin = 1;
    a.confirm(&mut skins, data);
    assert_eq!(Catalog::load(data).selected, 1);
    assert!(vacant(data, 0));
    assert!(vacant(data, 1));
    assert!(vacant(data, 2));
    for style in 0..7 {
        let d = data.join(format!("suite{}", style / 3));
        fs::create_dir_all(&d)?;
        let mut page = Lobby::new(&d, 1);
        page.row = 1;
        page.confirm(&mut skins, &d);
        assert_eq!(page.page, Page::Setup);
        assert_eq!(page.index, style % 3);
        page.style = style;
        page.seed = 342978;
        page.creative = style % 2 == 1;
        page.row = 4;
        page.confirm(&mut skins, &d);
        let (slot, world) = page.play(&d)?;
        assert_eq!(slot, [0, 1, 26, 24, 25, 26, 0][style]);
        assert_eq!(world.creative, style % 2 == 1);
        if style == 0 {
            assert_eq!(world.seed, 342978)
        }
        if style == 1 {
            assert_eq!(world.top(500, 501), 13)
        }
        let seed = world.seed;
        let pos = world.player;
        let fingerprint = crate::world::checksum(&world.blocks);
        drop(world);
        let mut page = Lobby::new(&d, 1);
        assert_eq!(page.current, Some(slot));
        assert!(!page.free[style % 3]);
        let before = fs::read(slot_path(&d, slot))?;
        page.schedule((style % 3) as u8, true);
        assert!(page.play(&d).is_err());
        assert_eq!(fs::read(slot_path(&d, slot))?, before);
        page.schedule(slot, false);
        let (_, open) = page.play(&d)?;
        assert_eq!(open.seed, seed);
        assert_eq!(open.player, pos);
        assert_eq!(open.creative, style % 2 == 1);
        assert_eq!(crate::world::checksum(&open.blocks), fingerprint);
        println!(
            "LOBBY_TEMPLATE_OK style={} slot={} seed={} creative={}",
            style, slot, seed, open.creative
        );
    }
    println!("V037_LOBBY_SEVEN_SAVE_REOPEN_SKIN_AND_OVERWRITE_GUARD_PASS");
    Ok(())
}
