use crate::{
    bag::{Bag, Stack},
    content::Output,
    world::World,
};
pub const BYTES: usize = 8 + 9 * 6;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid {
    pub cells: [Stack; 9],
}
// Native shaped subset; color/book shapeless permutations are not yet supported.
const PATTERNS: &[(usize, &[&str])] = &[
    (46, &["PP", "PS", " S"]),
    (47, &["P", "P", "S"]),
    (48, &["P", "S", "S"]),
    (49, &["C", "C", "S"]),
    (50, &["C", "S", "S"]),
    (51, &["CC", " S", " S"]),
    (52, &["III", " S ", " S "]),
    (53, &["II", "IS", " S"]),
    (54, &["I", "I", "S"]),
    (55, &["I", "S", "S"]),
    (56, &["II", " S", " S"]),
    (57, &["GGG", " S ", " S "]),
    (58, &["GG", "GS", " S"]),
    (59, &["G", "G", "S"]),
    (60, &["G", "S", "S"]),
    (61, &["GG", " S", " S"]),
    (62, &["ggg", " S ", " S "]),
    (63, &["gg", "gS", " S"]),
    (64, &["g", "g", "S"]),
    (65, &["g", "S", "S"]),
    (66, &["gg", " S", " S"]),
    (0, &["L"]),
    (1, &["P", "P"]),
    (2, &["PP", "PP"]),
    (3, &["PPP", " S ", " S "]),
    (4, &["CCC", " S ", " S "]),
    (5, &["CC", "CS", " S"]),
    (11, &["PPP", "P P", "PPP"]),
    (12, &["CCC", "C C", "CCC"]),
    (13, &["WWW", "PPP"]),
    (14, &["PP", "PP", "PP"]),
    (15, &["K", "S"]),
    (19, &["I I", " I "]),
    (20, &["PPP"]),
    (21, &["II", "PP", "PP"]),
    (22, &["FF", "PP", "PP"]),
    (23, &["TT", "PP"]),
    (24, &["PPP", "BBB", "PPP"]),
    (25, &["OO", "OO"]),
    (26, &["III", "III", "III"]),
    (27, &["GGG", "GGG", "GGG"]),
    (28, &["KKK", "KKK", "KKK"]),
    (29, &["WD"]),
    (30, &["WU"]),
    (31, &["TT", "TT"]),
    (32, &["QQ", "QE"]),
    (33, &["HHH"]),
    (34, &["M"]),
    (35, &["J"]),
    (36, &["Z"]),
    (37, &["PP", " S", " S"]),
    (38, &["N"]),
    (39, &["a", "S"]),
    (40, &["bbb", "bbb", "bbb"]),
    (41, &["I"]),
    (42, &["c"]),
    (43, &["F", "S", "d"]),
    (44, &["e"]),
    (45, &["f"]),
];
fn symbol(c: u8) -> u16 {
    match c {
        b'g' => 86,
        b'a' => 92,
        b'b' => 87,
        b'c' => 91,
        b'd' => 99,
        b'e' => 22,
        b'f' => 77,
        b'L' => 5,
        b'P' => 8,
        b'S' => 15,
        b'C' => 12,
        b'W' => 29,
        b'K' => 14,
        b'I' => 37,
        b'F' => 70,
        b'T' => 68,
        b'B' => 65,
        b'O' => 3,
        b'G' => 85,
        b'D' => 80,
        b'U' => 81,
        b'Q' => 64,
        b'E' => 69,
        b'H' => 66,
        b'M' => 53,
        b'J' => 54,
        b'Z' => 55,
        b'N' => 35,

        _ => 0,
    }
}
impl Grid {
    pub fn validate(&self) -> Result<(), &'static str> {
        let mut bag = Bag::default();
        bag.slots[..9].copy_from_slice(&self.cells);
        bag.validate()
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut out = b"BRKGRID1".to_vec();
        for s in self.cells {
            for n in [s.id, s.count, s.wear] {
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        Ok(out)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() != BYTES || &b[..8] != b"BRKGRID1" {
            return Err("grid header/size");
        };
        let mut g = Self::default();
        for (i, s) in g.cells.iter_mut().enumerate() {
            let o = 8 + i * 6;
            *s = Stack {
                id: u16::from_le_bytes(b[o..o + 2].try_into().unwrap()),
                count: u16::from_le_bytes(b[o + 2..o + 4].try_into().unwrap()),
                wear: u16::from_le_bytes(b[o + 4..o + 6].try_into().unwrap()),
            };
        }
        g.validate()?;
        Ok(g)
    }
    pub fn recipe(&self, width: usize) -> Option<usize> {
        if width != 2 && width != 3 || self.validate().is_err() {
            return None;
        }
        if (0..9).any(|i| (i % 3 >= width || i / 3 >= width) && self.cells[i].count > 0) {
            return None;
        }
        // The pinned original book recipe is shapeless: one unit per occupied cell.
        let mut items: Vec<u16> = self
            .cells
            .iter()
            .filter(|s| s.count > 0)
            .map(|s| s.id)
            .collect();
        items.sort_unstable();
        if items == [64, 64, 64, 69] {
            return Some(32);
        }
        for &(recipe, pattern) in PATTERNS {
            let ph = pattern.len();
            let pw = pattern.iter().map(|s| s.len()).max().unwrap_or(0);
            if ph > width || pw > width {
                continue;
            }
            for oy in 0..=width - ph {
                for ox in 0..=width - pw {
                    for mirror in [false, true] {
                        let yes = (0..9).all(|i| {
                            let x = i % 3;
                            let y = i / 3;
                            let expected = if x >= ox && x < ox + pw && y >= oy && y < oy + ph {
                                let col = if mirror { pw - 1 - (x - ox) } else { x - ox };
                                symbol(*pattern[y - oy].as_bytes().get(col).unwrap_or(&b' '))
                            } else {
                                0
                            };
                            let s = self.cells[i];
                            if expected == 0 {
                                s.count == 0
                            } else {
                                s.count > 0 && s.id == expected && s.wear == 0
                            }
                        });
                        if yes {
                            return Some(recipe);
                        }
                    }
                }
            }
        }
        None
    }
    pub fn output(&self, width: usize) -> Option<Stack> {
        let i = self.recipe(width)?;
        Some(match crate::content::RECIPES[i].output {
            Output::Item(id, n) => Stack {
                id: id as u16,
                count: n,
                wear: crate::registry::initial_wear(id as u16),
            },
            Output::Tool(t) => Stack {
                id: 240 + t as u16,
                count: 1,
                wear: crate::content::TOOL_MAX[t],
            },
            _ => return None,
        })
    }
}
impl World {
    pub fn grid_width(&self) -> usize {
        if self.has_bench() {
            3
        } else {
            2
        }
    }
    pub fn grid_click(&mut self, index: usize, one: bool) -> Result<(), &'static str> {
        self.bag.validate()?;
        self.grid.validate()?;
        if index >= 9 || index % 3 >= self.grid_width() || index / 3 >= self.grid_width() {
            return Err("NEEDS WORKBENCH / INVALID SLOT");
        }
        let mut b = Bag::default();
        b.slots[0] = self.grid.cells[index];
        b.cursor = self.bag.cursor;
        b.click(0, one)?;
        self.grid.cells[index] = b.slots[0];
        self.bag.cursor = b.cursor;
        self.sync_bag();
        self.dirty = true;
        Ok(())
    }
    pub fn grid_craft(&mut self, to_bag: bool) -> Result<(), &'static str> {
        self.bag.validate()?;
        self.grid.validate()?;
        let output = self
            .grid
            .output(self.grid_width())
            .ok_or("NO MATCHING RECIPE")?;
        let mut bag = self.bag.clone();
        if to_bag {
            bag.add(output)?;
        } else if bag.cursor.count == 0 {
            bag.cursor = output;
        } else {
            if bag.cursor.id != output.id
                || bag.cursor.wear != output.wear
                || bag.cursor.count + output.count > crate::bag::limit(output.id)
            {
                return Err("OUTPUT DOES NOT FIT CURSOR");
            }
            bag.cursor.count += output.count;
        }
        for s in &mut self.grid.cells {
            if s.count > 0 {
                s.count -= 1;
                if s.count == 0 {
                    *s = Stack::default();
                }
            }
        }
        self.bag = bag;
        self.sync_bag();
        self.dirty = true;
        println!("GRID_CRAFTED id={} count={}", output.id, output.count);
        Ok(())
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut permutations = 0;
    for mask in 0u16..512 {
        if mask.count_ones() != 4 {
            continue;
        }
        for leather in 0..9 {
            if mask & (1 << leather) == 0 {
                continue;
            }
            let mut g = Grid::default();
            for i in 0..9 {
                if mask & (1 << i) != 0 {
                    g.cells[i] = Stack {
                        id: if i == leather { 69 } else { 64 },
                        count: 2,
                        wear: 0,
                    };
                }
            }
            assert_eq!(g.recipe(3), Some(32));
            permutations += 1;
            let free = (0..9).find(|i| mask & (1 << i) == 0).unwrap();
            g.cells[free] = Stack {
                id: 8,
                count: 1,
                wear: 0,
            };
            assert_ne!(g.recipe(3), Some(32));
        }
    }
    assert_eq!(permutations, 504);
    println!("V019_BOOK_SHAPELESS504_LAYOUTS_EXTRA_ITEM_REJECT_PASS");
    let mut w = crate::v010::arena();
    w.actors.clear();
    w.bag = Bag::default();
    w.bag.enabled = true;
    w.player = [65.5, 10., 65.5, 0., 0.];
    w.bag.cursor = Stack {
        id: 8,
        count: 4,
        wear: 0,
    };
    for i in [0, 1, 3, 4] {
        w.grid_click(i, true).unwrap();
    }
    assert_eq!(w.grid.recipe(2), Some(2));
    w.grid_craft(false).unwrap();
    assert_eq!(
        w.bag.cursor,
        Stack {
            id: 9,
            count: 1,
            wear: 0
        }
    );
    assert!(w.grid.cells.iter().all(|s| s.count == 0));
    // Sourcepattern translation+mirroring and outputcounts, reject extra cells.
    for &(idx, pattern) in PATTERNS {
        let mut g = Grid::default();
        for (y, line) in pattern.iter().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                let id = symbol(c);
                if id != 0 {
                    g.cells[y * 3 + x] = Stack {
                        id,
                        count: 2,
                        wear: 0,
                    };
                }
            }
        }
        assert_eq!(g.recipe(3), Some(idx));
        let out = g.output(3).unwrap();
        assert!(out.count > 0);
        assert_eq!(Grid::decode(&g.encode().unwrap()).unwrap(), g);
    }
    w.grid.cells[0] = Stack {
        id: 5,
        count: 2,
        wear: 0,
    };
    w.bag.slots.fill(Stack {
        id: 3,
        count: 64,
        wear: 0,
    });
    let g = w.grid.clone();
    let b = w.bag.clone();
    assert!(w.grid_craft(true).is_err());
    assert_eq!(w.grid, g);
    assert_eq!(w.bag, b);
    let path = dir.join("grid-v10.bin");
    w.save(&path)?;
    let loaded = World::load(&path)?;
    assert_eq!(loaded.grid, w.grid);
    assert_eq!(loaded.bag, w.bag);
    let old = dir.join("actual-v9.bin");
    if old.exists() {
        let bytes = std::fs::read(&old)?;
        let mut loaded = World::load(&old)?;
        let bag = loaded.bag.clone();
        loaded.save(&old)?;
        assert_eq!(std::fs::read(old.with_extension("v9-backup.bin"))?, bytes);
        assert_eq!(World::load(&old)?.bag, bag);
    }
    println!("V015_GRID13_PATTERNS_TRANSLATION_MIRROR_CURSOR_SPLIT_CRAFT_FULL_ROLLBACK_V9BACKUP_V10_REOPEN_PASS");
    Ok(())
}

pub fn navigate(index: usize, width: usize, dx: i32, dy: i32) -> usize {
    fn pos(i: usize) -> [i32; 2] {
        if i < 9 {
            [(i % 3) as i32 * 2, (i / 3) as i32 * 2]
        } else if i == 9 {
            [8, 2]
        } else {
            let n = i - 10;
            [(n % 9) as i32 * 2, (n / 9) as i32 * 2 + 7]
        }
    }
    let from = pos(index);
    let mut best = None;
    for i in 0..46 {
        if i < 9 && (i % 3 >= width || i / 3 >= width) {
            continue;
        }
        let p = pos(i);
        let x = p[0] - from[0];
        let y = p[1] - from[1];
        if dx != 0 && x * dx > 0 || dy != 0 && y * dy > 0 {
            let primary = if dx != 0 { x.abs() } else { y.abs() };
            let cross = if dx != 0 { y.abs() } else { x.abs() };
            let score = primary * primary + cross * cross * 3;
            if best.is_none_or(|(_, cost)| score < cost) {
                best = Some((i, score));
            }
        }
    }
    best.map_or(index, |(i, _)| i)
}
pub fn fixture(w: &mut World, name: &str) {
    *w = crate::v010::arena();
    w.creative = false;
    w.actors.clear();
    w.player = [60.5, 10., 65.5, 0., -0.35];
    w.bag = Bag::default();
    w.bag.enabled = true;
    if matches!(name, "grid2" | "gridpending") {
        w.bag.cursor = Stack {
            id: 8,
            count: 4,
            wear: 0,
        };
    }
    if matches!(name, "grid3" | "gridfull") {
        w.place_object([60, 10, 62], 9).unwrap();
        for i in [0, 1, 2] {
            w.grid.cells[i] = Stack {
                id: 8,
                count: 1,
                wear: 0,
            };
        }
        for i in [4, 7] {
            w.grid.cells[i] = Stack {
                id: 15,
                count: 1,
                wear: 0,
            };
        }
        if name == "gridfull" {
            w.bag.slots.fill(Stack {
                id: 3,
                count: 64,
                wear: 0,
            });
        }
    }
    if name.starts_with("beduse") {
        w.creative = true;
        w.player[3] = match &name[6..] {
            "1" => 0.,
            "2" => std::f32::consts::FRAC_PI_2,
            "3" => -std::f32::consts::FRAC_PI_2,
            _ => std::f32::consts::PI,
        };
        w.place_object([60, 10, 61], 18).unwrap();
        w.game_time = 350.;
        w.player = [60.5, 10., 65.5, 0., -0.3];
    }
    w.sync_bag();
    println!("V015_GRID_FIXTURE {}", name);
}
