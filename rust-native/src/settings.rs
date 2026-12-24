use std::{
    fs,
    io::{self, Write},
    path::Path,
};
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub third_person: bool,
    pub front_camera: bool,
    pub view: u8,
    pub volume: u8,
    pub ambience: bool,
    pub music: bool,
    pub rain: bool,
    pub weather_mode: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            third_person: false,
            front_camera: false,
            view: 3,
            volume: 50,
            ambience: true,
            music: true,
            rain: false,
            weather_mode: 0,
        }
    }
}
impl Settings {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let p = dir.join("settings.cfg");
        if !p.exists() {
            return Ok(Self::default());
        }
        let s = fs::read_to_string(p)?;
        let mut out = Self::default();
        for l in s.lines() {
            let Some((k, v)) = l.split_once('=') else {
                continue;
            };
            let n: u8 = v
                .trim()
                .parse()
                .map_err(|_| io::Error::other("invalid settings; file preserved"))?;
            match k.trim() {
                "view" if [2, 3, 5, 8].contains(&n) => out.view = n,
                "volume" if n <= 100 => out.volume = n,
                "ambience" if n <= 1 => out.ambience = n == 1,
                "music" if n <= 1 => out.music = n == 1,
                "weather_mode" if n <= 2 => out.weather_mode = n,
                "rain" if n <= 1 => out.rain = n == 1,
                "third_person" if n <= 1 => out.third_person = n == 1,
                "front_camera" if n <= 1 => out.front_camera = n == 1,
                _ => return Err(io::Error::other("invalid settings; file preserved")),
            }
        }
        Ok(out)
    }
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let p = dir.join("settings.cfg");
        let tmp = dir.join("settings.tmp");
        let mut f = fs::File::create(&tmp)?;
        write!(
            f,
            "view={}\nvolume={}\nambience={}\nmusic={}\nrain={}\nweather_mode={}\nthird_person={}\nfront_camera={}\n",
            self.view,
            self.volume,
            self.ambience as u8,
            self.music as u8,
            self.rain as u8,self.weather_mode,
            self.third_person as u8,self.front_camera as u8
        )?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, p)?;
        fs::File::open(dir)?.sync_all()
    }
    pub fn change(&mut self, row: usize) {
        match row {
            0 => {
                self.view = match self.view {
                    2 => 3,
                    3 => 5,
                    5 => 8,
                    _ => 2,
                }
            }
            1 => {
                self.volume = if self.volume >= 100 {
                    0
                } else {
                    ((self.volume / 25) + 1) * 25
                }
            }
            2 => self.ambience = !self.ambience,
            3 => self.music = !self.music,
            4 => match (self.rain, self.weather_mode) {
                (true, _) => {
                    self.rain = false;
                    self.weather_mode = 2;
                }
                (_, 2) => self.weather_mode = 0,
                (_, 0) => self.weather_mode = 1,
                _ => {
                    self.weather_mode = 0;
                    self.rain = true;
                }
            },
            _ => {}
        }
    }
    pub fn labels(&self) -> [String; 8] {
        [
            format!("VIEW: {} BLOCKS", self.view as u32 * 16),
            format!("VOLUME: {} PCT", self.volume),
            format!("AMBIENCE: {}", if self.ambience { "ON" } else { "OFF" }),
            format!("MUSIC: {}", if self.music { "ON" } else { "OFF" }),
            format!(
                "WEATHER: {}",
                if self.rain {
                    "WET"
                } else {
                    ["AUTO", "CLEAR", "STORM"][self.weather_mode as usize]
                }
            ),
            "TEST TOUR - A TELEPORT".into(),
            "SKINS".into(),
            "CREATURE TOUR".into(),
        ]
    }
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    let d = dir.join("settings-test");
    let mut s = Settings::default();
    for i in 0..5 {
        s.change(i);
    }
    s.save(&d)?;
    assert_eq!(Settings::load(&d)?, s);
    for expected in [1, 2, 0] {
        s.cycle_camera();
        assert_eq!(s.camera_mode(), expected);
        s.save(&d)?;
        assert_eq!(Settings::load(&d)?, s);
    }
    fs::write(d.join("settings.cfg"), "third_person=1\nview=3\n")?;
    let legacy = Settings::load(&d)?;
    assert_eq!(legacy.camera_mode(), 1);
    fs::write(d.join("settings.cfg"), "view=255")?;
    assert!(Settings::load(&d).is_err());
    assert_eq!(fs::read_to_string(d.join("settings.cfg"))?, "view=255");
    println!("BRICKRUST_SETTINGS_ATOMIC_ROUNDTRIP_INVALID_PRESERVED_PASS");
    Ok(())
}

impl Settings {
    pub fn camera_mode(&self) -> u8 {
        if !self.third_person {
            0
        } else if self.front_camera {
            2
        } else {
            1
        }
    }
    pub fn cycle_camera(&mut self) {
        let n = (self.camera_mode() + 1) % 3;
        self.third_person = n > 0;
        self.front_camera = n == 2;
    }
    pub fn camera_label(&self) -> &'static str {
        match self.camera_mode() {
            0 => "FIRST PERSON",
            1 => "THIRD PERSON REAR",
            _ => "THIRD PERSON FRONT",
        }
    }
}
