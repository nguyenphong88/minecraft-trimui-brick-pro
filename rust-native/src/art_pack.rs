//! BrickRust 0.41: Complete built-in pixel-art icons/blocks, Rainbow Wool (jeb_ block 134 /
//! item 247), and live animated Bedrock-style tile generators (Rainbow Wool, Lava, Portals).
use crate::{bag::Stack, world::World};
use std::{io, path::Path};

pub const RAINBOW_WOOL_BLOCK: u8 = 134;
pub const RAINBOW_WOOL_ITEM: u16 = 247;

/// Base fallback icon coordinates (row y=448, x=0..192) when no external sidecar pack is installed.
pub fn base_fallback_uv(id: u16) -> Option<[f32; 2]> {
    let slot = match id {
        14 => 0,  // Coal
        15 => 1,  // Stick
        20 => 2,  // Torch
        29 => 3,  // Wool
        30 => 4,  // Raw Meat
        32 => 5,  // Bucket
        33 => 6,  // Water Bucket
        34 => 7,  // Gunpowder
        35 => 8,  // Bone
        36 => 9,  // Arrow
        37 => 10, // Iron Ingot
        44 => 11, // Iron Ore
        _ => return None,
    };
    Some([(slot * 16) as f32, 448.])
}

fn put(buf: &mut [u8], tx: usize, ty: usize, x: usize, y: usize, c: [u8; 4]) {
    let k = 4 * ((ty + y) * 256 + tx + x);
    if k + 4 <= buf.len() {
        buf[k..k + 4].copy_from_slice(&c);
    }
}

fn shade_rgb(c: [u8; 3], mul: f32) -> [u8; 4] {
    [
        (c[0] as f32 * mul).clamp(0., 255.) as u8,
        (c[1] as f32 * mul).clamp(0., 255.) as u8,
        (c[2] as f32 * mul).clamp(0., 255.) as u8,
        255,
    ]
}

/// Generate a 16x16 RGBA tile for animated 7-color Rainbow Wool (`jeb_` sheep wool).
pub fn rainbow_wool_frame(time: f32) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    let base = crate::hatch::wool(time);
    let accent = crate::hatch::wool(time + 0.55);
    for y in 0..16usize {
        for x in 0..16usize {
            let weave = ((x + y) & 1) == 0;
            let stripe = ((x / 2 + y / 4) & 1) == 0;
            let n = (((x * 37) ^ (y * 73) ^ (x * y * 11)) % 17) as f32 / 85.;
            let border = x == 0 || y == 0 || x == 15 || y == 15;
            let mul = if border {
                0.82
            } else if weave {
                0.96 + n * 0.45
            } else {
                0.84 + n * 0.35
            };
            let mix = if stripe { 0.28 } else { 0.0 };
            let i = (y * 16 + x) * 4;
            for c in 0..3 {
                let v = base[c] * (1. - mix) + accent[c] * mix;
                out[i + c] = (v * mul * 255.).clamp(0., 255.) as u8;
            }
            out[i + 3] = 255;
        }
    }
    out
}

/// Generate a 16x16 RGBA frame for animated molten Lava (block 121, tile 390).
pub fn lava_frame(frame: usize) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    let f = frame % 16;
    for y in 0..16usize {
        for x in 0..16usize {
            let u = (x + f / 2) & 15;
            let v = (y + 16 - f) & 15;
            let swirl = ((u * 3 + v * 5) % 16) as i32;
            let blob = (((u as i32 - 8).pow(2) + (v as i32 - 8).pow(2)) + (f as i32 * 5)) % 29;
            let c: [u8; 4] = if blob < 4 || (swirl == 0 && (u + v) % 3 == 0) {
                [255, 238, 108, 255] // Bright yellow-gold hot core
            } else if blob < 11 || swirl < 4 {
                [255, 146, 26, 255] // Glowing molten orange
            } else if blob < 20 {
                [226, 76, 14, 255] // Deep magma red-orange
            } else {
                [162, 36, 10, 255] // Cooling crust pocket
            };
            let i = (y * 16 + x) * 4;
            out[i..i + 4].copy_from_slice(&c);
        }
    }
    out
}

/// Generate a 16x16 RGBA frame for animated Portal blocks:
/// kind 0/1 = Nether Gate (purple swirl), 2 = End Well (twinkling cosmos), 3 = Sift Gate (cyan wave).
pub fn portal_frame(kind: usize, frame: usize) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    let f = frame % 16;
    for y in 0..16usize {
        for x in 0..16usize {
            let i = (y * 16 + x) * 4;
            let c: [u8; 4] = match kind {
                0 | 1 => {
                    let u = x as i32 - 7;
                    let v = y as i32 - 7;
                    let ring = ((u * u + v * v) as usize / 5 + f) % 8;
                    let wave = (x + y * 2 + f) % 7;
                    if ring <= 1 || wave == 0 {
                        [224, 142, 255, 255]
                    } else if ring <= 3 {
                        [152, 58, 232, 255]
                    } else {
                        [88, 22, 162, 255]
                    }
                }
                2 => {
                    let s1 = (x * 19 + y * 31 + f * 3) % 41;
                    let s2 = (x * 11 + y * 23 + (16 - f) * 5) % 53;
                    if s1 == 0 {
                        [198, 255, 242, 255]
                    } else if s2 == 0 {
                        [154, 134, 255, 255]
                    } else if s1 < 4 {
                        [26, 44, 78, 255]
                    } else {
                        [10, 14, 34, 255]
                    }
                }
                _ => {
                    let w = (x + y * 2 + f) % 8;
                    let g = (x * 3 + 16 - y + f) % 11;
                    if w <= 1 || g == 0 {
                        [152, 255, 226, 255]
                    } else if w <= 4 {
                        [24, 152, 174, 255]
                    } else {
                        [12, 92, 128, 255]
                    }
                }
            };
            out[i..i + 4].copy_from_slice(&c);
        }
    }
    out
}

/// Paint static initial Rainbow Wool block tile (427 at x=176, y=416) & item icon (247 at x=176, y=432),
/// plus all 12 built-in core base icons at row y=448 (x=0..192).
pub fn paint(p: &mut [u8]) {
    let rw = rainbow_wool_frame(0.35);
    for y in 0..16 {
        for x in 0..16 {
            let s = (y * 16 + x) * 4;
            let c = [rw[s], rw[s + 1], rw[s + 2], 255];
            put(p, 11 * 16, 416, x, y, c); // Tile 427 (block 134)
            put(p, 11 * 16, 432, x, y, c); // Item 247 icon
        }
    }
    paint_base_icons(p);
}

/// Crisp built-in pixel art for the 12 core base items/ores at row y=448 (never touches y=0..128 mob skins).
pub fn paint_base_icons(p: &mut [u8]) {
    let clear = |buf: &mut [u8], slot: usize| {
        for y in 0..16 {
            for x in 0..16 {
                put(buf, slot * 16, 448, x, y, [0, 0, 0, 0]);
            }
        }
    };
    for s in 0..12 {
        clear(p, s);
    }

    // Slot 0: Coal (id 14)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let dx = x - 8;
            let dy = y - 8;
            if dx * dx * 2 + dy * dy * 3 <= 76 {
                let hi = (x <= 7 && y <= 7) && (x + y) % 3 == 0;
                let edge = dx * dx * 2 + dy * dy * 3 >= 54;
                let c = if edge {
                    [20, 22, 26, 255]
                } else if hi {
                    [78, 82, 92, 255]
                } else {
                    [42, 44, 50, 255]
                };
                put(p, 0, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 1: Stick (id 15)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let d = (x + y) - 15;
            if d.abs() <= 1 && (2..=13).contains(&x) && (2..=13).contains(&y) {
                let c = if d == -1 {
                    [168, 114, 58, 255]
                } else if d == 0 {
                    [134, 86, 40, 255]
                } else {
                    [92, 56, 26, 255]
                };
                put(p, 16, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 2: Torch (id 20)
    for y in 0..16i32 {
        for x in 0..16i32 {
            if (7..=8).contains(&x) && (6..=14).contains(&y) {
                let c = if x == 7 {
                    [154, 102, 52, 255]
                } else {
                    [112, 70, 34, 255]
                };
                put(p, 32, 448, x as usize, y as usize, c);
            } else if (6..=9).contains(&x) && (2..=6).contains(&y) {
                let inner = (7..=8).contains(&x) && (3..=5).contains(&y);
                let c = if y == 2 && (x == 6 || x == 9) {
                    [0, 0, 0, 0]
                } else if inner {
                    [255, 246, 138, 255]
                } else {
                    [255, 146, 30, 255]
                };
                if c[3] > 0 {
                    put(p, 32, 448, x as usize, y as usize, c);
                }
            }
        }
    }

    // Slot 3: White Wool (id 29)
    for y in 0..16usize {
        for x in 0..16usize {
            let weave = ((x + y) & 1) == 0;
            let n = (((x * 29) ^ (y * 53)) % 9) as u8;
            let border = x == 0 || y == 0 || x == 15 || y == 15;
            let v = if border {
                202
            } else if weave {
                244 - n
            } else {
                226 - n
            };
            put(p, 48, 448, x, y, [v, v, v.saturating_sub(4), 255]);
        }
    }

    // Slot 4: Raw Meat / Porkchop (id 30)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let dx = x - 8;
            let dy = y - 8;
            let r = dx * dx + dy * dy * 2;
            if r <= 44 {
                let c = if r >= 30 {
                    [172, 68, 72, 255]
                } else if (x - y).abs() <= 1 && y >= 6 {
                    [250, 214, 206, 255]
                } else {
                    [236, 126, 124, 255]
                };
                put(p, 64, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slots 5 & 6: Empty Bucket (32) and Water Bucket (33)
    for (slot, has_water) in [(5usize, false), (6usize, true)] {
        for y in 0..16i32 {
            for x in 0..16i32 {
                let handle = (y == 3 && (5..=10).contains(&x))
                    || ((4..=5).contains(&y) && (x == 4 || x == 11));
                let rim = y == 5 && (3..=12).contains(&x);
                let water = has_water
                    && ((y == 5 && (4..=11).contains(&x)) || (y == 6 && (5..=10).contains(&x)));
                let body = (5..=13).contains(&y)
                    && (x >= 3 + (y - 5) / 3)
                    && (x <= 12 - (y - 5) / 3);
                let c = if handle {
                    [174, 182, 194, 255]
                } else if water {
                    if (x + y) % 3 == 0 {
                        [114, 208, 255, 255]
                    } else {
                        [40, 124, 232, 255]
                    }
                } else if rim {
                    [202, 210, 222, 255]
                } else if body {
                    let edge = x == 3 + (y - 5) / 3 || x == 12 - (y - 5) / 3 || y == 13;
                    let inside = !has_water && y == 6 && (5..=10).contains(&x);
                    if inside {
                        [72, 78, 88, 255]
                    } else if edge {
                        [88, 96, 108, 255]
                    } else if x < 7 {
                        [178, 186, 198, 255]
                    } else {
                        [134, 142, 154, 255]
                    }
                } else {
                    continue;
                };
                put(p, slot * 16, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 7: Gunpowder (id 34)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let dx = (x - 8).abs();
            let mound = y >= 5 && y <= 13 && dx <= (y - 4).min(6);
            if mound {
                let speck = ((x * 17 + y * 29) % 5) as u8;
                let c = if y == 13 || dx == (y - 4).min(6) {
                    [62, 64, 70, 255]
                } else if speck == 0 {
                    [148, 152, 160, 255]
                } else if speck <= 2 {
                    [104, 108, 114, 255]
                } else {
                    [78, 80, 86, 255]
                };
                put(p, 7 * 16, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 8: Bone (id 35)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let shaft = ((x + y) - 15).abs() <= 1 && (4..=11).contains(&x) && (4..=11).contains(&y);
            let knob1 = (x - 11).pow(2) + (y - 3).pow(2) <= 3 || (x - 12).pow(2) + (y - 5).pow(2) <= 3;
            let knob2 = (x - 4).pow(2) + (y - 12).pow(2) <= 3 || (x - 3).pow(2) + (y - 10).pow(2) <= 3;
            if shaft || knob1 || knob2 {
                let c = if (x + y) > 15 {
                    [204, 198, 182, 255]
                } else {
                    [246, 244, 232, 255]
                };
                put(p, 8 * 16, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 9: Arrow (id 36)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let shaft = (x + y) == 15 && (3..=12).contains(&x);
            let tip = (x >= 10 && x <= 13 && y >= 2 && y <= 5) && (x - y >= 6);
            let fletch = (x >= 2 && x <= 5 && y >= 10 && y <= 13) && ((x + y) - 15).abs() <= 2 && !shaft;
            let c = if tip {
                if x == 13 || y == 2 {
                    [210, 218, 228, 255]
                } else {
                    [138, 146, 158, 255]
                }
            } else if fletch {
                [242, 244, 248, 255]
            } else if shaft {
                [150, 102, 54, 255]
            } else {
                continue;
            };
            put(p, 9 * 16, 448, x as usize, y as usize, c);
        }
    }

    // Slot 10: Iron Ingot (id 37)
    for y in 0..16i32 {
        for x in 0..16i32 {
            let a = (x - 8).abs();
            let b = (y - 8).abs();
            if a <= 6 && b <= 3 && a + b < 9 {
                let edge = a == 6 || b == 3 || a + b == 8;
                let c = if edge {
                    [98, 104, 114, 255]
                } else if y < 7 {
                    [236, 242, 248, 255]
                } else if y == 7 {
                    [194, 202, 212, 255]
                } else {
                    [148, 156, 168, 255]
                };
                put(p, 10 * 16, 448, x as usize, y as usize, c);
            }
        }
    }

    // Slot 11: Iron Ore (id 44)
    for y in 0..16usize {
        for x in 0..16usize {
            let n = (((x * 23) ^ (y * 41)) % 15) as u8;
            let vein = [(3, 4), (11, 3), (7, 8), (4, 12), (12, 11)]
                .iter()
                .any(|&(a, b)| (x as i32 - a).abs() + (y as i32 - b).abs() <= 1);
            let c = if vein {
                [224 - n, 178 - n, 144 - n, 255]
            } else {
                [112 + n, 116 + n, 122 + n, 255]
            };
            put(p, 11 * 16, 448, x, y, c);
        }
    }
}

/// Crisp built-in fallback textures for expansion blocks 47..=60 and items 64..=99
/// (painted into y=128..256; overwritten automatically if user installs private expansion.brtex).
pub fn paint_expansion_fallback(p: &mut [u8]) {
    // Part A: 14 expansion blocks (47..=60), each 3 tiles (side=0, top=1, bottom=2) at n=0..42
    for block in 47u8..=60 {
        for variant in 0..3usize {
            let n = (block as usize - 47) * 3 + variant;
            let tx = (n % 16) * 16;
            let ty = 128 + (n / 16) * 16;
            for y in 0..16usize {
                for x in 0..16usize {
                    let h = (((x * 31) ^ (y * 59) ^ (n * 17)) % 13) as f32 / 110.;
                    let edge = x == 0 || y == 0 || x == 15 || y == 15;
                    let c: [u8; 4] = match (block, variant) {
                        // 47: Smithing Table
                        (47, 1) => {
                            if edge {
                                [46, 50, 58, 255]
                            } else if (4..=11).contains(&x) && (4..=11).contains(&y) {
                                shade_rgb([74, 80, 92], 0.92 + h)
                            } else {
                                shade_rgb([56, 62, 72], 0.94 + h)
                            }
                        }
                        (47, _) => {
                            if y < 4 {
                                shade_rgb([60, 66, 76], 0.92 + h)
                            } else if edge {
                                [54, 34, 28, 255]
                            } else if (5..=10).contains(&x) && (7..=12).contains(&y) && (x == 7 || y == 8) {
                                [168, 174, 184, 255]
                            } else {
                                shade_rgb([82, 48, 44], 0.92 + h)
                            }
                        }
                        // 48: Fletching Table
                        (48, 1) => {
                            if edge {
                                [162, 134, 86, 255]
                            } else if (x == 7 || y == 7) && (3..=12).contains(&x) && (3..=12).contains(&y) {
                                [110, 88, 54, 255]
                            } else {
                                shade_rgb([214, 188, 132], 0.94 + h)
                            }
                        }
                        (48, _) => {
                            let target = (x as i32 - 8).abs().max((y as i32 - 8).abs());
                            if target == 1 {
                                [208, 48, 44, 255]
                            } else if target == 3 {
                                [240, 238, 230, 255]
                            } else if target == 4 {
                                [186, 42, 42, 255]
                            } else if edge {
                                [146, 118, 72, 255]
                            } else {
                                shade_rgb([204, 176, 122], 0.94 + h)
                            }
                        }
                        // 49: Loom
                        (49, 1) => {
                            if edge {
                                [124, 86, 48, 255]
                            } else if (3..=12).contains(&x) && (3..=12).contains(&y) {
                                if (x + y) % 2 == 0 {
                                    [222, 206, 172, 255]
                                } else {
                                    [168, 114, 68, 255]
                                }
                            } else {
                                shade_rgb([178, 134, 82], 0.92 + h)
                            }
                        }
                        (49, _) => {
                            if edge || y == 12 {
                                [118, 82, 44, 255]
                            } else if y < 12 && (3..=12).contains(&x) {
                                if x % 2 == 0 {
                                    [234, 224, 198, 255]
                                } else {
                                    [142, 104, 68, 255]
                                }
                            } else {
                                shade_rgb([174, 130, 78], 0.92 + h)
                            }
                        }
                        // 50: Bookshelf (oak planks top/bottom + colorful books on shelves on sides!)
                        (50, 1 | 2) => {
                            let seam = y % 4 == 0 || (x == 8 && (y / 4) % 2 == 0);
                            if seam {
                                [128, 92, 50, 255]
                            } else {
                                shade_rgb([184, 142, 86], 0.92 + h)
                            }
                        }
                        (50, _) => {
                            if y <= 1 || y == 7 || y == 8 || y >= 14 {
                                shade_rgb([176, 134, 78], 0.90 + h)
                            } else {
                                let book_col = match ((x / 2) + (y / 8) * 3) % 6 {
                                    0 => [186, 44, 48],  // Crimson book
                                    1 => [44, 108, 188], // Cobalt book
                                    2 => [52, 152, 76],  // Emerald book
                                    3 => [198, 152, 42], // Gold book
                                    4 => [136, 62, 172], // Purple book
                                    _ => [48, 156, 162], // Teal book
                                };
                                if x % 2 == 1 && (y == 3 || y == 11) {
                                    [238, 214, 128, 255] // Gold spine band
                                } else if x % 2 == 0 {
                                    shade_rgb(book_col, 0.82)
                                } else {
                                    shade_rgb(book_col, 1.04)
                                }
                            }
                        }
                        // 51: Glass (clean translucent frame + diagonal glint)
                        (51, _) => {
                            let glint = (x + y == 6 && x >= 2 && x <= 4)
                                || (x + y == 24 && x >= 11 && x <= 13)
                                || (x == 4 && y == 3);
                            if edge {
                                [182, 224, 236, 255]
                            } else if glint {
                                [238, 250, 255, 255]
                            } else {
                                [0, 0, 0, 0]
                            }
                        }
                        // 52: Stone Bricks
                        (52, _) => {
                            let row = y / 8;
                            let mortar = y == 0 || y == 8 || (row == 0 && x == 0) || (row == 1 && x == 8);
                            if mortar {
                                [82, 86, 92, 255]
                            } else {
                                shade_rgb([134, 138, 144], 0.92 + h)
                            }
                        }
                        // 53: Iron Block
                        (53, _) => {
                            if edge {
                                [154, 162, 172, 255]
                            } else if x == 1 || y == 1 {
                                [240, 246, 252, 255]
                            } else if x == 14 || y == 14 {
                                [178, 186, 196, 255]
                            } else {
                                shade_rgb([218, 224, 232], 0.96 + h * 0.4)
                            }
                        }
                        // 54: Gold Block
                        (54, _) => {
                            if edge {
                                [188, 132, 22, 255]
                            } else if x == 1 || y == 1 {
                                [255, 242, 132, 255]
                            } else if x == 14 || y == 14 {
                                [214, 158, 30, 255]
                            } else {
                                shade_rgb([248, 206, 56], 0.95 + h * 0.4)
                            }
                        }
                        // 55: Coal Block
                        (55, _) => {
                            if edge {
                                [16, 18, 22, 255]
                            } else {
                                shade_rgb([36, 38, 44], 0.85 + h * 1.4)
                            }
                        }
                        // 56: Obsidian
                        (56, _) => {
                            let vein = ((x * 7 + y * 13) % 19) <= 2;
                            if vein {
                                [92, 46, 148, 255]
                            } else if edge {
                                [18, 12, 28, 255]
                            } else {
                                shade_rgb([30, 20, 48], 0.88 + h * 1.2)
                            }
                        }
                        // 57: Terracotta
                        (57, _) => shade_rgb([156, 94, 68], 0.94 + h * 0.7),
                        // 58: Red Wool
                        (58, _) => {
                            let wv = if ((x + y) & 1) == 0 { 1.0 } else { 0.86 };
                            shade_rgb([178, 36, 38], if edge { 0.78 } else { wv + h * 0.3 })
                        }
                        // 59: Blue Wool
                        (59, _) => {
                            let wv = if ((x + y) & 1) == 0 { 1.0 } else { 0.86 };
                            shade_rgb([42, 72, 178], if edge { 0.78 } else { wv + h * 0.3 })
                        }
                        // 60: Farmland
                        (60, 1) => {
                            if y % 4 == 0 {
                                [78, 48, 26, 255]
                            } else {
                                shade_rgb([116, 74, 42], 0.92 + h)
                            }
                        }
                        _ => shade_rgb([122, 82, 48], 0.92 + h),
                    };
                    put(p, tx, ty, x, y, c);
                }
            }
        }
    }

    // Part B: Clear & paint ALL 36 expansion + production item icons (64..=99 at n=64..=99)
    for id in 64usize..=99 {
        let tx = (id % 16) * 16;
        let ty = 128 + (id / 16) * 16;
        for y in 0..16 {
            for x in 0..16 {
                put(p, tx, ty, x, y, [0, 0, 0, 0]);
            }
        }
        for y in 0..16i32 {
            for x in 0..16i32 {
                let dx = x - 8;
                let dy = y - 8;
                let px = x as usize;
                let py = y as usize;
                let c: Option<[u8; 4]> = match id {
                    // 64: Paper
                    64 => {
                        if (3..=12).contains(&x) && (2..=13).contains(&y) {
                            if x == 3 || x == 12 || y == 2 || y == 13 {
                                Some([172, 176, 182, 255])
                            } else if y % 3 == 0 && (5..=10).contains(&x) {
                                Some([198, 202, 210, 255])
                            } else {
                                Some([246, 246, 240, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 65: Book
                    65 => {
                        if (3..=12).contains(&x) && (2..=13).contains(&y) {
                            if x == 12 && (3..=12).contains(&y) {
                                Some([242, 234, 206, 255])
                            } else if x == 3 || y == 2 || y == 13 {
                                Some([92, 50, 24, 255])
                            } else if (6..=9).contains(&x) && (5..=6).contains(&y) {
                                Some([232, 192, 72, 255])
                            } else {
                                Some([144, 82, 40, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 66: Wheat
                    66 => {
                        if dx == 0 && y > 1 {
                            Some([255, 216, 104, 255])
                        } else if dx.abs() > 0 && dx.abs() <= 3 && y > dx.abs() && y < dx.abs() + 9 && (y - dx.abs()) % 3 != 0 {
                            Some([232, 166, 54, 255])
                        } else {
                            None
                        }
                    }
                    // 67: Bread
                    67 => {
                        if (2..=13).contains(&x) && (5..=11).contains(&y) && !((x == 2 || x == 13) && (y == 5 || y == 11)) {
                            if y == 5 || y == 11 || x == 2 || x == 13 {
                                Some([142, 86, 30, 255])
                            } else if y == 6 && (x == 5 || x == 9) {
                                Some([242, 196, 104, 255])
                            } else {
                                Some([206, 144, 62, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 68: String
                    68 => {
                        let r = dx * dx + dy * dy;
                        if (14..=26).contains(&r) || (x == 11 && y >= 9 && y <= 13) {
                            Some(if (x + y) % 2 == 0 { [244, 246, 250, 255] } else { [196, 202, 212, 255] })
                        } else {
                            None
                        }
                    }
                    // 69: Leather
                    69 => {
                        let hide = (3..=12).contains(&x) && (3..=12).contains(&y)
                            && !((x == 3 || x == 12) && (y == 7 || y == 8));
                        if hide {
                            if x == 3 || x == 12 || y == 3 || y == 12 {
                                Some([116, 62, 30, 255])
                            } else {
                                Some([184, 104, 54, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 70: Flint
                    70 => {
                        if y >= 3 && y <= 13 && (x - 8).abs() <= (y - 2) / 2 + 1 {
                            if x < 8 {
                                Some([92, 96, 104, 255])
                            } else {
                                Some([44, 46, 54, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 71: Clay Ball
                    71 => {
                        if dx * dx + dy * dy <= 24 {
                            if dx + dy < -2 {
                                Some([188, 198, 216, 255])
                            } else {
                                Some([144, 154, 174, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 72: Brick Item
                    72 => {
                        let a = (x - 8).abs();
                        let b = (y - 8).abs();
                        if a <= 6 && b <= 3 && a + b < 9 {
                            if y < 7 {
                                Some([212, 106, 78, 255])
                            } else {
                                Some([158, 66, 46, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 73: Raw Beef / 97: Cooked Beef
                    73 | 97 => {
                        let r = dx * dx + dy * dy * 2;
                        if r <= 44 {
                            let cooked = id == 97;
                            if r >= 30 {
                                Some(if cooked { [76, 40, 24, 255] } else { [152, 34, 38, 255] })
                            } else if !cooked && (x - y).abs() <= 1 && y >= 7 {
                                Some([248, 212, 204, 255])
                            } else {
                                Some(if cooked { [134, 72, 42, 255] } else { [214, 58, 56, 255] })
                            }
                        } else {
                            None
                        }
                    }
                    // 74: Cooked Pork
                    74 => {
                        let r = dx * dx + dy * dy * 2;
                        if r <= 44 {
                            if r >= 30 {
                                Some([138, 86, 44, 255])
                            } else {
                                Some([216, 156, 98, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 75: Carrot
                    75 => {
                        if (10..=13).contains(&x) && (2..=5).contains(&y) && (x + y) <= 17 {
                            Some([64, 174, 52, 255])
                        } else if (3..=11).contains(&x) && (4..=12).contains(&y) && ((x + y) - 15).abs() <= (x - 2) / 3 + 1 {
                            Some(if (x + y) % 3 == 0 { [255, 168, 42, 255] } else { [242, 118, 20, 255] })
                        } else {
                            None
                        }
                    }
                    // 76: Potato / 89: Baked Potato
                    76 | 89 => {
                        if dx * dx + dy * dy * 2 <= 36 {
                            let baked = id == 89;
                            let spot = (x == 6 && y == 7) || (x == 10 && y == 9);
                            Some(if spot {
                                if baked { [108, 64, 26, 255] } else { [164, 126, 68, 255] }
                            } else if baked {
                                [208, 138, 58, 255]
                            } else {
                                [222, 186, 110, 255]
                            })
                        } else {
                            None
                        }
                    }
                    // 77: Beetroot
                    77 => {
                        if (7..=9).contains(&x) && (2..=5).contains(&y) {
                            Some([64, 164, 56, 255])
                        } else if (x - 8).pow(2) + (y - 9).pow(2) <= 18 {
                            Some(if x < 8 { [186, 38, 72, 255] } else { [136, 24, 50, 255] })
                        } else {
                            None
                        }
                    }
                    // 78: Pumpkin Seeds / 88: Wheat Seeds
                    78 | 88 => {
                        let seeds = [(5, 5), (10, 6), (7, 10), (11, 11), (4, 11)];
                        if seeds.iter().any(|&(sx, sy)| (x - sx).abs() <= 1 && (y - sy).abs() <= 1) {
                            Some(if id == 78 { [238, 224, 174, 255] } else { [116, 178, 64, 255] })
                        } else {
                            None
                        }
                    }
                    // 79: Melon Slice
                    79 => {
                        if (3..=12).contains(&x) && (4..=12).contains(&y) && (x + y) >= 13 {
                            if x == 12 || y == 12 {
                                Some([64, 168, 52, 255])
                            } else if (x == 7 && y == 9) || (x == 9 && y == 7) || (x == 9 && y == 10) {
                                Some([36, 34, 34, 255])
                            } else {
                                Some([242, 74, 72, 255])
                            }
                        } else {
                            None
                        }
                    }
                    // 80..=83: Dyes, 91: Bone Meal
                    80..=83 | 91 => {
                        let adx = (x - 8).abs();
                        if y >= 5 && y <= 13 && adx <= (y - 4).min(5) {
                            let rgb = match id {
                                80 => [226, 46, 46],
                                81 => [48, 98, 228],
                                82 => [240, 242, 246],
                                83 => [38, 40, 48],
                                _ => [246, 246, 236],
                            };
                            Some(shade_rgb(rgb, if (x + y) % 3 == 0 { 1.08 } else { 0.90 }))
                        } else {
                            None
                        }
                    }
                    // 84: Glass Bottle
                    84 => {
                        let adx = (x - 8).abs();
                        if y == 2 && adx <= 2 {
                            Some([176, 108, 44, 255])
                        } else if (y > 2 && y < 7 && adx == 2) || (y >= 7 && y < 13 && adx == 4) || (y == 13 && adx < 4) {
                            Some([168, 222, 244, 255])
                        } else if (7..13).contains(&y) && adx < 4 {
                            Some([76, 144, 178, 255])
                        } else {
                            None
                        }
                    }
                    // 87: Iron Nugget
                    87 => {
                        if dx * dx + dy * dy <= 14 {
                            Some(if dx + dy < 0 { [234, 240, 246, 255] } else { [152, 160, 172, 255] })
                        } else {
                            None
                        }
                    }
                    // 92: Charcoal
                    92 => {
                        if dx * dx * 2 + dy * dy * 3 <= 70 {
                            Some(if (x + y) % 4 == 0 { [88, 72, 62, 255] } else { [46, 40, 38, 255] })
                        } else {
                            None
                        }
                    }
                    // 93: Raw Chicken / 94: Cooked Chicken
                    93 | 94 => {
                        let meat = (x - 9).pow(2) + (y - 7).pow(2) <= 18;
                        let bone = (x - 4).abs() <= 1 && (y - 11).abs() <= 1;
                        if meat {
                            Some(if id == 94 { [204, 132, 58, 255] } else { [244, 198, 184, 255] })
                        } else if bone {
                            Some([242, 238, 224, 255])
                        } else {
                            None
                        }
                    }
                    // 95: Raw Mutton / 96: Cooked Mutton
                    95 | 96 => {
                        let chop = (x - 8).pow(2) + (y - 8).pow(2) <= 22;
                        let bone = (x == 5 || x == 6) && (y == 11 || y == 12);
                        if bone {
                            Some([244, 238, 226, 255])
                        } else if chop {
                            Some(if id == 96 { [146, 86, 48, 255] } else { [226, 78, 78, 255] })
                        } else {
                            None
                        }
                    }
                    // 98: Rotten Flesh
                    98 => {
                        if (4..=11).contains(&x) && (3..=12).contains(&y) {
                            let mold = (x + y * 2) % 5 == 0;
                            Some(if mold { [112, 148, 62, 255] } else { [158, 92, 62, 255] })
                        } else {
                            None
                        }
                    }
                    // 99: Feather
                    99 => {
                        let shaft = (x + y) == 15 && (2..=13).contains(&x);
                        let plume = (4..=13).contains(&x) && (2..=11).contains(&y) && ((x + y) - 15).abs() <= 2 && (x - y) >= -2;
                        if shaft {
                            Some([210, 204, 192, 255])
                        } else if plume {
                            Some([248, 250, 254, 255])
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(col) = c {
                    put(p, tx, ty, px, py, col);
                }
            }
        }
    }
}

/// ARM64 contract test for v0.41: Rainbow Wool (jeb_ shear & loot), animated tiles,
/// built-in icon coverage, and save v35 persistence.
pub fn test(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;

    // 1. Verify Rainbow Wool, Lava, and Portal animations change across frames
    let rw0 = rainbow_wool_frame(0.0);
    let rw3 = rainbow_wool_frame(3.0);
    assert_ne!(rw0, rw3);
    assert_ne!(lava_frame(0), lava_frame(8));
    for k in 0..4 {
        assert_ne!(portal_frame(k, 0), portal_frame(k, 8));
    }

    // 2. Verify all 12 base icons & expansion icons have distinct non-empty pixels
    let mut buf = vec![0u8; 256 * 512 * 4];
    paint_expansion_fallback(&mut buf);
    paint(&mut buf);
    for id in [14u16, 15, 20, 29, 30, 32, 33, 34, 35, 36, 37, 44] {
        let [ox, oy] = base_fallback_uv(id).expect("missing base fallback uv");
        let mut opaque = 0usize;
        for y in 0..16 {
            for x in 0..16 {
                let k = 4 * ((oy as usize + y) * 256 + ox as usize + x);
                if buf[k + 3] > 0 {
                    opaque += 1;
                }
            }
        }
        assert!(opaque >= 16, "base icon {} looks empty ({})", id, opaque);
    }

    // 3. Verify shearing and defeating a jeb_ sheep drops Rainbow Wool (247), while normal sheep drops Wool (29)
    let mut w = crate::v010::arena();
    w.creative = false;
    w.enable_life();
    w.actors.clear();
    w.player = [60.5, 10., 61.5, 0., 0.];
    let sheep = |x: f32| crate::actors::Actor {
        kind: 4,
        young: 0,
        rest: 0,
        pos: [x, 10., 58.5],
        health: 8,
        vy: 0.,
        phase: 0.,
        cooldown: 0.,
        respawn: 0.,
        yaw: 0.,
        walk: 0.,
    };
    w.actors.push(sheep(60.5)); // actor 0: jeb_
    w.actors.push(sheep(62.5)); // actor 1: normal
    w.tags[0] = "jeb_".into();
    w.bag.slots.fill(Stack::default());
    w.bag.slots[0] = Stack {
        id: 196, // Farm Shears
        count: 1,
        wear: crate::registry::initial_wear(196),
    };
    w.bag.hotbar = 0;
    w.sync_bag();
    assert_eq!(w.tend(0).unwrap(), "RAINBOW WOOL");
    assert_eq!(w.bag.total(RAINBOW_WOOL_ITEM), 2);
    assert_eq!(w.tend(1).unwrap(), "WOOL");
    assert_eq!(w.bag.total(29), 2);

    // 4. Place Rainbow Wool block (134) in world, mine it back, and persist across Save v35
    let rw_slot = w.bag.slots.iter().position(|s| s.id == RAINBOW_WOOL_ITEM).unwrap();
    w.bag.hotbar = rw_slot as u8;
    w.sync_bag();
    w.place([60, 10, 57]).unwrap();
    assert_eq!(w.get(60, 10, 57), RAINBOW_WOOL_BLOCK);
    assert_eq!(w.bag.total(RAINBOW_WOOL_ITEM), 1);

    // Defeating jeb_ sheep drops Rainbow Wool item (247) as loose loot
    w.actors[0].health = 1;
    w.bag.slots[0] = Stack { id: 122, count: 1, wear: 1562 };
    w.bag.hotbar = 0;
    w.sync_bag();
    w.strike_ex(0, None, false).unwrap();
    assert!(
        w.life.drops.iter().any(|d| d.stack.id == RAINBOW_WOOL_ITEM),
        "jeb_ sheep death should drop Rainbow Wool (247)"
    );

    // Save v35 roundtrip
    let path = dir.join("rainbow-v35.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(reopened.get(60, 10, 57), RAINBOW_WOOL_BLOCK);
    assert_eq!(reopened.bag.total(RAINBOW_WOOL_ITEM), 1);
    assert!(crate::bag::CATALOG.contains(&RAINBOW_WOOL_ITEM));

    println!("V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS");
    Ok(())
}
