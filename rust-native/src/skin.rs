use std::{
    fs,
    io::{self, Write},
    path::Path,
};
pub const BYTES: usize = 64 * 64 * 4;
#[derive(Clone)]
pub struct Skin {
    pub pixels: Vec<u8>,
    pub slim: bool,
}
fn crc(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for n in b {
        c ^= *n as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ if c & 1 != 0 { 0xedb88320 } else { 0 };
        }
    }
    !c
}
impl Skin {
    pub fn load(p: &Path) -> io::Result<Self> {
        if fs::metadata(p)?.len() != 16404 {
            return Err(io::Error::other("skin size"));
        }
        let b = fs::read(p)?;
        if &b[..8] != b"BRKSKN01"
            || b[8..12] != [64, 0, 64, 0]
            || u32::from_le_bytes(b[12..16].try_into().unwrap()) > 1
            || crc(&b[..16400]) != u32::from_le_bytes(b[16400..].try_into().unwrap())
        {
            return Err(io::Error::other("invalid skin"));
        }
        Ok(Self {
            pixels: b[16..16400].to_vec(),
            slim: b[12] == 1,
        })
    }
    pub fn builtin(style: u8) -> Self {
        let mut p = vec![0u8; BYTES];
        let slim = style == 1 || style == 8;
        let colors = match style {
            8 => [[230, 185, 139], [118, 165, 80], [105, 64, 43]],
            1 => [[186, 132, 91], [60, 104, 160], [52, 63, 91]],
            2 => [[170, 116, 76], [66, 112, 78], [74, 66, 51]],
            3 => [[94, 135, 76], [64, 87, 96], [51, 52, 72]],
            4 => [[174, 125, 79], [111, 75, 43], [73, 53, 32]],
            5 => [[206, 187, 162], [224, 220, 202], [94, 76, 57]],
            6 => [[217, 148, 146], [223, 151, 147], [113, 83, 70]],
            7 => [[219, 207, 172], [228, 225, 202], [164, 124, 60]],
            _ => [[188, 133, 93], [166, 112, 57], [56, 70, 88]],
        };
        let mut fill = |u: usize, v: usize, w: usize, h: usize, c: [u8; 3]| {
            for y in v..(v + h).min(64) {
                for x in u..(u + w).min(64) {
                    let i = (y * 64 + x) * 4;
                    for k in 0..3 {
                        p[i + k] =
                            c[k].saturating_sub(if ((x / 4 + y / 4) % 3) == 0 { 8 } else { 0 });
                    }
                    p[i + 3] = 255;
                }
            }
        };
        for (u, v, w, h, c) in [
            (0, 0, 32, 16, colors[0]),
            (16, 16, 24, 16, colors[1]),
            (40, 16, 16, 16, colors[0]),
            (32, 48, 16, 16, colors[0]),
            (0, 16, 16, 16, colors[2]),
            (16, 48, 16, 16, colors[2]),
        ] {
            fill(u, v, w, h, c);
        }
        // Original eyes/frontshirt details, not commercial textures.
        fill(10, 11, 2, 1, [44, 51, 46]);
        fill(14, 11, 2, 1, [44, 51, 46]);
        fill(12, 14, 2, 1, [115, 68, 46]);
        fill(21, 22, 2, 8, [206, 177, 111]);
        if style == 0 {
            fill(32, 0, 32, 8, [107, 70, 39]);
        }
        // Original pixelart: coherent hair/face, collar/sleeves, belt andboot detail.
        let hair = if style == 1 || style == 8 {
            [174, 82, 36]
        } else {
            [87, 54, 31]
        };
        let mut dot = |x: usize, y: usize, c: [u8; 3]| {
            let i = (y * 64 + x) * 4;
            p[i..i + 3].copy_from_slice(&c);
            p[i + 3] = 255;
        };
        if style <= 4 || style == 8 {
            for yy in 0..8 {
                for xx in 0..32 {
                    dot(xx, yy, hair);
                }
            }
            for yy in 8..16 {
                for xx in 0..32 {
                    if yy < 10 || xx < 8 || xx >= 16 {
                        dot(xx, yy, hair);
                    }
                }
            }
            for (x, y) in [(9, 11), (10, 11), (13, 11), (14, 11)] {
                dot(x, y, [238, 231, 205]);
            }
            dot(
                10,
                11,
                if style == 3 {
                    [25, 39, 20]
                } else {
                    [61, 105, 63]
                },
            );
            dot(
                13,
                11,
                if style == 3 {
                    [25, 39, 20]
                } else {
                    [61, 105, 63]
                },
            );
            dot(11, 13, colors[0]);
            dot(12, 13, [142, 93, 61]);
            dot(11, 14, [143, 75, 64]);
            dot(12, 14, [143, 75, 64]);
            for xx in 20..28 {
                dot(xx, 20, colors[0]);
                dot(xx, 30, [47, 59, 37]);
                dot(xx, 31, [47, 59, 37]);
            }
            for yy in 21..26 {
                dot(23, yy, [213, 170, 100]);
            }
            for u in [40, 32] {
                let v = if u == 40 { 16 } else { 48 };
                for yy in v + 4..v + 8 {
                    for xx in u..u + 16 {
                        dot(xx, yy, colors[1]);
                    }
                }
            }
            for (u, v) in [(0, 16), (16, 48)] {
                for yy in v + 12..v + 16 {
                    for xx in u..u + 16 {
                        dot(xx, yy, [44, 39, 37]);
                    }
                }
            }
            // Optionaloutsidehair strands remaintransparent elsewhere.
            for yy in 8..11 {
                for xx in 40..48 {
                    if xx < 42 || yy == 8 {
                        dot(xx, yy, hair);
                    }
                }
            }
        } else {
            for (x, y) in [(9, 11), (10, 11), (13, 11), (14, 11)] {
                dot(x, y, [245, 239, 218]);
            }
            dot(10, 11, [36, 32, 28]);
            dot(13, 11, [36, 32, 28]);
            if style == 6 {
                for yy in 13..15 {
                    for xx in 10..14 {
                        dot(xx, yy, [201, 112, 120]);
                    }
                }
                dot(10, 13, [95, 65, 57]);
                dot(13, 13, [95, 65, 57]);
            }
            if style == 5 {
                for yy in 20..32 {
                    for xx in 16..40 {
                        if (xx / 3 + yy / 3) % 4 == 0 {
                            dot(xx, yy, [199, 196, 180]);
                        }
                    }
                }
            }
            if style == 7 {
                for xx in 11..13 {
                    dot(xx, 13, [226, 164, 43]);
                    dot(xx, 14, [163, 48, 36]);
                }
            }
        }
        if style == 8 {
            for yy in 9..15 {
                dot(14, yy, [190, 102, 39]);
            }
            for yy in 21..28 {
                dot(25, yy, [207, 121, 43]);
                if yy % 2 == 0 {
                    dot(24, yy, [228, 149, 63]);
                }
            }
            for (u, v) in [(0, 16), (16, 48)] {
                for yy in v + 10..v + 13 {
                    for xx in u + 4..u + 8 {
                        dot(xx, yy, [87, 77, 69]);
                    }
                }
            }
        }
        Self { pixels: p, slim }
    }
}
pub struct Catalog {
    pub entries: Vec<(String, Skin)>,
    pub selected: usize,
}
impl Catalog {
    pub fn load(data: &Path) -> Self {
        // The two personal files are resolved by their persistent names, never a list index.
        let mut entries = Vec::new();
        for name in ["BedrockAlex", "BedrockSteve"] {
            for dir in [data.join("skins"), data.join("resources/skins")] {
                let p = dir.join(format!("{}.brskin", name));
                if !p.is_file() {
                    continue;
                }
                match Skin::load(&p) {
                    Ok(s) => {
                        entries.push((name.to_owned(), s));
                        break;
                    }
                    Err(e) => println!("SKIN_FALLBACK {} {}", name, e),
                }
            }
        }
        // The renderer still needs a mesh when the player has not installed either sidecar.
        if entries.is_empty() {
            entries.push(("No skin".into(), Skin::builtin(0)))
        }
        let saved = fs::read_to_string(data.join("skin.txt")).unwrap_or_default();
        let selected = entries
            .iter()
            .position(|(n, _)| n == saved.trim())
            .unwrap_or(0);
        Self { entries, selected }
    }
    pub fn select(&mut self, index: usize, data: &Path) -> io::Result<()> {
        if index >= self.entries.len() || self.entries[index].0 == "No skin" {
            return Err(io::Error::other("skin index"));
        }
        fs::create_dir_all(data)?;
        let tmp = data.join("skin.tmp");
        let mut f = fs::File::create(&tmp)?;
        writeln!(f, "{}", self.entries[index].0)?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, data.join("skin.txt"))?;
        fs::File::open(data)?.sync_all()?;
        self.selected = index;
        Ok(())
    }
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    let d = dir.join("skin-test");
    let skin = Skin::builtin(1);
    let mut b = b"BRKSKN01".to_vec();
    b.extend_from_slice(&[64, 0, 64, 0, 1, 0, 0, 0]);
    b.extend_from_slice(&skin.pixels);
    b.extend_from_slice(&crc(&b).to_le_bytes());
    fs::create_dir_all(d.join("skins"))?;
    let p = d.join("skins/BedrockSteve.brskin");
    let alex = d.join("skins/BedrockAlex.brskin");
    fs::write(&p, &b)?;
    fs::write(&alex, &b)?;
    fs::write(d.join("skins/Extra.brskin"), &b)?;
    fs::write(d.join("skin.txt"), "Forest\n")?;
    let mut c = Catalog::load(&d);
    assert_eq!(
        c.entries
            .iter()
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>(),
        ["BedrockAlex", "BedrockSteve"]
    );
    assert_eq!(c.selected, 0);
    c.select(1, &d)?;
    assert_eq!(Catalog::load(&d).selected, 1);
    assert!(c.entries[1].1.slim);
    assert_eq!(Skin::load(&p)?.pixels, skin.pixels);
    b[19] ^= 1;
    fs::write(&p, &b)?;
    assert!(Skin::load(&p).is_err());
    let c = Catalog::load(&d);
    assert_eq!(c.entries.len(), 1);
    assert_eq!(c.entries[c.selected].0, "BedrockAlex");
    assert_eq!(fs::read(&p)?, b);
    fs::write(alex, &b)?;
    let mut c = Catalog::load(&d);
    assert_eq!(c.entries[c.selected].0, "No skin");
    assert!(c.select(0, &d).is_err());
    assert_eq!(
        fs::read_to_string(d.join("skin.txt"))?.trim(),
        "BedrockSteve"
    );
    println!("V034_SKIN_TWO_ONLY_STALE_SELECTION_NO_FALLBACK_WRITE_PASS");
    println!("BRICKRUST_SKIN_RGBA_SLIM_CRC_FALLBACK_ATOMIC_SELECTION_PASS");
    Ok(())
}
