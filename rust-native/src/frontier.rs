//! Quarry and trail mechanics. New deposits are generated only on fresh terrain.
use crate::{
    bag::Stack,
    tools::{Kind, Tool},
    world::{World, X, Z},
};
#[derive(Default)]
pub struct Clock(f64);
impl Clock {
    pub fn reset(&mut self) {
        self.0 = 0.;
    }
    pub fn advance(&mut self, elapsed: f32) -> usize {
        if !elapsed.is_finite() || elapsed <= 0. {
            return 0;
        }
        self.0 += elapsed.min(0.15) as f64;
        let count = ((self.0 + 1e-8) / 0.05).floor().min(3.) as usize;
        self.0 = (self.0 - count as f64 * 0.05).max(0.);
        count
    }
}
// Old slot numbers and remaining lifetime are preserved, even for old near-broken tools.
static STARTERS: [Tool; 4] = [
    Tool {
        id: 240,
        name: "WOOD PICK",
        kind: Kind::Pick,
        speed: 2.,
        tier: 0,
        damage: 2,
        slot: 0,
    },
    Tool {
        id: 241,
        name: "STONE PICK",
        kind: Kind::Pick,
        speed: 4.,
        tier: 1,
        damage: 3,
        slot: 0,
    },
    Tool {
        id: 242,
        name: "STONE AXE",
        kind: Kind::Axe,
        speed: 4.,
        tier: 1,
        damage: 5,
        slot: 0,
    },
    Tool {
        id: 90,
        name: "WOOD HOE",
        kind: Kind::Hoe,
        speed: 2.,
        tier: 0,
        damage: 1,
        slot: 90,
    },
];
pub fn legacy(id: u16) -> Option<&'static Tool> {
    STARTERS.iter().find(|t| t.id == id)
}
pub fn deposits(w: &mut World) {
    let mut r = w.seed ^ 0xa5e17d4bfa32c603;
    let mut next = || {
        r = r
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (r >> 32) as u32
    };
    for z in (1..Z - 9).step_by(9) {
        for x in (1..X - 9).step_by(9) {
            for (id, depth, odds, span) in
                [(13, 9, 2, 6), (44, 7, 2, 5), (63, 5, 3, 4), (64, 3, 5, 3)]
            {
                if next() % odds != 0 {
                    continue;
                }
                let mut a = x + 2 + (next() % 5) as i32;
                let mut b = z + 2 + (next() % 5) as i32;
                let y = 2 + (next() % depth) as i32;
                for _ in 0..span {
                    if w.get(a, y, b) == 3 {
                        w.blocks[World::index(a, y, b)] = id;
                    }
                    match next() % 4 {
                        0 => a += 1,
                        1 => b += 1,
                        2 => a -= 1,
                        _ => b -= 1,
                    }
                }
            }
        }
    }
}
pub fn action(w: &World, p: [i32; 3]) -> Option<(u8, &'static str)> {
    let t = crate::tools::active(w)?;
    match (t.kind, w.get(p[0], p[1], p[2])) {
        (Kind::Axe, 5) => Some((65, "LOG PEELED")),
        (Kind::Shovel, 1 | 2) => Some((66, "TRAIL MADE")),
        _ => None,
    }
}
pub fn use_tool(w: &mut World, p: [i32; 3]) -> Result<&'static str, &'static str> {
    let (id, msg) = action(w, p).ok_or("NO TOOL ACTION")?;
    if id == 66 && w.get(p[0], p[1] + 1, p[2]) != 0 {
        return Err("CLEAR ABOVE TRAIL FIRST");
    }
    if !w.set(p[0], p[1], p[2], id) {
        return Err("CANNOT CHANGE HERE");
    }
    crate::tools::wear(w, 1);
    Ok(msg)
}
pub fn tile(id: u8, face: usize) -> u8 {
    match (id, face) {
        (65, 2 | 3) => 14,
        (66, 2) => 254,
        (66, _) => 2,
        _ => 251 + (id - 63),
    }
}
pub fn paint(p: &mut [u8]) {
    for t in 251..=255usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let n = ((x * 19 + y * 41 + x * y * 7 + 13 * t) ^ (x * 89 + y * 23)) % 23;
                let dx = x as i32 - 8;
                let dy = y as i32 - 8;
                let vein = [(3, 4), (12, 3), (8, 9), (3, 13), (14, 13)]
                    .iter()
                    .any(|&(a, b)| {
                        (x as i32 - a).abs() + (y as i32 - b).abs() <= 1 + (n % 2) as i32
                    });
                let c: [u8; 3] = match t {
                    251 if vein => [241, 173, 39],
                    252 if vein => [43, 207, 203],
                    251 | 252 => [82, 90, 105],
                    253 if (x * 3 + y / 6) % 7 < 2 => [163, 98, 47],
                    253 => [196, 136, 68],
                    254 if n % 5 == 0 => [134, 92, 57],
                    254 => [165, 120, 71],
                    _ if dx.abs() * 2 + dy.abs() * 3 < 20 && dx.abs() < 7 => [229, 151, 26],
                    _ => {
                        p[4 * ((t / 16 * 16 + y) * 256 + t % 16 * 16 + x) + 3] = 0;
                        continue;
                    }
                };
                let i = 4 * ((t / 16 * 16 + y) * 256 + t % 16 * 16 + x);
                for j in 0..3 {
                    p[i + j] = c[j].saturating_add(n as u8);
                }
                p[i + 3] = 255;
            }
        }
    }
}
fn stack(id: u16, n: u16) -> Stack {
    Stack {
        id,
        count: n,
        wear: crate::registry::initial_wear(id),
    }
}
pub fn scene(w: &mut World, s: &mut crate::settings::Settings, n: &str) {
    *w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.bag.slots.fill(Stack::default());
    w.bag.hotbar = 0;
    w.player = [60.5, 10., 65.5, 0., 0.];
    s.rain = false;
    s.third_person = n == "third";
    if n == "repair" || n == "repairdone" {
        w.grid.cells[0] = Stack {
            wear: 20,
            ..stack(110, 1)
        };
        w.grid.cells[4] = Stack {
            wear: 60,
            ..stack(110, 1)
        };
    }
    s.front_camera = false;
    let (tool, block) = match n {
        "trail" => (108, 2),
        "peel" => (242, 5),
        "diggold" => (110, 63),
        "digweak" => (241, 64),
        _ => (110, 64),
    };
    w.bag.slots[0] = stack(tool, 1);
    for (i, id) in [125, 85, 86, 111, 113].into_iter().enumerate() {
        w.bag.slots[i + 1] = stack(id, 1);
    }
    for x in 58..=62 {
        w.set(x, 10, 62, 3);
        w.set(x, 11, 62, [65, 63, block, 64, 65][(x - 58) as usize]);
    }
    w.sync_bag();
}
pub fn test(dir: &std::path::Path) -> std::io::Result<()> {
    for hz in [15, 20, 30, 60, 120] {
        let mut c = Clock::default();
        assert_eq!(
            (0..hz * 10)
                .map(|_| c.advance(1. / hz as f32))
                .sum::<usize>(),
            200
        );
    }
    let mut c = Clock::default();
    assert_eq!(c.advance(2.), 3);
    c.reset();
    assert_eq!(c.advance(0.02), 0);
    let path = dir.join("v19.bin");
    let old = std::fs::read(&path)?;
    let mut v = World::load(&path)?;
    assert_eq!(v.loaded_version, 19);
    let original = crate::world::checksum(&v.blocks);
    let bag = v.bag.clone();
    v.save(&path)?;
    drop(v);
    assert_eq!(std::fs::read(path.with_extension("v19-backup.bin"))?, old);
    let v = World::load(&path)?;
    assert_eq!(v.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(v.bag, bag);
    assert_eq!(crate::world::checksum(&v.blocks), original);
    drop(v);
    let g = World::generate(4040);
    for id in [63, 64] {
        let count = g.blocks.iter().filter(|&&b| b == id).count();
        assert!(count > 100);
        println!("DEPOSIT {} {}", id, count);
    }
    drop(g);
    let mut w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    let p = [60, 11, 58];
    w.set(60, 11, 58, 64);
    for id in [240, 241, 242, 115, 113] {
        w.bag.slots[0] = stack(id, 1);
        w.sync_bag();
        let b = w.bag.clone();
        assert!(w.mine(p).is_err());
        assert_eq!(w.bag, b);
        assert_eq!(w.get(60, 11, 58), 64);
    }
    w.bag.slots[0] = stack(110, 1);
    w.sync_bag();
    for (id, drop) in [(64, 86), (63, 125)] {
        w.set(60, 11, 58, id);
        assert_eq!(w.mine(p), Ok(drop));
        assert!(w.life.drops.iter().any(|d| d.stack.id == drop as u16));
    }
    assert_eq!(w.bag.active().wear, 249);
    w.bag.slots[0] = stack(241, 1);
    w.sync_bag();
    w.set(60, 11, 58, 44);
    w.mine(p).unwrap();
    assert_eq!(w.bag.active().wear, 139);
    assert!(w
        .life
        .drops
        .iter()
        .any(|d| d.stack.id == 44 && d.stack.count == 1));
    w.bag.slots[0] = Stack {
        wear: 1,
        ..stack(110, 1)
    };
    w.sync_bag();
    w.set(60, 11, 58, 3);
    assert_eq!(w.mine(p), Ok(12));
    assert_eq!(w.bag.active(), Stack::default());
    assert!(w
        .life
        .drops
        .iter()
        .any(|d| d.stack.id == 12 && d.stack.count == 1));
    w.bag.slots[0] = stack(242, 1);
    w.sync_bag();
    w.set(60, 11, 58, 5);
    w.set(60, 12, 58, 6);
    use_tool(&mut w, p).unwrap();
    assert!(crate::foliage::connected(&w, [60, 12, 58]));
    assert_eq!(w.bag.active().wear, 99);
    assert!(use_tool(&mut w, p).is_err());
    w.set(61, 11, 58, 2);
    w.set(61, 12, 58, 3);
    w.bag.slots[0] = stack(108, 1);
    w.sync_bag();
    assert!(use_tool(&mut w, [61, 11, 58]).is_err());
    assert_eq!(w.bag.active().wear, 132);
    w.set(61, 12, 58, 0);
    use_tool(&mut w, [61, 11, 58]).unwrap();
    assert_eq!(w.bag.active().wear, 131);
    w.grid.cells[0] = Stack {
        wear: 20,
        ..stack(110, 1)
    };
    w.grid.cells[8] = Stack {
        wear: 60,
        ..stack(110, 1)
    };
    assert!(w.grid.output(2).is_none());
    assert_eq!(w.grid.output(3).unwrap().wear, 92);
    w.grid.cells.swap(8, 4);
    w.bag.cursor = stack(5, 1);
    let grid = w.grid.cells;
    assert!(w.grid_craft(false).is_err());
    assert_eq!(w.grid.cells, grid);
    w.bag.cursor = Stack::default();
    w.grid_craft(true).unwrap();
    assert_eq!(w.bag.total(110), 1);
    let path = dir.join("quarry.bin");
    w.save(&path)?;
    drop(w);
    let mut w = World::load(&path)?;
    assert!(w.bag.slots.iter().any(|s| s.id == 110 && s.wear == 92));
    assert_eq!((w.get(60, 11, 58), w.get(61, 11, 58)), (65, 66));
    assert_eq!(w.bag.active().wear, 131);
    assert!(w.life.drops.iter().any(|d| d.stack.id == 125));
    w.bag.slots[0] = stack(90, 1);
    w.sync_bag();
    w.farm_use([61, 11, 58]).unwrap();
    assert_eq!(w.get(61, 11, 58), 60);
    let mut f = crate::containers::Furnace {
        input: stack(125, 3),
        fuel: stack(14, 1),
        ..Default::default()
    };
    for _ in 0..600 {
        f.tick().unwrap();
    }
    assert_eq!(f.output, stack(85, 3));
    w.set(61, 10, 60, 9);
    w.bag.add(f.output).unwrap();
    w.bag.add(stack(15, 2)).unwrap();
    w.sync_bag();
    w.craft(57).unwrap();
    assert_eq!(w.bag.total(115), 1);
    println!("QUARRY_CLOCK_TIER_DROPS_TRAIL_PEEL_SMELT_CRAFT_V19_BACKUP_REOPEN_PASS");
    Ok(())
}

// Original atlas art for installations with no texture sidecar.
pub fn original_icons(p: &mut [u8]) {
    for t in crate::tools::TOOLS.iter().chain(STARTERS.iter()) {
        let slot = if t.id >= 240 {
            100 + (t.id - 240) as usize
        } else {
            t.slot
        };
        let metal = match t.id {
            240 | 90 | 104..=106 => [194, 126, 60],
            241 | 242 | 107..=109 => [134, 155, 177],
            110..=114 => [210, 226, 236],
            115..=119 => [248, 183, 34],
            _ => [57, 215, 203],
        };
        for y in 0..16i32 {
            for x in 0..16i32 {
                let u = x + y - 15;
                let v = x - y;
                let head = match t.kind {
                    Kind::Pick => u.abs() <= 8 && (v - 8 + u.abs() / 2).abs() <= 2,
                    Kind::Shovel => u.abs() <= 4 && (v - 7).abs() + u.abs() / 2 <= 4,
                    Kind::Axe => (-6..=3).contains(&u) && (4..=10).contains(&v) && u + v > 0,
                    Kind::Hoe => (-7..=2).contains(&u) && (v - 7 + u.abs() / 3).abs() <= 1,
                    Kind::Sword => {
                        (v >= -3 && v <= 12 && u.abs() <= 2 && v + u.abs() <= 12)
                            || (v + 4).abs() <= 1 && u.abs() <= 5
                    }
                };
                let i =
                    ((128 + slot / 16 * 16 + y as usize) * 256 + slot % 16 * 16 + x as usize) * 4;
                let c = if head {
                    metal
                } else if u.abs() <= 1 && (-12..=8).contains(&v) {
                    [159, 90, 39]
                } else {
                    p[i + 3] = 0;
                    continue;
                };
                for k in 0..3 {
                    p[i + k] = if u > 0 {
                        (c[k] as u16 * 3 / 4) as u8
                    } else {
                        c[k]
                    };
                }
                p[i + 3] = 255;
            }
        }
    }
    for id in [85usize, 86] {
        for y in 0..16i32 {
            for x in 0..16i32 {
                let i = ((128 + id / 16 * 16 + y as usize) * 256 + id % 16 * 16 + x as usize) * 4;
                let a = (x - 8).abs();
                let b = (y - 8).abs();
                let c = if id == 85 {
                    [247, 177, 42]
                } else {
                    [41, 211, 200]
                };
                p[i + 3] = if (id == 85 && a <= 6 && b <= 3 && a + b < 9)
                    || (id == 86 && a + b <= 7 && a <= 5)
                {
                    255
                } else {
                    0
                };
                for k in 0..3 {
                    p[i + k] = if y < 7 {
                        c[k]
                    } else {
                        (c[k] as u16 * 3 / 4) as u8
                    };
                }
            }
        }
    }
}
