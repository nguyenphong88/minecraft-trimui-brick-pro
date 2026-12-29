//! Two companions for each surface world. Slot IDs are stable across launches.
use crate::{
    bag::Stack,
    world::{World, X, Z},
};
pub const NAMES: [&str; 12] = [
    "OVERWORLD",
    "EMBER",
    "FROST",
    "WILLOW VALE",
    "RED MESA",
    "PINE COAST",
    "RIVER WILDS",
    "SUNMEADOW",
    "CROSSROADS",
    "NETHER",
    "THE END",
    "THE SIFT",
];
pub fn seed(slot: u8) -> u64 {
    4040 + 7919 * (slot % 3) as u64 + 1_000_000 * (slot / 3) as u64
}
pub fn realm(w: &World) -> u8 {
    match w.seed {
        1004040 | 1011959 | 1019878 => 1,
        2004040 | 2011959 | 2019878 => 2,
        _ => 0,
    }
}
pub fn target(slot: u8, row: usize) -> Option<u8> {
    if slot >= 27 {
        return None;
    }
    match row {
        0..=2 if slot < 3 || slot % 3 == row as u8 => Some(row as u8),
        3..=10 => Some(slot % 3 + 3 * (row as u8 - 2)),
        _ => None,
    }
}
pub fn cursor(slot: u8) -> usize {
    if slot >= 27 {
        return 0;
    }
    if slot < 3 {
        slot as usize
    } else {
        2 + (slot / 3) as usize
    }
}
fn noise(x: i32, z: i32, seed: u64) -> u32 {
    let mut h = seed ^ (x as u64).wrapping_mul(0x9e3779b9) ^ (z as u64).wrapping_mul(0x862f7b2d);
    h = (h ^ (h >> 16)).wrapping_mul(0x4de21905);
    (h ^ (h >> 27)) as u32
}
pub fn generate(slot: u8) -> World {
    let mut w = if (3..9).contains(&slot) || (18..21).contains(&slot) || slot >= 24 {
        World::blank(seed(slot))
    } else {
        World::generate(seed(slot))
    };
    if slot < 3 {
        return w;
    }
    if slot >= 27 {
        crate::gates::generate(&mut w);
        return w;
    }
    if slot >= 24 {
        crate::crossroads::generate(&mut w);
        return w;
    }
    if slot >= 21 {
        crate::homestead::generate(&mut w);
        return w;
    }
    if slot >= 18 {
        crate::wilds::generate(&mut w);
        return w;
    }
    if slot >= 9 {
        crate::village::generate(&mut w, slot / 3);
        return w;
    }
    let ember = slot < 6;
    let (rock, soil, ore, brick, lamp) = if ember {
        (67, 68, 69, 73, 75)
    } else {
        (70, 71, 72, 74, 76)
    };
    w.blocks.fill(0);
    w.objects.clear();
    w.job_sites.clear();
    for z in 0..Z {
        for x in 0..X {
            let step = if ember { 11 } else { 17 };
            let (a, b, u, v) = (x / step, z / step, x % step, z % step);
            let h = |i, j| (noise(a + i, b + j, w.seed) % 16) as i32;
            let n = ((h(0, 0) * (step - u) + h(1, 0) * u) * (step - v)
                + (h(0, 1) * (step - u) + h(1, 1) * u) * v)
                / (step * step);
            let flat = (x - 48).abs().max((z - 60).abs());
            let raw = if ember { 7 + (n / 3) * 3 } else { 6 + n };
            let height = 13 + (raw - 13) * (flat - 8).clamp(0, 7) / 7;
            let hash = noise(x, z, w.seed);
            for y in 0..=height {
                let id = if y == 0 {
                    3
                } else if y == height {
                    if ember && n >= 9 {
                        rock
                    } else {
                        soil
                    }
                } else if y < height - 1
                    && (hash % 43 == 1 && y == height - 3
                        || (hash >> 9) % 239 == 2 && (2..=4).contains(&y))
                {
                    ore
                } else if y < height - 2
                    && (3..=5).contains(&y)
                    && noise(x / 5, z / 5, w.seed) % 5 == 0
                {
                    0
                } else if y < 7 && hash % 29 == 0 && y == 4 {
                    44
                } else if y < 10 && hash % 19 == 1 && y == 6 {
                    13
                } else {
                    rock
                };
                w.blocks[World::index(x, y, z)] = id;
            }
            if flat > 10 && hash % 103 == 0 {
                let size = 2 + ((hash >> 10) % 6) as i32;
                for i in 1..=size {
                    w.blocks[World::index(x, height + i, z)] = if i == size { ore } else { rock };
                }
            }
        }
    }
    // Marked arrival court, two harvestable pillars, and a route into the wild.
    for z in 54..=62 {
        for x in 46..=50 {
            w.blocks[World::index(x, 13, z)] = if (x + z) % 3 == 0 { 78 } else { brick };
        }
    }
    for x in [45, 51] {
        for y in 14..=18 {
            w.blocks[World::index(x, y, 54)] = if y == 18 {
                lamp
            } else if y == 15 {
                ore
            } else {
                77
            };
        }
    }
    for x in 46..51 {
        w.blocks[World::index(x, 18, 54)] = brick;
    }
    for x in [43, 53] {
        for y in 14..17 {
            w.blocks[World::index(x, y, 57)] = rock;
        }
        w.blocks[World::index(x, 17, 57)] = ore;
    }
    for z in (28..360).step_by(43) {
        for x in (24..360).step_by(53) {
            let y = w.top(x, z);
            let r = if ember { 2 } else { 3 };
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dz * dz <= r * r + 1 {
                        w.blocks[World::index(x + dx, y + 7, z + dz)] =
                            if dx == 0 && dz == 0 { lamp } else { brick };
                    }
                }
            }
            for dx in [-1, 1] {
                for yy in y + 1..y + 7 {
                    w.blocks[World::index(x + dx, yy, z)] = 77;
                }
            }
        }
    }
    w.game_time = if ember { 372. } else { 103. };
    w.spawn = [48.5, 14., 60.5];
    w.player = [48.5, 14., 60.5, 0., 0.02];
    w.actors = crate::actors::initial(&w);
    w.seed_fluids();
    w
}
pub fn carry(source: &World, target: &mut World) {
    target.gear = source.gear.travel();
    target.enchants = source.enchants.clone();
    target.effects = source.effects.clone();
    target.bag = source.bag.clone();
    target.grid = source.grid.clone();
    target.inventory = source.inventory;
    target.tools = source.tools;
    target.selected = source.selected;
    target.creative = source.creative;
    target.health = source.health;
    target.hunger = source.hunger.clone();
    target.food_state = source.food_state.clone();
    target.sync_bag();
    target.dirty = true;
}
pub fn place(w: &mut World, p: [i32; 3]) -> Result<(), &'static str> {
    let [x, y, z] = p;
    let active = w.bag.active();
    if !matches!(active.id,126..=137|155..=170|177..=186|201..=206|214..=217|224|231..=239|247..=256|262|263|269|270)
        || active.count == 0
        || !World::inside(x, y, z)
        || y < 1
    {
        return Err("CANNOT PLACE HERE");
    }
    let old = w.get(x, y, z);
    if old != 0 && !crate::water::is(old) {
        return Err("SPACE OCCUPIED");
    }
    if w.actors
        .iter()
        .any(|a| crate::actors::overlaps(a, p.map(|v| v as f32), p.map(|v| v as f32 + 1.)))
    {
        return Err("CREATURE IN WAY");
    }
    let id = match active.id {
        233 => crate::redstone::DUST_OFF,
        234 => crate::redstone::TORCH,
        235 => crate::redstone::LEVER_OFF,
        236 => crate::redstone::PLATE,
        237 => crate::redstone::LAMP_OFF,
        238 => crate::redstone::TNT,
        239 => crate::alchemy::BREW_BLOCK,
        247 => crate::art_pack::RAINBOW_WOOL_BLOCK,
        248 => crate::automation::REPEATER_OFF,
        249 => crate::automation::BUTTON_OFF,
        250 => crate::automation::PISTON,
        251 => crate::automation::STICKY_PISTON,
        252 => crate::automation::HOPPER,
        253 => crate::automation::DAYLIGHT_SENSOR,
        254 => crate::transport_env::RAIL,
        255 => crate::transport_env::POWERED_RAIL_OFF,
        256 => crate::transport_env::DETECTOR_RAIL,
        262 => crate::transport_env::GRAVEL,
        263 => crate::nether_combat::ANCIENT_DEBRIS,
        269 => crate::nether_combat::RESPAWN_ANCHOR,
        270 => crate::nether_combat::CAMPFIRE,
        232 | 231 => (active.id - 109) as u8,
        224 => (active.id - 105) as u8,
        214..=217 => (active.id - 103) as u8,
        201..=206 => (active.id - 96) as u8,
        177..=186 => (active.id - 82) as u8,
        155..=170 => (active.id - 76) as u8,
        _ => (active.id - 59) as u8,
    };
    if !w.set(x, y, z, id) {
        return Err("CANNOT PLACE HERE");
    }
    if w.blocked([w.player[0], w.player[1], w.player[2]]) {
        w.set(x, y, z, old);
        return Err("PLAYER IN WAY");
    }
    if crate::automation::is_automation_block(id) {
        crate::automation::on_place(w, p, id);
    }
    if crate::redstone::is_component(id) {
        let _ = crate::redstone::update_near(w, p);
    }
    if !w.creative {
        let s = &mut w.bag.slots[w.bag.hotbar as usize];
        s.count -= 1;
        if s.count == 0 {
            *s = Stack::default();
        }
        w.sync_bag();
    }
    Ok(())
}
pub fn find(w: &World) -> String {
    let (x, y, z) = (w.player[0] as i32, w.player[1] as i32, w.player[2] as i32);
    let mut best = None;
    for j in (y - 14).max(1)..=(y + 14).min(47) {
        for k in z - 14..=z + 14 {
            for i in x - 14..=x + 14 {
                let d = (x - i).pow(2) + (y - j).pow(2) + (z - k).pow(2);
                if d > 196 {
                    continue;
                }
                let id = w.get(i, j, k);
                if matches!(id, 63 | 64 | 69 | 72) && best.map_or(true, |(v, _, _, _, _)| d < v) {
                    best = Some((d, id, i, j, k))
                }
            }
        }
    }
    match best {
        Some((_, id, a, b, c)) => format!(
            "{}  XYZ {} {} {}",
            crate::content::NAMES[id as usize],
            a,
            b,
            c
        ),
        None => "NO RARE ORE WITHIN 14".into(),
    }
}
pub fn paint(p: &mut Vec<u8>) {
    p.resize(256 * 512 * 4, 0);
    for t in 0..15usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let i = ((256 + y) * 256 + t * 16 + x) * 4;
                let n = noise(x as i32, y as i32, t as u64) % 23;
                let (u, v) = ((x as i32 - 7).abs(), (y as i32 - 7).abs());
                let mut c = if t < 12 {
                    crate::content::COLORS[t + 67]
                } else {
                    [[1., 0.55, 0.16], [0.26, 0.95, 1.], [0.87, 0.72, 0.4]][t - 12]
                };
                let shade = match t {
                    0 | 3 => {
                        if (x + y * 2 + y / 3) % 11 < 2 {
                            0.65
                        } else {
                            0.9
                        }
                    }
                    1 | 4 => {
                        if (y + x / 6) % 6 == 0 {
                            0.82
                        } else {
                            0.97
                        }
                    }
                    2 | 5 => {
                        if [(4, 4), (11, 6), (6, 12)]
                            .iter()
                            .any(|&(a, b)| (x as i32 - a).abs() + (y as i32 - b).abs() < 3)
                        {
                            1.3
                        } else {
                            c = crate::content::COLORS[t + 65];
                            0.76
                        }
                    }
                    6 | 7 => {
                        if y % 8 == 0 || (x + 4 * (y / 8)) % 8 == 0 {
                            0.42
                        } else if y % 8 == 1 {
                            1.1
                        } else {
                            0.85
                        }
                    }
                    8 | 9 => {
                        if u >= 6 || v >= 6 || u + v > 8 {
                            0.32
                        } else if u + v < 4 {
                            c = [1., 1., 0.94];
                            1.
                        } else {
                            1.1
                        }
                    }
                    10 => {
                        if u == 5 || v == 6 {
                            0.48
                        } else if u + v == 4 || u + v == 3 {
                            c = [1., 0.78, 0.42];
                            1.
                        } else {
                            0.92
                        }
                    }
                    11 => {
                        if u + v == 6 || u + v == 7 {
                            c = [0.98, 0.7, 0.44];
                            1.
                        } else if u + v < 6 {
                            c = [0.3, 0.8, 0.85];
                            0.91
                        } else {
                            0.6
                        }
                    }
                    12 | 13 => {
                        if 2 * u + v > 7 {
                            continue;
                        } else if x < 8 {
                            1.25
                        } else {
                            0.81
                        }
                    }
                    _ => {
                        if u * u + v * v > 50 {
                            continue;
                        } else if u * u + v * v >= 33 {
                            1.
                        } else if u == 0 || v == 0 {
                            c = [0.4, 1., 1.];
                            1.
                        } else {
                            0.28
                        }
                    }
                };
                for j in 0..3 {
                    p[i + j] = (c[j] * shade * 239. + n as f32).min(255.) as u8;
                }
                p[i + 3] = 255;
            }
        }
    }
}

pub fn weather(w: &World, s: &crate::settings::Settings) -> u8 {
    if crate::gates::kind(w.seed) > 0 {
        return 0;
    }
    if s.rain {
        return 1;
    }
    match s.weather_mode {
        1 => 0,
        2 => 2,
        _ => {
            let cycle = (w.game_time as u32 + (w.seed % 37) as u32) % 200;
            match cycle {
                135..=154 => 2,
                108..=134 | 155..=179 => 1,
                _ => 0,
            }
        }
    }
}
pub fn conditions(w: &World, m: u8) -> &'static str {
    match crate::gates::kind(w.seed) {
        1 => return "CINDERS",
        2 => return "VOID",
        3 => return "ECHO",
        _ => {}
    }
    match (realm(w), m) {
        (_, 0) => "CLEAR",
        (1, 1) => "ASH",
        (1, _) => "CINDERS",
        (2, 1) => "SNOW",
        (2, _) => "BLIZZARD",
        (_, 1) => "RAIN",
        _ => "STORM",
    }
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::storage::{active, slot_path, switch};
    let data = dir.join("realm-test");
    std::fs::create_dir_all(&data)?;
    for i in 0..9u8 {
        assert_eq!(target(i, cursor(i)), Some(i));
    }
    let orig = std::fs::read("/seed/actual-v20.bin")?;
    let path = slot_path(&data, 0);
    std::fs::write(&path, &orig)?;
    let mut w = World::load(&path)?;
    assert_eq!(w.loaded_version, 20);
    w.enable_slots();
    let terrain = crate::world::checksum(&w.blocks);
    w.bag.slots[0] = Stack {
        id: 110,
        count: 1,
        wear: 82,
    };
    w.health = 17;
    w.sync_bag();
    let mut e = switch(&data, 0, &mut w, 3)?;
    assert_eq!(std::fs::read(path.with_extension("v20-backup.bin"))?, orig);
    assert_eq!(active(&data)?, 3);
    assert_eq!(e.health, 17);
    assert_eq!(e.bag, w.bag);
    assert_eq!(realm(&e), 1);
    assert_eq!(e.get(45, 15, 54), 69);
    assert!(!e.blocked(e.spawn));
    assert!(switch(&data, 3, &mut e, 1).is_err());
    assert!(switch(&data, 3, &mut e, 6).is_ok());
    let mut f = World::load(&slot_path(&data, 6))?;
    assert_eq!(realm(&f), 2);
    assert_eq!(f.get(51, 15, 54), 72);
    assert!(find(&f).contains("SKY CRYSTAL"));
    assert!(!f.blocked(f.spawn));
    assert_eq!(f.mine([51, 15, 54]), Ok(139));
    assert_eq!(f.bag.total(139), 1);
    let wear = f.bag.active().wear;
    assert_ne!(f.bag.slots[8].id, 139);
    f.bag.slots[8] = Stack {
        id: 135,
        count: 2,
        wear: 0,
    };
    f.bag.hotbar = 8;
    f.sync_bag();
    assert!(f.place([48, 14, 60]).is_err());
    assert_eq!(f.bag.total(135), 2);
    assert!(f.place([48, 14, 57]).is_ok());
    assert_eq!(f.bag.total(135), 1);
    assert!(f.lights.contains(&[48, 14, 57]));
    let mut e = switch(&data, 6, &mut f, 3)?;
    assert_eq!(e.bag.total(139), 1);
    assert_eq!(e.bag.slots[0].wear, wear);
    assert_eq!(e.get(48, 14, 57), 0);
    e.bag.hotbar = 0;
    e.sync_bag();
    assert_eq!(e.mine([45, 15, 54]), Ok(138));
    let mut home = switch(&data, 3, &mut e, 0)?;
    assert_eq!(active(&data)?, 0);
    assert_eq!(crate::world::checksum(&home.blocks), terrain);
    assert_eq!(home.bag.total(138), 1);
    assert_eq!(home.bag.total(139), 1);
    assert_eq!(home.bag, e.bag);
    let f = World::load(&slot_path(&data, 6))?;
    assert!(f.lights.contains(&[48, 14, 57]));
    assert_eq!(f.get(51, 15, 54), 0);
    std::fs::write(slot_path(&data, 6), b"broken")?;
    assert!(switch(&data, 0, &mut home, 6).is_err());
    assert_eq!(active(&data)?, 0);
    assert_eq!(World::load(&path)?.bag, home.bag);
    assert_eq!(std::fs::read(slot_path(&data, 6))?, b"broken");
    println!("V026_TRAVEL_V20_BACKUP_SHARED_GEAR_SEPARATE_TERRAIN_FAIL_CLOSED_PASS");
    let mut a = crate::v010::arena();
    a.actors.clear();
    a.player = [60.5, 10., 60.5, 0., 0.];
    a.enable_slots();
    a.set(62, 10, 60, 9);
    a.creative = false;
    for i in 67..=73 {
        a.bag.slots.fill(Stack::default());
        a.grid.cells.fill(Stack::default());
        let r = &crate::content::RECIPES[i];
        let mut k = 0;
        for &(id, n) in r.cost {
            for _ in 0..n {
                a.grid.cells[k] = Stack {
                    id: id as u16,
                    count: 1,
                    wear: 0,
                };
                k += 1;
            }
        }
        assert_eq!(a.grid.recipe(3), Some(i));
        assert!(a.grid_craft(true).is_ok());
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(a.bag.total(id as u16), n);
        }
    }
    for id in 126..=137 {
        a.bag.slots[0] = Stack {
            id,
            count: 1,
            wear: 0,
        };
        a.bag.hotbar = 0;
        a.sync_bag();
        a.set(60, 10, 58, 0);
        assert!(a.place([60, 10, 58]).is_ok());
        assert_eq!(a.get(60, 10, 58), id as u8 - 59);
        assert_eq!(a.bag.active().count, 0);
    }
    let cfg = crate::settings::Settings::default();
    for (t, expected) in [(30., 0), (120., 1), (145., 2)] {
        a.game_time = t - ((a.seed % 37) as f32);
        assert_eq!(weather(&a, &cfg), expected);
    }
    println!("V026_GRID_7_PLACEMENT_12_WEATHER_PASS");
    let mut a = crate::v010::arena();
    a.enable_slots();
    a.enable_economy();
    a.enable_life();
    a.creative = true;
    a.game_time = 100.;
    a.player = [60.5, 10., 60.5, 0., 0.];
    a.actors = crate::actors::initial(&a);
    a.actors.truncate(1);
    for (kind, bait) in [(4, 66), (5, 75), (6, 88)] {
        let animal = &mut a.actors[0];
        animal.kind = kind;
        animal.pos = [60.5, 10., 55.5];
        animal.health = 4;
        animal.cooldown = 0.;
        animal.yaw = 3.14;
        a.bag.hotbar = 0;
        a.bag.slots[0] = Stack {
            id: bait,
            count: 1,
            wear: 0,
        };
        a.sync_bag();
        for _ in 0..24 {
            a.tick_actors(0.05);
        }
        println!("BAIT {} {:?}", kind, a.actors[0].pos);
        assert!(a.actors[0].pos[2] > 56.25 && a.actors[0].pos[2] < 59.5);
    }
    println!("V026_ANIMAL_LURES_PASS");
    Ok(())
}
