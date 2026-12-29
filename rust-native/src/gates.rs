//! Gateways. Separate voxel grids, keyed by world and destination.
//! The Sift resonance puzzle is an original BrickRust rule.
use crate::{
    bag::Stack,
    content::{Output, Recipe},
    realms, storage,
    world::{World, X, Y, Z},
};
use std::{fs, io, io::Write, path::Path};
type Point = [i32; 3];
pub fn recipes() -> [Recipe; 4] {
    [
        Recipe {
            name: "FLINT AND STEEL",
            cost: &[(37, 1), (70, 1)],
            output: Output::Item(222, 1),
            bench: false,
        },
        Recipe {
            name: "4 END EYES",
            cost: &[(51, 1), (138, 1)],
            output: Output::Item(223, 4),
            bench: false,
        },
        Recipe {
            name: "4 END FRAMES",
            cost: &[(51, 1), (56, 2)],
            output: Output::Item(224, 4),
            bench: false,
        },
        Recipe {
            name: "2 OBSIDIAN",
            cost: &[(12, 2), (14, 1), (51, 1)],
            output: Output::Item(56, 2),
            bench: false,
        },
    ]
}
pub fn kind(seed: u64) -> u8 {
    if !(9_000_000..12_000_000).contains(&seed) {
        return 0;
    }
    let k = (seed / 1_000_000) as u8;
    if (0..3).any(|n| realms::seed(3 * k + n) == seed) {
        k - 8
    } else {
        0
    }
}
pub fn name(k: u8) -> &'static str {
    ["OVERWORLD", "NETHER", "THE END", "THE SIFT"][k as usize]
}
pub fn protected([x, y, z]: Point) -> bool {
    (x - 256).abs() <= 3 && (z - 252).abs() <= 3 && (13..=18).contains(&y)
}
fn cell(w: &World, p: Point) -> u8 {
    w.get(p[0], p[1], p[2])
}
fn put(w: &mut World, p: Point, id: u8) {
    w.blocks[World::index(p[0], p[1], p[2])] = id
}
fn set(w: &mut World, p: Point, id: u8) {
    w.set(p[0], p[1], p[2], id);
}
fn offset(p: Point, axis: usize, i: i32, j: i32) -> Point {
    let mut q = p;
    q[axis] += i;
    q[1] += j;
    q
}
fn border(i: i32, j: i32) -> bool {
    (i == 0 || i == 3) != (j == 0 || j == 4)
}
fn gate(w: &mut World, origin: Point, axis: usize, id: u8, lit: bool) {
    for i in 0..=3 {
        for j in 0..=4 {
            let frame = if id == 118 { 77 } else { 56 };
            put(
                w,
                offset(origin, axis, i, j),
                if i == 0 || i == 3 || j == 0 || j == 4 {
                    frame
                } else if lit {
                    id
                } else {
                    0
                },
            );
        }
    }
}
fn ring([x, y, z]: Point) -> Vec<Point> {
    let mut v = Vec::with_capacity(12);
    for i in -1..=1 {
        for j in [-2, 2] {
            v.extend([[x + i, y, z + j], [x + j, y, z + i]])
        }
    }
    v
}
fn pool([x, y, z]: Point) -> Vec<Point> {
    let mut v = Vec::with_capacity(9);
    for i in -1..=1 {
        for j in -1..=1 {
            v.push([x + i, y, z + j])
        }
    }
    v
}
fn well(w: &mut World, p: Point, open: bool) {
    for q in ring(p) {
        put(w, q, if open { 120 } else { 119 })
    }
    for q in pool(p) {
        put(w, q, if open { 117 } else { 0 })
    }
}
// Only newly generated maps get the buried vault. Never carve an upgraded player save.
pub fn ruin(w: &mut World) {
    let (x, z) = (352, 242);
    for a in x - 7..=x + 7 {
        for b in z - 6..=z + 6 {
            for y in 2..=9 {
                let edge = a == x - 7 || a == x + 7 || b == z - 6 || b == z + 6;
                put(
                    w,
                    [a, y, b],
                    if y == 2 || y == 9 || edge {
                        if y == 9 && a % 4 == 0 && b % 3 == 0 {
                            75
                        } else {
                            52
                        }
                    } else {
                        0
                    },
                );
            }
        }
    }
    well(w, [x - 3, 3, z], false);
    resonance(w, [x + 2, 2, z - 3]);
    for i in 0..=21 {
        let y = 2 + i;
        let b = z + 3 + i;
        if i > 7 && w.top(x, b) < y {
            break;
        }
        for a in x - 1..=x + 1 {
            put(w, [a, y, b], if a == x - 1 && i % 4 == 0 { 75 } else { 52 });
            for h in 1..=4 {
                put(w, [a, y + h, b], 0)
            }
        }
    }
}
fn resonance(w: &mut World, o: Point) {
    gate(w, o, 0, 118, false);
    for (i, id) in [75, 76, 78].into_iter().enumerate() {
        put(w, [o[0] + i as i32, o[1] + 1, o[2] + 2], id)
    }
}
pub fn camp(w: &mut World) {
    w.player = [256.5, 14., 256.5, 0., -0.22];
    w.spawn = [256.5, 14., 256.5];
    gate(w, [246, 13, 247], 0, 115, false);
    well(w, [256, 14, 247], false);
    resonance(w, [263, 13, 247]);
    for x in 244..=269 {
        for z in 244..=254 {
            if cell(w, [x, 13, z]) == 1 {
                put(
                    w,
                    [x, 13, z],
                    if x % 4 == 0 && z % 4 == 0 { 75 } else { 52 },
                )
            }
        }
    }
    for (i, (id, count)) in [(222, 1), (223, 12), (56, 14), (224, 12), (8, 32), (67, 8)]
        .into_iter()
        .enumerate()
    {
        w.bag.slots[i] = Stack { id, count, wear: 0 }
    }
    w.bag.slots[6] = crate::gear::full(crate::gear::BOW);
    w.bag.slots[7] = crate::gear::full(112);
    w.bag.slots[9] = Stack {
        id: 36,
        count: 32,
        wear: 0,
    };
    w.bag.hotbar = 0;
    w.sync_bag();
}
fn hash(x: i32, z: i32, s: u64) -> u32 {
    let mut k =
        (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b) ^ s as u32;
    k = (k ^ (k >> 16)).wrapping_mul(0x7feb352d);
    k ^ (k >> 15)
}
pub fn generate(w: &mut World) {
    let dim = kind(w.seed);
    assert!(dim > 0);
    let area = (X * Z) as usize;
    let mut profile = vec![(0u8, 0u8, 0u8, 0u8); area];
    for z in 0..Z {
        for x in 0..X {
            let (u, v) = (x - 256, z - 256);
            let d = u * u + v * v;
            let n = hash(x, z, w.seed);
            let k = hash(x / 12, z / 12, w.seed);
            let a = hash(x / 5, z / 5, w.seed);
            let flat = u.abs() <= 13 && v.abs() <= 13;
            let (bottom, top, cap, roof) = match dim {
                1 => {
                    let channel = ((x + z / 2 + ((z / 11) % 5) * 2) % 57) < 7;
                    let h = if flat {
                        13
                    } else if channel {
                        7
                    } else {
                        10 + (k % 8 + a % 3) as u8
                    };
                    (
                        0,
                        h,
                        if n % 49 == 0 {
                            69
                        } else if k % 3 == 0 {
                            68
                        } else {
                            67
                        },
                        (33 + k % 7 + a % 3) as u8,
                    )
                }
                2 => {
                    let island = (x % 48 - 24).pow(2) + (z % 48 - 24).pow(2) < 90 + (a % 32) as i32
                        && k % 4 != 0;
                    if d < 2800 + (a % 180) as i32 || island {
                        let h = if flat {
                            13
                        } else if d < 3000 {
                            12 + (a % 3) as u8
                        } else {
                            13 + (k % 7) as u8
                        };
                        (5 + (n % 4) as u8, h, if n % 131 == 0 { 72 } else { 80 }, 48)
                    } else {
                        (48, 0, 0, 48)
                    }
                }
                _ => {
                    let spire = (x % 21 - 10).pow(2) + (z % 21 - 10).pow(2) < 6;
                    let h = if flat {
                        13
                    } else if spire {
                        24 + (k % 14) as u8
                    } else if (z + x / 2) % 33 < 5 {
                        7
                    } else {
                        10 + (k % 6 + a % 4) as u8
                    };
                    (
                        0,
                        h,
                        if spire || n % 26 == 0 {
                            104
                        } else if k % 2 == 0 {
                            81
                        } else {
                            70
                        },
                        48,
                    )
                }
            };
            profile[(x + X * z) as usize] = (bottom, top, cap, roof);
        }
    }
    for (y, layer) in w.blocks.chunks_exact_mut(area).enumerate() {
        for (i, &(bottom, top, cap, roof)) in profile.iter().enumerate() {
            let y = y as u8;
            layer[i] = if y >= roof {
                if y == roof && i % 37 == 0 {
                    75
                } else {
                    67
                }
            } else if y < bottom {
                0
            } else if y < top {
                if dim == 1 && (2..=9).contains(&y) && ((i.wrapping_mul(31) ^ (y as usize * 97)) % 197) == 0 {
                    crate::nether_combat::ANCIENT_DEBRIS
                } else {
                    [3, 67, 80, 70][dim as usize]
                }
            } else if y == top {
                cap
            } else if dim == 1 && y <= 8 {
                121
            } else if dim == 3 && y <= 8 {
                23
            } else {
                0
            };
        }
    }
    drop(profile);
    for z in 243..=269 {
        for x in 243..=269 {
            put(
                w,
                [x, 13, z],
                if x % 7 == 0 && z % 7 == 0 {
                    if dim == 1 {
                        75
                    } else {
                        76
                    }
                } else {
                    [1, 73, 80, 81][dim as usize]
                },
            );
        }
    }
    match dim {
        1 => {
            for z in (28..500).step_by(56) {
                for x in (18..504).step_by(37) {
                    if (x - 256i32).abs() < 14 && (z - 256i32).abs() < 14 {
                        continue;
                    }
                    for y in 8..=36 {
                        put(w, [x, y, z], if y % 9 == 0 { 69 } else { 73 })
                    }
                }
            }
            gate(w, [255, 13, 252], 0, 115, true);
        }
        2 => {
            for (dx, dz) in [
                (22, 0),
                (-22, 0),
                (0, 22),
                (0, -22),
                (16, 16),
                (-16, -16),
                (-16, 16),
                (16, -16),
            ] {
                let h = 22 + (hash(dx, dz, w.seed) % 13) as i32;
                for x in -2..=2 {
                    for z in -2..=2 {
                        if x * x + z * z <= 5 {
                            for y in 10..h {
                                put(w, [256 + dx + x, y, 256 + dz + z], 56)
                            }
                        }
                    }
                }
                put(w, [256 + dx, h, 256 + dz], 76);
            }
            well(w, [256, 14, 252], true);
            for x in 254..=258 {
                for z in 258..=262 {
                    put(w, [x, 13, z], 56)
                }
            }
        }
        _ => gate(w, [255, 13, 252], 0, 118, true),
    }
    w.spawn = [256.5, 14., 260.5];
    w.player = [256.5, 14., 260.5, 0., -0.16];
    w.game_time = match dim {
        1 => 395.,
        2 => 350.,
        _ => 82.,
    };
    if dim == 3 {
        w.seed_fluids()
    }
}
pub fn paint(p: &mut [u8]) {
    crate::hatch::paint(p);
    for t in 0..11usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let i = if t == 10 {
                    ((384 + y) * 256 + 112 + x) * 4
                } else {
                    (((384 + t / 7 * 16 + y) * 256) + (t % 7) * 16 + x) * 4
                };
                let u = x as i32 - 7;
                let v = y as i32 - 7;
                let edge = (u * u + v * v) as usize;
                let n = (x * 23 + y * 17 + x * y * 7) % 31;
                let c = match t {
                    0 | 1 => {
                        if (edge / 6 + 2 * x + y) % 7 < 2 {
                            [206, 118, 254]
                        } else {
                            [99 + n as u8, 35, 179 + n as u8]
                        }
                    }
                    2 => {
                        if n % 13 == 0 {
                            [191, 251, 239]
                        } else {
                            [12, 18 + n as u8, 46]
                        }
                    }
                    3 => {
                        if (x + y * 2) % 6 <= 1 {
                            [134, 255, 217]
                        } else {
                            [14, 115 + n as u8, 147]
                        }
                    }
                    4 | 5 => {
                        let bevel = x.min(15 - x).min(y.min(15 - y));
                        let q = n as u8;
                        let r = (x as i32 * 2 - 15).pow(2) + (y as i32 * 2 - 15).pow(2);
                        if bevel == 0 {
                            [18, 52, 58]
                        } else if bevel == 1 {
                            [58 + q, 125 + q, 121 + q]
                        } else if r > 133 {
                            [24 + q / 2, 73 + q, 79 + q]
                        } else if r > 88 {
                            [165 + q, 133 + q, 71 + q / 2]
                        } else if t == 4 {
                            [13 + q / 2, 25 + q / 2, 36 + q / 2]
                        } else if x == 6 && y == 5 || x == 5 && y == 6 {
                            [239, 255, 214]
                        } else if (7..9).contains(&x) && r < 64 {
                            [10, 32, 43]
                        } else if r < 42 {
                            [203 + q, 221 + q, 92 + q]
                        } else {
                            [46 + q, 170 + q, 132 + q]
                        }
                    }
                    10 => {
                        let q = n as u8;
                        if y < 2 || y == 5 || y > 13 {
                            [19 + q / 2, 51 + q, 60 + q]
                        } else if y < 5 {
                            if (x + 2) % 5 == 0 {
                                [210, 169, 92]
                            } else {
                                [48 + q, 109 + q, 111 + q]
                            }
                        } else if y == 6 || y == 13 {
                            [136 + q, 112 + q, 71 + q / 2]
                        } else if x == 0 || x == 15 || ((x + 3) % 8 == 0 && y == 10) {
                            [123 + q, 111 + q, 89 + q]
                        } else {
                            [191 + q, 172 + q, 128 + q]
                        }
                    }
                    6 => [255, 63 + n as u8 * 4, 8],
                    7 => {
                        if (u + v).abs() < 2 && u > -5 || (24..=40).contains(&edge) && v <= 2 {
                            [218, 231, 238]
                        } else if u > 0 && v > 0 && edge < 46 {
                            [76, 85, 101]
                        } else {
                            continue;
                        }
                    }
                    8 => {
                        if edge > 49 {
                            continue;
                        } else if u.abs() <= 1 && v.abs() < 5 {
                            [21, 42, 45]
                        } else if edge < 27 {
                            [236, 239, 64]
                        } else {
                            [45, 209, 173]
                        }
                    }
                    _ => {
                        if edge < 20 {
                            [15, 28, 44]
                        } else if edge < 34 {
                            [222, 183, 79]
                        } else {
                            [37, 124, 115]
                        }
                    }
                };
                p[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
    }
}

// Click any inside edge of a minimum frame. Never replace water or a solid block.
fn ignite(w: &mut World, p: Point) -> bool {
    for axis in [0, 2] {
        for i in 0..=3 {
            for j in 0..=4 {
                if !border(i, j) && i != 0 && i != 3 {
                    continue;
                }
                let o = offset(p, axis, -i, -j);
                let mut ok = true;
                for x in 0..=3 {
                    for y in 0..=4 {
                        let q = offset(o, axis, x, y);
                        if border(x, y) {
                            ok &= cell(w, q) == 56;
                        } else if (1..=2).contains(&x) && (1..=3).contains(&y) {
                            ok &= cell(w, q) == 0;
                        }
                    }
                }
                if ok {
                    for a in 1..=2 {
                        for b in 1..=3 {
                            set(w, offset(o, axis, a, b), if axis == 0 { 115 } else { 116 });
                        }
                    }
                    return true;
                }
            }
        }
    }
    false
}
fn focus(w: &World, p: Point) -> Option<Point> {
    for a in ring([0, 0, 0]) {
        let q = [p[0] - a[0], p[1], p[2] - a[2]];
        if ring(q).into_iter().all(|k| matches!(cell(w, k), 119 | 120)) {
            return Some(q);
        }
    }
    None
}
pub fn collapse(w: &mut World, p: Point, old: u8) {
    let mut todo = vec![p];
    let allowed = match old {
        56 => 115..=116,
        119 | 120 => 117..=117,
        77 => 118..=118,
        _ => return,
    };
    while let Some(q) = todo.pop() {
        for a in 0..3 {
            for delta in [-1, 1] {
                let mut r = q;
                r[a] += delta;
                if allowed.contains(&cell(w, r)) {
                    set(w, r, 0);
                    todo.push(r)
                }
            }
        }
    }
}
fn strike(w: &mut World, p: Point, note: &mut Option<(Point, u8)>) -> Option<&'static str> {
    let color = match cell(w, p) {
        75 => 0,
        76 => 1,
        78 => 2,
        _ => return None,
    };
    let o = [p[0] - color, p[1] - 1, p[2] - 2];
    for (i, id) in [75, 76, 78].into_iter().enumerate() {
        if w.get(o[0] + i as i32, p[1], p[2]) != id {
            return None;
        }
    }
    for i in 0..=3 {
        for j in 0..=4 {
            let v = cell(w, offset(o, 0, i, j));
            if border(i, j) && v != 77 {
                return None;
            }
            if (1..=2).contains(&i) && (1..=3).contains(&j) && v != 0 {
                return Some("CLEAR THE RUNE ARCH");
            }
        }
    }
    let step = note.filter(|(pos, _)| *pos == o).map(|v| v.1).unwrap_or(0);
    if color != [0, 2, 1][step as usize] {
        *note = None;
        return Some("RESET  SUN - DUSK - MOON");
    }
    if step < 2 {
        *note = Some((o, step + 1));
        return Some(if step == 0 {
            "1/3 SUN   NEXT DUSK"
        } else {
            "2/3 DUSK   NEXT MOON"
        });
    }
    *note = None;
    for i in 1..=2 {
        for j in 1..=3 {
            set(w, offset(o, 0, i, j), 118);
        }
    }
    Some("SIFT OPEN - STEP THROUGH")
}
pub fn use_on(w: &mut World, hit: Option<Point>, note: &mut Option<(Point, u8)>) -> Option<String> {
    let k = kind(w.seed);
    let id = w.bag.active().id;
    let block = hit.map(|p| cell(w, p)).unwrap_or(0);
    if k != 0 && !(k == 1 && id == 222 && block == 56) {
        return None;
    }
    if id == 222 && block == 56 {
        return Some(
            if ignite(w, hit?) {
                "NETHER LIT - STAND INSIDE"
            } else {
                "NEED A CLEAR 4 X 5 FRAME"
            }
            .into(),
        );
    }
    if id == 223 {
        if block == 120 {
            return Some("EYE ALREADY SET".into());
        }
        if block != 119 {
            return Some(format!(
                "VAULT X {:+} Z {:+}  Y 3",
                352 - w.player[0] as i32,
                242 - w.player[2] as i32
            ));
        }
        let Some(c) = focus(w, hit?) else {
            return Some("NEED 12 FRAMES AROUND 3 X 3".into());
        };
        if pool(c).iter().any(|&q| cell(w, q) != 0) {
            return Some("CLEAR THE NINE CENTER CELLS".into());
        }
        if !w.creative {
            let s = &mut w.bag.slots[w.bag.hotbar as usize];
            if s.count == 0 {
                return None;
            }
            s.count -= 1;
            if s.count == 0 {
                *s = Stack::default()
            }
            w.sync_bag();
        }
        set(w, hit?, 120);
        let count = ring(c).into_iter().filter(|&q| cell(w, q) == 120).count();
        if count == 12 {
            for q in pool(c) {
                set(w, q, 117)
            }
            return Some("12/12  END OPEN - JUMP IN".into());
        }
        return Some(format!("END EYES {}/12", count));
    }
    if id == 0 {
        return strike(w, hit?, note).map(str::to_string);
    }
    None
}
#[derive(Default)]
pub struct Transit {
    pub lock: bool,
    pub seconds: f32,
    pub note: Option<(Point, u8)>,
    pub heat: f32,
    pub last: u8,
}
impl Transit {
    pub fn tick(&mut self, w: &World, dt: f32) -> Option<u8> {
        let [x, y, z, _, _] = w.player;
        let f = |y: f32| w.get(x.floor() as i32, y.floor() as i32, z.floor() as i32);
        let id = match f(y + 0.01) {
            115..=118 => f(y + 0.01),
            _ => f(y + 0.75),
        };
        let k = match id {
            115 | 116 => 1,
            117 => 2,
            118 => 3,
            _ => 0,
        };
        if k != self.last {
            self.seconds = 0.;
            self.last = k
        }
        if k == 0 {
            self.lock = false;
            self.seconds = 0.;
            return None;
        }
        if self.lock {
            return None;
        }
        self.seconds += dt;
        if w.creative || k == 2 || self.seconds >= if k == 1 { 4.0 } else { 1.0 } {
            self.lock = true;
            self.seconds = 0.;
            return Some(k);
        }
        None
    }
}
fn link(d: &Path, slot: u8) -> std::path::PathBuf {
    d.join(format!("gate-{}-{}.txt", slot % 3 + 1, slot / 3))
}
pub fn destination(data: &Path, slot: u8, k: u8) -> io::Result<u8> {
    if !(1..=3).contains(&k) {
        return Err(io::Error::other("invalid gate"));
    }
    if slot < 27 {
        let target = (k + 8) * 3 + slot % 3;
        let p = link(data, target);
        let t = p.with_extension("tmp");
        let mut file = fs::File::create(&t)?;
        writeln!(file, "{}", slot)?;
        file.sync_all()?;
        drop(file);
        fs::rename(t, p)?;
        return Ok(target);
    }
    if slot / 3 != k + 8 {
        return Err(io::Error::other("wrong return gate"));
    }
    let back = fs::read_to_string(link(data, slot))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|&n| n < 27 && n % 3 == slot % 3 && storage::slot_path(data, n).is_file())
        .unwrap_or(slot % 3);
    if !storage::slot_path(data, back).is_file() {
        return Err(io::Error::other("missing overworld"));
    }
    Ok(back)
}
pub fn arrival(w: &mut World, inbound: bool) -> io::Result<()> {
    let base = if inbound {
        [256.5, 14., 260.5]
    } else {
        [
            w.player[0].floor() + 0.5,
            w.player[1].round(),
            w.player[2].floor() + 0.5,
        ]
    };
    for r in 0i32..=6 {
        for dy in [0., 1., -1., 2., -2.] {
            for x in -r..=r {
                for z in -r..=r {
                    if x.abs().max(z.abs()) != r {
                        continue;
                    }
                    let p = [base[0] + x as f32, base[1] + dy, base[2] + z as f32];
                    let [a, b, c] = p.map(|v| v.floor() as i32);
                    if !(1..Y - 1).contains(&b)
                        || w.get(a, b, c) != 0
                        || w.get(a, b + 1, c) != 0
                        || !crate::content::solid(w.get(a, b - 1, c))
                        || w.blocked(p)
                        || w.actor_blocks_player(p)
                    {
                        continue;
                    }
                    w.player[..3].copy_from_slice(&p);
                    if inbound {
                        w.player[3] = 0.;
                        w.player[4] = if kind(w.seed) == 2 { 0.16 } else { -0.16 };
                    }
                    w.dirty = true;
                    return Ok(());
                }
            }
        }
    }
    Err(io::Error::other("gate obstructed"))
}

pub fn fixture(data: &Path, n: &str) -> io::Result<World> {
    let mut l = crate::lobby::Lobby::new(data, 0);
    let mut skins = crate::skin::Catalog::load(data);
    l.row = 1;
    l.confirm(&mut skins, data);
    l.style = 6;
    l.creative = true;
    l.seed = 34567;
    l.row = 4;
    l.confirm(&mut skins, data);
    let (_, mut w) = l.play(data)?;
    let mut note = None;
    assert!(use_on(&mut w, Some([247, 13, 247]), &mut note)
        .unwrap()
        .starts_with("NETHER"));
    w.bag.hotbar = 1;
    for p in ring([256, 14, 247]) {
        use_on(&mut w, Some(p), &mut note).unwrap();
    }
    w.bag.hotbar = 8;
    for x in [263, 265, 264] {
        use_on(&mut w, Some([x, 14, 249]), &mut note).unwrap();
    }
    w.player = match n {
        "nether" => [247.5, 14., 247.5, 0., 0.],
        "end" => [256.5, 14., 247.5, 0., 0.],
        "sift" => [264.5, 14., 247.5, 0., 0.],
        "arch" => [248., 14., 253.5, 0., 0.],
        "well" => [256., 17., 251., 0., -0.67],
        _ => [256.5, 17., 262., 0., -0.25],
    };
    w.sync_bag();
    w.dirty = true;
    Ok(w)
}
pub fn test(d: &Path) -> io::Result<()> {
    fs::create_dir_all(d)?;
    let mut w = fixture(d, "nether")?;
    let mut timer = Transit::default();
    w.creative = false;
    for _ in 0..39 {
        assert_eq!(timer.tick(&w, 0.1), None)
    }
    assert!(timer.tick(&w, 0.11) == Some(1));
    assert_eq!(timer.tick(&w, 5.), None);
    assert!(w.set(246, 14, 247, 0));
    assert_eq!(w.get(247, 14, 247), 0);
    assert!(!ignite(&mut w, [247, 13, 247]));
    w.set(246, 14, 247, 56);
    assert!(ignite(&mut w, [247, 13, 247]));
    gate(&mut w, [232, 13, 235], 2, 116, false);
    assert!(ignite(&mut w, [232, 14, 235]));
    assert_eq!(w.get(232, 15, 236), 116);
    let mut note = None;
    well(&mut w, [256, 14, 247], false);
    w.bag.hotbar = 1;
    w.bag.slots[1] = Stack {
        id: 223,
        count: 12,
        wear: 0,
    };
    let mut positions = ring([256, 14, 247]);
    let last = positions.pop().unwrap();
    for p in positions {
        use_on(&mut w, Some(p), &mut note).unwrap();
    }
    assert_eq!(w.get(256, 14, 247), 0);
    assert_eq!(w.bag.total(223), 1);
    w.set(256, 14, 247, 3);
    use_on(&mut w, Some(last), &mut note);
    assert_eq!(w.bag.total(223), 1);
    w.set(256, 14, 247, 0);
    use_on(&mut w, Some(last), &mut note);
    assert_eq!(w.bag.total(223), 0);
    assert!(pool([256, 14, 247]).iter().all(|&p| cell(&w, p) == 117));
    resonance(&mut w, [263, 13, 247]);
    assert!(strike(&mut w, [264, 14, 249], &mut note)
        .unwrap()
        .starts_with("RESET"));
    for x in [263, 265, 264] {
        strike(&mut w, [x, 14, 249], &mut note).unwrap();
    }
    assert_eq!(w.get(264, 14, 247), 118);
    println!("GATES_FRAMES_BOTH_AXES_TIMING_OBSTRUCTION_12_EYES_CHIMES_PASS");
    for slot in 0..36 {
        assert!(storage::slot_path(d, slot).starts_with(d));
        for prior in 0..slot {
            assert_ne!(storage::slot_path(d, prior), storage::slot_path(d, slot))
        }
    }
    for k in 1..=3 {
        let target = destination(d, 0, k)?;
        assert_eq!(target, 24 + k * 3);
        assert!(realms::target(target, 0).is_none());
        let mut next = storage::switch(d, 0, &mut w, target)?;
        assert_eq!(storage::active(d)?, target);
        assert_eq!(kind(next.seed), k);
        assert_eq!(next.bag, w.bag);
        assert!(!next.blocked([next.player[0], next.player[1], next.player[2]]));
        assert_eq!(next.get(256, 14, 252), [0, 115, 117, 118][k as usize]);
        assert!(next.set(250, 14, 258, 5 + k));
        let p = storage::slot_path(d, target);
        next.save(&p)?;
        drop(next);
        let mut front = crate::lobby::Lobby::new(d, 0);
        front.confirm(&mut crate::skin::Catalog::load(d), d);
        let (where_at, mut re) = front.play(d)?;
        assert_eq!(where_at, target);
        assert_eq!(re.get(250, 14, 258), 5 + k);
        re.player = [256.5, 14., 252.5, 0., 0.];
        if k == 1 {
            let q = re.links[0].2;
            assert_eq!(q[0], 254);
            assert_eq!(q[2], 254);
            re.player = [q[0] as f32 + 0.5, q[1] as f32, q[2] as f32 + 0.5, 0., 0.];
        }
        assert_eq!(Transit::default().tick(&re, 5.), Some(k));
        let back = crate::rift::route(d, target, &re, k)?;
        assert_eq!(back, 0);
        w = storage::switch(d, target, &mut re, back)?;
        assert_eq!(storage::active(d)?, 0);
        assert_eq!(w.get(250, 14, 258), 0);
        assert_eq!(kind(w.seed), 0);
        assert_eq!(Transit::default().tick(&w, 5.), None);
        println!("GATES_SAVE_REOPEN_RETURN {} slot={} PASS", name(k), target);
    }
    assert!(storage::switch(d, 0, &mut w, 28).is_err());
    for k in 1..=3 {
        let other = World::load(&storage::slot_path(d, 24 + 3 * k))?;
        assert_eq!(other.get(250, 14, 258), 5 + k)
    }
    println!("V035_FOUR_GRIDS_INVENTORY_REOPEN_ISOLATION_PASS");
    crate::rift::test(d)?;
    crate::wing::test(d)?;
    Ok(())
}
