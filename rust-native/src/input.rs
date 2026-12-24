use std::{io, path::Path};
#[derive(Debug, Clone)]
pub struct Mapping {
    pub version: i32,
    pub move_x: i32,
    pub move_y: i32,
    pub look_x: i32,
    pub look_y: i32,
    pub jump: i32,
    pub dig: i32,
    pub place: i32,
    pub cycle: i32,
    pub help: i32,
    pub pause: i32,
    pub previous: i32,
    pub next: i32,
    pub invert_y: bool,
}
impl Mapping {
    pub fn load(path: Option<&Path>) -> io::Result<Self> {
        let mut m = Self {
            version: 2,
            move_x: 0,
            move_y: 1,
            look_x: 3,
            look_y: 4,
            jump: 1,
            dig: 3,
            place: 0,
            cycle: 2,
            help: 6,
            pause: 7,
            previous: 4,
            next: 5,
            invert_y: false,
        };
        if let Some(p) = path {
            m.version = 1;
            for line in std::fs::read_to_string(p)?.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let (k, v) = line
                    .split_once('=')
                    .ok_or_else(|| io::Error::other("invalid input.cfg line"))?;
                let n = v
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| io::Error::other("invalid input.cfg number"))?;
                if n < 0 || n > 31 {
                    return Err(io::Error::other("input.cfg index must be0..31"));
                }
                match k.trim() {
                    "mapping_version" => {
                        if n != 1 && n != 2 {
                            return Err(io::Error::other("unsupported mapping_version"));
                        }
                        m.version = n
                    }
                    "move_x" => m.move_x = n,
                    "move_y" => m.move_y = n,
                    "look_x" => m.look_x = n,
                    "look_y" => m.look_y = n,
                    "jump" => m.jump = n,
                    "dig" => m.dig = n,
                    "place" => m.place = n,
                    "cycle" => m.cycle = n,
                    "help" => m.help = n,
                    "pause" => m.pause = n,
                    "previous" => m.previous = n,
                    "next" => m.next = n,
                    "invert_y" => m.invert_y = n != 0,
                    _ => return Err(io::Error::other("unknown input.cfg setting")),
                }
            }
        }
        Ok(m)
    }
    pub fn apply_device_profile(&mut self, name: &str, axes: i32) -> bool {
        // Only migrate the exact old BrickRust layout on a six-axis Trimui device.
        // Explicit v2 custom mappings and four-axis controllers remain untouched.
        if self.version == 1
            && axes >= 6
            && name.to_ascii_lowercase().contains("trimui")
            && self.move_x == 0
            && self.move_y == 1
            && self.look_x == 2
            && self.look_y == 3
        {
            self.look_x = 3;
            self.look_y = 4;
            self.version = 2;
            return true;
        }
        false
    }
}

pub fn emote_from_hat(h: u8) -> Option<usize> {
    if h & 1 != 0 {
        Some(0)
    } else if h & 8 != 0 {
        Some(1)
    } else if h & 2 != 0 {
        Some(2)
    } else if h & 4 != 0 {
        Some(3)
    } else {
        None
    }
}
pub fn emote_contract() {
    assert_eq!(emote_from_hat(0), None);
    for (h, i) in [(1, 0), (8, 1), (2, 2), (4, 3)] {
        assert_eq!(emote_from_hat(h), Some(i));
    }
    println!("BRICKRUST_DPAD_CARDINAL_EMOTE_MAPPING_PASS");
}

// Stock's SDL joystick reports LX, LY, LT, RX, RY, RT. Unpressed triggers are -32768.
// Only use these if they don't overlap explicitly configured sticks.
pub fn xbox_axes(m: &Mapping, axes: i32) -> bool {
    axes >= 6 && [m.move_x, m.move_y, m.look_x, m.look_y] == [0, 1, 3, 4]
}
#[derive(Default)]
pub struct Triggers {
    held: [bool; 2],
    ready: [bool; 2],
}
impl Triggers {
    pub fn read(&mut self, enabled: bool, values: [f32; 2]) -> [bool; 2] {
        for (i, v) in values.into_iter().enumerate() {
            if !enabled {
                self.held[i] = false;
                self.ready[i] = false
            } else if v <= 0.08 {
                self.held[i] = false;
                self.ready[i] = true
            } else if self.ready[i] && v >= 0.32 {
                self.held[i] = true;
            }
        }
        self.held
    }
}
pub fn play_keys(
    keys: &mut [bool; 15],
    triggers: [bool; 2],
    mouse: u32,
    keyboard_mine: bool,
    keyboard_use: bool,
) -> bool {
    let sneak = keys[2];
    keys[14] |= keys[1] && mouse & 1 == 0 && !keyboard_mine;
    keys[1] = triggers[1] || mouse & 1 != 0 || keyboard_mine;
    keys[2] = triggers[0] || mouse & 4 != 0 || keyboard_use;
    sneak && mouse & 4 == 0 && !keyboard_use
}
pub fn controls_test() {
    let mut pad = Triggers::default();
    assert_eq!(pad.read(true, [1., 1.]), [false, false]);
    assert_eq!(pad.read(true, [-1., -1.]), [false, false]);
    assert_eq!(pad.read(true, [1., -1.]), [true, false]);
    assert_eq!(pad.read(true, [0.20, 1.]), [true, true]);
    assert_eq!(pad.read(false, [1., 1.]), [false, false]);
    assert_eq!(pad.read(true, [1., 1.]), [false, false]);
    for i in 0..16 {
        let mut k = [false; 15];
        for n in 0..4 {
            k[n] = i & (1 << n) != 0
        }
        for t in [[false, false], [true, false], [false, true], [true, true]] {
            let mut input = k;
            assert_eq!(play_keys(&mut input, t, 0, false, false), k[2]);
            assert_eq!(
                [input[0], input[1], input[2], input[3], input[14]],
                [k[0], t[1], t[0], k[3], k[1]]
            );
        }
    }
    println!("V034_XBOX_TRIGGERS_64_CHORDS_NEUTRAL_MENU_GUARD_PASS");
}
