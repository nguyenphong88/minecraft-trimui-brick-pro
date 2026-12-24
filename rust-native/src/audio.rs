use std::{
    ffi::{c_char, c_void},
    ptr,
};
#[repr(C)]
struct Spec {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut u8, i32)>,
    userdata: *mut c_void,
}
#[link(name = "SDL2")]
extern "C" {
    fn SDL_InitSubSystem(f: u32) -> i32;
    fn SDL_OpenAudioDevice(d: *const c_char, c: i32, w: *const Spec, g: *mut Spec, f: i32) -> u32;
    fn SDL_CloseAudioDevice(d: u32);
    fn SDL_PauseAudioDevice(d: u32, p: i32);
    fn SDL_LockAudioDevice(d: u32);
    fn SDL_UnlockAudioDevice(d: u32);
    fn SDL_Delay(ms: u32);
}
#[derive(Clone, Copy)]
pub enum Sound {
    Low,
    Chirp,
    Dig,
    Place,
    Craft,
    Denied,
    Jump,
    Click,
    Hurt,
    StepGrass,
    StepStone,
    StepWood,
    Hit,
}
#[derive(Clone, Copy, Default)]
struct Voice {
    phase: f32,
    step: f32,
    left: u32,
    total: u32,
    noise: f32,
    amp: f32,
}
struct Mixer {
    voices: [Voice; 8],
    table: [f32; 256],
    frame: u64,
    random: u32,
    gain: f32,
    ambience: bool,
    music: bool,
    rain: bool,
    rain_gain: f32,
}
impl Mixer {
    fn new() -> Self {
        let mut t = [0.; 256];
        for (i, v) in t.iter_mut().enumerate() {
            *v = (i as f32 * std::f32::consts::TAU / 256.).sin();
        }
        Self {
            voices: [Voice::default(); 8],
            table: t,
            frame: 0,
            random: 0x12345678,
            gain: 0.5,
            ambience: true,
            music: true,
            rain: false,
            rain_gain: 1.,
        }
    }
    fn play(&mut self, s: Sound) {
        let (f, d, n, a) = match s {
            Sound::Dig => (170., 0.07, 0.7, 0.16),
            Sound::Place => (240., 0.07, 0.4, 0.16),
            Sound::Craft => (740., 0.24, 0., 0.12),
            Sound::Denied => (100., 0.12, 0.2, 0.12),
            Sound::Jump => (420., 0.09, 0., 0.1),
            Sound::Click => (620., 0.025, 0., 0.1),
            Sound::Hurt => (85., 0.2, 0.6, 0.17),
            Sound::StepGrass => (130., 0.075, 0.9, 0.08),
            Sound::StepStone => (300., 0.055, 0.3, 0.08),
            Sound::StepWood => (210., 0.08, 0.4, 0.08),
            Sound::Low => (126., 0.32, 0.05, 0.14),
            Sound::Chirp => (780., 0.085, 0.1, 0.09),
            Sound::Hit => (95., 0.13, 0.8, 0.17),
        };
        let i = self
            .voices
            .iter()
            .position(|v| v.left == 0)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.left)
                    .unwrap()
                    .0
            });
        let nframes = (d * 48000.) as u32;
        self.voices[i] = Voice {
            phase: 0.,
            step: f * 256. / 48000.,
            left: nframes,
            total: nframes,
            noise: n,
            amp: a,
        };
    }
    fn render(&mut self, out: &mut [i16]) {
        for sample in out {
            self.random ^= self.random << 13;
            self.random ^= self.random >> 17;
            self.random ^= self.random << 5;
            let noise = self.random as i32 as f32 / 2147483648.;
            let mut value = 0.;
            for v in &mut self.voices {
                if v.left > 0 {
                    let e = v.left as f32 / v.total as f32;
                    value += (self.table[v.phase as usize & 255] * (1. - v.noise)
                        + noise * v.noise)
                        * v.amp
                        * e
                        * e;
                    v.phase = (v.phase + v.step) % 256.;
                    v.left -= 1;
                }
            }
            if self.ambience {
                value += noise
                    * if self.rain {
                        0.035 * self.rain_gain
                    } else {
                        0.006
                    };
                if !self.rain && self.frame % 240000 < 9000 {
                    value += self.table[((self.frame as f32 * 0.021) % 256.) as usize] * 0.012;
                }
            }
            if self.music {
                let notes = [130.81, 164.81, 196., 220., 196., 174.61, 164.81, 146.83];
                let f = notes[(self.frame / 192000 % 8) as usize];
                let phase = (self.frame % 192000) as f32;
                value += self.table[((phase * f * 256. / 48000.) % 256.) as usize]
                    * 0.025
                    * (1. - phase / 192000.);
            }
            *sample = (value * self.gain * 30000.).clamp(-30000., 30000.) as i16;
            self.frame = self.frame.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn callback(user: *mut c_void, stream: *mut u8, len: i32) {
    if len > 0 {
        let mix = &mut *(user as *mut Mixer);
        let out = std::slice::from_raw_parts_mut(stream as *mut i16, len as usize / 2);
        mix.render(out);
    }
}
pub struct Audio {
    device: u32,
    mixer: *mut Mixer,
}
impl Audio {
    pub fn silent() -> Self {
        Self {
            device: 0,
            mixer: ptr::null_mut(),
        }
    }
    pub fn open() -> Self {
        unsafe {
            if SDL_InitSubSystem(0x10) != 0 {
                return Self::silent();
            }
            let mix = Box::into_raw(Box::new(Mixer::new()));
            let want = Spec {
                freq: 48000,
                format: 0x8010,
                channels: 1,
                silence: 0,
                samples: 512,
                padding: 0,
                size: 0,
                callback: Some(callback),
                userdata: mix as _,
            };
            let device = SDL_OpenAudioDevice(ptr::null(), 0, &want, ptr::null_mut(), 0);
            if device == 0 {
                drop(Box::from_raw(mix));
                println!("AUDIO_DISABLED {}", crate::platform::error());
                Self::silent()
            } else {
                SDL_PauseAudioDevice(device, 0);
                println!("AUDIO_READY rate48000 monoS16 mixer8voices callback512");
                Self { device, mixer: mix }
            }
        }
    }
    pub fn play(&self, s: Sound) {
        if self.device != 0 {
            unsafe {
                SDL_LockAudioDevice(self.device);
                (*self.mixer).play(s);
                SDL_UnlockAudioDevice(self.device);
            }
        }
    }
    pub fn configure(&self, s: &crate::settings::Settings) {
        if self.device != 0 {
            unsafe {
                SDL_LockAudioDevice(self.device);
                let m = &mut *self.mixer;
                m.gain = s.volume as f32 / 100.;
                m.ambience = s.ambience;
                m.music = s.music;
                m.rain = s.rain;
                SDL_UnlockAudioDevice(self.device);
            }
        }
    }
}
impl Audio {
    pub fn configure_environment(&self, s: &crate::settings::Settings, sheltered: bool) {
        self.configure(s);
        if self.device != 0 {
            unsafe {
                SDL_LockAudioDevice(self.device);
                (*self.mixer).rain_gain = if sheltered { 0.25 } else { 1. };
                SDL_UnlockAudioDevice(self.device);
            }
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        if self.device != 0 {
            unsafe {
                SDL_CloseAudioDevice(self.device);
                drop(Box::from_raw(self.mixer));
            }
        }
    }
}
pub fn self_test() -> Result<(), String> {
    let mut outdoor = Mixer::new();
    outdoor.music = false;
    outdoor.rain = true;
    let mut covered = Mixer::new();
    covered.music = false;
    covered.rain = true;
    covered.rain_gain = 0.25;
    let mut a = [0i16; 4096];
    let mut b = [0i16; 4096];
    outdoor.render(&mut a);
    covered.render(&mut b);
    let energy = |v: &[i16]| v.iter().map(|n| (*n as i32).abs() as i64).sum::<i64>();
    assert!(energy(&b) < energy(&a) / 3);
    println!("V012_SHELTERED_RAIN_AUDIO_ATTENUATION_PASS");
    let mut m = Mixer::new();
    m.ambience = false;
    m.music = false;
    let mut pcm = [0i16; 24000];
    for s in [
        Sound::Dig,
        Sound::Place,
        Sound::Craft,
        Sound::Denied,
        Sound::Jump,
        Sound::Click,
        Sound::Hurt,
        Sound::StepGrass,
        Sound::StepStone,
        Sound::StepWood,
        Sound::Hit,
    ] {
        m.play(s);
    }
    assert_eq!(m.voices.iter().filter(|v| v.left > 0).count(), 8);
    m.render(&mut pcm);
    assert!(pcm.iter().any(|n| *n != 0));
    assert!(m.voices.iter().all(|v| v.left == 0));
    m.gain = 0.;
    m.music = true;
    m.rain = true;
    m.ambience = true;
    m.render(&mut pcm);
    assert!(pcm.iter().all(|n| *n == 0));
    let a = Audio::open();
    if a.device == 0 {
        return Err("fixture audio failed".into());
    }
    a.play(Sound::Craft);
    unsafe {
        SDL_Delay(60);
        SDL_LockAudioDevice(a.device);
        let frames = (*a.mixer).frame;
        SDL_UnlockAudioDevice(a.device);
        assert!(frames > 0);
    }
    drop(a);
    println!("BRICKRUST_AUDIO_MIX8_SATURATION_MUTE_CALLBACK_SHUTDOWN_PASS");
    Ok(())
}

pub fn write_demo(path: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let mut mixer = Mixer::new();
    let mut all = Vec::with_capacity(48000 * 6);
    let sounds = [
        Sound::StepGrass,
        Sound::StepStone,
        Sound::StepWood,
        Sound::Dig,
        Sound::Place,
        Sound::Jump,
        Sound::Hit,
        Sound::Hurt,
        Sound::Craft,
        Sound::Click,
        Sound::Denied,
    ];
    for segment in 0..12 {
        if segment < sounds.len() {
            mixer.play(sounds[segment]);
        }
        if segment == 7 {
            mixer.play(Sound::Craft);
        }
        mixer.rain = segment >= 9;
        let mut buf = [0i16; 24000];
        mixer.render(&mut buf);
        all.extend_from_slice(&buf);
    }
    let size = (all.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + size).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&48000u32.to_le_bytes())?;
    f.write_all(&96000u32.to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&size.to_le_bytes())?;
    for n in all {
        f.write_all(&n.to_le_bytes())?;
    }
    f.flush()?;
    println!("AUDIO_DEMO_WRITTEN mono48000 6seconds");
    Ok(())
}
