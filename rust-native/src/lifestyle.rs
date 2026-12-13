use crate::world::{World, X, Y, Z};
#[derive(Clone, Debug)]
pub struct Sleep {
    pub bed: [i32; 3],
    pub facing: u8,
    pub elapsed: f32,
    pub wake: [f32; 3],
}
pub fn bed_direction(facing: u8) -> [i32; 2] {
    match facing {
        1 => [0, -1],
        2 => [1, 0],
        3 => [-1, 0],
        _ => [0, 1],
    }
}
pub fn bed_yaw(facing: u8) -> f32 {
    match facing {
        1 => std::f32::consts::PI,
        2 => std::f32::consts::FRAC_PI_2,
        3 => -std::f32::consts::FRAC_PI_2,
        _ => 0.,
    }
}
impl Sleep {
    pub fn origin(&self) -> [f32; 3] {
        let d = bed_direction(self.facing);
        [
            self.bed[0] as f32 + 0.5 - d[0] as f32 * 0.5,
            self.bed[1] as f32 + 13. / 16.,
            self.bed[2] as f32 + 0.5 - d[1] as f32 * 0.5,
        ]
    }
}
impl World {
    pub fn bed_wake_position(&self, i: usize) -> Result<[f32; 3], &'static str> {
        let o = self.objects.get(i).ok_or("NO BED")?;
        if o.kind != 18 {
            return Err("NO BED");
        }
        let cells = o.cells();
        if cells.iter().any(|(c, _)| {
            self.get(c[0], c[1] + 1, c[2]) != 0 || self.get(c[0], c[1] + 2, c[2]) != 0
        }) {
            return Err("BED NEEDS HEADROOM");
        }
        for (c, _) in &cells {
            for [dx, dz] in [[-1, 0], [1, 0], [0, -1], [0, 1]] {
                let p = [
                    (c[0] + dx) as f32 + 0.5,
                    c[1] as f32,
                    (c[2] + dz) as f32 + 0.5,
                ];
                if !self.blocked(p)
                    && !self.actor_blocks_player(p)
                    && crate::content::solid(self.get(c[0] + dx, c[1] - 1, c[2] + dz))
                {
                    return Ok(p);
                }
            }
        }
        Err("NO SAFE SPACE BESIDE BED")
    }
    pub fn begin_sleep(&mut self, i: usize) -> Result<&'static str, &'static str> {
        let wake = self.bed_wake_position(i)?;
        let o = &self.objects[i];
        let p = o.p;
        let facing = o.facing;
        let head = o.cells()[1].0;
        if (self.player[0] - p[0] as f32).powi(2) + (self.player[2] - p[2] as f32).powi(2) > 36. {
            return Err("BED IS TOO FAR");
        }
        self.spawn = wake;
        self.dirty = true;
        if self.game_time < 300. || self.game_time >= 540. {
            return Ok("SPAWN SET - SLEEP AT NIGHT");
        }
        if self.actors.iter().any(|a| {
            a.health > 0
                && matches!(a.kind, 0 | 1 | 3)
                && (a.pos[0] - head[0] as f32).abs() < 8.
                && (a.pos[2] - head[2] as f32).abs() < 8.
                && (a.pos[1] - head[1] as f32).abs() < 5.
        }) {
            return Err("MONSTERS NEAR BED");
        }
        self.sleep = Some(Sleep {
            bed: p,
            facing,
            elapsed: 0.,
            wake,
        });
        println!("SLEEP_STARTED bed={:?} facing={}", p, facing);
        Ok("SLEEPING - B LEAVE BED")
    }
    pub fn cancel_sleep(&mut self) {
        if self.sleep.take().is_some() {
            self.dirty = true;
            println!("SLEEP_CANCELLED night_preserved=true")
        }
    }
    pub fn tick_sleep(&mut self, dt: f32) -> bool {
        let Some(s) = self.sleep.as_mut() else {
            return false;
        };
        s.elapsed += dt.clamp(0., 0.5);
        if s.elapsed < 5. {
            return false;
        }
        let s = self.sleep.take().unwrap();
        let valid = self
            .objects
            .iter()
            .position(|o| o.kind == 18 && o.p == s.bed);
        let wake = valid
            .and_then(|i| self.bed_wake_position(i).ok())
            .unwrap_or(s.wake);
        if self.blocked(wake) {
            println!("SLEEP_WAKE_BLOCKED");
            return false;
        }
        self.player[..3].copy_from_slice(&wake);
        self.spawn = wake;
        self.game_time = 90.;
        self.dirty = true;
        println!("SLEEP_FINISHED morning=true safe_wake={:?}", wake);
        true
    }
    pub fn rain_surface(&self, x: f32, z: f32) -> f32 {
        let ix = x.floor() as i32;
        let iz = z.floor() as i32;
        if ix < 0 || ix >= X || iz < 0 || iz >= Z {
            return Y as f32;
        }
        let fx = x - ix as f32;
        let fz = z - iz as f32;
        for y in (0..Y).rev() {
            let id = self.get(ix, y, iz);
            if crate::water::is(id) || id == 46 {
                return y as f32 + crate::water::height(id);
            }
            if id == 0 || matches!(id, 20..=22 | 24 | 61) {
                continue;
            }
            for (lo, hi) in crate::content::boxes(id) {
                if fx >= lo[0] && fx <= hi[0] && fz >= lo[2] && fz <= hi[2] {
                    return y as f32 + hi[1];
                }
            }
        }
        0.
    }
    pub fn sheltered(&self, eye: [f32; 3]) -> bool {
        self.rain_surface(eye[0], eye[2]) > eye[1]
    }
    pub fn camera_clear(&self, p: [f32; 3]) -> bool {
        let r = 0.14;
        for y in (p[1] - r).floor() as i32..=(p[1] + r).floor() as i32 {
            for z in (p[2] - r).floor() as i32..=(p[2] + r).floor() as i32 {
                for x in (p[0] - r).floor() as i32..=(p[0] + r).floor() as i32 {
                    if self.shape_collides(
                        self.get(x, y, z),
                        [x, y, z],
                        p.map(|v| v - r),
                        p.map(|v| v + r),
                    ) {
                        return false;
                    }
                }
            }
        }
        true
    }
    pub fn camera_position(&self, target: [f32; 3], delta: [f32; 3]) -> [f32; 3] {
        let mut result = target;
        for i in 1..=70 {
            let next = std::array::from_fn(|k| target[k] + delta[k] * i as f32 / 70.);
            if !self.camera_clear(next) {
                break;
            }
            result = next;
        }
        result
    }
    pub fn camera_pose(&self, mode: u8) -> [f32; 5] {
        let mut p = self.player;
        if let Some(s) = &self.sleep {
            let d = bed_direction(s.facing);
            let center = [
                s.bed[0] as f32 + 0.5 + d[0] as f32 * 0.5,
                s.bed[1] as f32 + 0.8,
                s.bed[2] as f32 + 0.5 + d[1] as f32 * 0.5,
            ];
            if mode == 0 {
                let eye = [
                    center[0] + d[0] as f32 * 0.4,
                    center[1] + 0.1,
                    center[2] + d[1] as f32 * 0.4,
                ];
                return [eye[0], eye[1] - 1.62, eye[2], bed_yaw(s.facing), 0.1];
            }
            let eye = self.camera_position(
                center,
                if mode == 2 {
                    [-3., 2., -3.]
                } else {
                    [3., 2., 3.]
                },
            );
            let d: [f32; 3] = std::array::from_fn(|k| center[k] - eye[k]);
            let len = d.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.001);
            return [
                eye[0],
                eye[1] - 1.62,
                eye[2],
                d[0].atan2(-d[2]),
                (d[1] / len).asin(),
            ];
        }
        if mode > 0 {
            let eye = [p[0], p[1] + 1.62, p[2]];
            let d = crate::world::direction(p[3], p[4]);
            let sign = if mode == 2 { 1. } else { -1. };
            let camera = self.camera_position(eye, d.map(|v| v * 3.5 * sign));
            p[..3].copy_from_slice(&[camera[0], camera[1] - 1.62, camera[2]]);
            if mode == 2 {
                p[3] += std::f32::consts::PI;
                p[4] = -p[4];
            }
        }
        p
    }
}
pub fn rain_segments(w: &World, camera: [f32; 5], time: f32) -> Vec<([f32; 3], [f32; 3])> {
    let mut out = Vec::with_capacity(144);
    let cx = camera[0].floor() as i32;
    let cz = camera[2].floor() as i32;
    for i in 0..144i32 {
        let x = (cx - 6 + i % 12) as f32 + ((i * 37 % 91) as f32 + 4.) / 100.;
        let z = (cz - 6 + i / 12) as f32 + ((i * 59 % 89) as f32 + 5.) / 100.;
        let y = camera[1] + 1.62 + 6. - ((i as f32 * 0.731 + time * 7.).rem_euclid(12.));
        let surface = w.rain_surface(x, z);
        if y > surface + 0.02 {
            out.push(([x, (y - 0.65).max(surface + 0.01), z], [x, y, z]));
        }
    }
    out
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.creative = true;
    w.player = [60.5, 10., 64.5, 0., 0.];
    for facing in 0..4 {
        let mut a = w.clone();
        let d = bed_direction(facing);
        a.player[3] = (d[0] as f32).atan2(-(d[1] as f32));
        a.place_object([60, 10, 60], 18).unwrap();
        assert_eq!(a.objects[0].facing, facing);
        assert_eq!(
            a.objects[0].cells()[1].0,
            [
                60 + bed_direction(facing)[0],
                10,
                60 + bed_direction(facing)[1]
            ]
        );
        a.game_time = 350.;
        a.begin_sleep(0).unwrap();
        assert!(a.sleep.is_some());
        a.tick_sleep(2.);
        assert!(a.sleep.is_some());
        let clock = a.game_time;
        a.cancel_sleep();
        assert_eq!(a.game_time, clock);
        a.begin_sleep(0).unwrap();
        a.save(&dir.join(format!("bed-facing{facing}.bin")))?;
        let b = World::load(&dir.join(format!("bed-facing{facing}.bin")))?;
        assert!(b.sleep.is_none());
        assert_eq!(b.objects, a.objects);
        assert_eq!(b.player, a.player);
        std::fs::remove_file(dir.join(format!("bed-facing{facing}.bin")))?;
        for _ in 0..101 {
            a.tick_sleep(0.05);
        }
        assert!(a.sleep.is_none());
        assert_eq!(a.game_time, 90.);
        assert!(!a.blocked(a.player[..3].try_into().unwrap()));
    }
    w.place_object([60, 10, 60], 18).unwrap();
    w.game_time = 350.;
    w.set(60, 12, 60, 3);
    assert!(w.begin_sleep(0).is_err());
    w.set(60, 12, 60, 0);
    let mut monster = crate::actors::initial(&w)[0].clone();
    monster.kind = 0;
    monster.pos = [60.5, 10., 60.5];
    monster.health = 20;
    w.actors = vec![monster];
    assert!(w.begin_sleep(0).is_err());
    w.actors.clear();
    w.game_time = 150.;
    assert_eq!(w.begin_sleep(0).unwrap(), "SPAWN SET - SLEEP AT NIGHT");
    assert!(w.sleep.is_none());
    let mut weather = crate::v010::arena();
    for z in 55..66 {
        for x in 55..66 {
            weather.set(x, 14, z, 8);
        }
    }
    let eye = [60.5, 11.62, 60.5];
    assert!(weather.sheltered(eye));
    for (a, b) in rain_segments(&weather, [60.5, 10., 60.5, 0., 0.], 0.) {
        assert!(a[1] > weather.rain_surface(a[0], a[2]));
        assert!(b[1] >= a[1]);
    }
    weather.set(60, 14, 60, 0);
    assert!(!weather.sheltered(eye));
    weather.set(60, 14, 60, 45);
    assert!((weather.rain_surface(60.5, 60.5) - 14.5).abs() < 0.001);
    weather.player = [60.5, 10., 60.5, 0., 0.];
    let first = weather.camera_pose(0);
    assert_eq!(first, weather.player);
    let rear = weather.camera_pose(1);
    let front = weather.camera_pose(2);
    assert!(rear[2] > first[2] && front[2] < first[2]);
    weather.set(60, 11, 62, 3);
    let blocked = weather.camera_pose(1);
    assert!(blocked[2] < 62.);
    assert!(weather.camera_clear([blocked[0], blocked[1] + 1.62, blocked[2]]));
    let legacy = dir.join("actual-v7.bin");
    if legacy.exists() {
        let bytes = std::fs::read(&legacy)?;
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 7);
        let mut old = World::load(&legacy)?;
        let bag = old.bag.clone();
        let blocks = old.blocks.clone();
        old.save(&legacy)?;
        assert_eq!(
            std::fs::read(legacy.with_extension("v7-backup.bin"))?,
            bytes
        );
        let next = World::load(&legacy)?;
        assert_eq!(next.bag, bag);
        assert_eq!(next.blocks, blocks);
        println!("V012_ACTUAL_V7_BACKUP_BYTE_EXACT_V8_ALL_ITEMS_BLOCKS_REOPEN_PASS");
    }
    println!("V012_BED4_FACING_SLEEP_CANCEL_MORNING_SAFE_SAVE_REOPEN_ROOF_RAIN_GAP_SLAB_CAMERA3_WALL_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.creative = true;
    w.player = [60.5, 10., 64.5, 0., -0.25];
    settings.third_person = false;
    settings.front_camera = false;
    settings.rain = false;
    match name {
        "bed0" | "bed1" | "bed2" | "bed3" => {
            let facing = name.as_bytes()[3] - b'0';
            let d = bed_direction(facing);
            w.player[3] = (d[0] as f32).atan2(-(d[1] as f32));
            w.place_object([60, 10, 60], 18).unwrap();
            w.player = [62.7, 11., 65.3, -0.48, -0.47];
        }
        "sleeprear" | "sleepfront" | "sleepfirst" => {
            w.player[3] = std::f32::consts::PI;
            w.place_object([60, 10, 60], 18).unwrap();
            w.game_time = 350.;
            w.begin_sleep(0).unwrap();
            w.sleep.as_mut().unwrap().elapsed = 2.;
            settings.third_person = name != "sleepfirst";
            settings.front_camera = name == "sleepfront";
        }
        "sleepcycle" | "sleepcancel" | "bedday" => {
            w.player[3] = std::f32::consts::PI;
            w.place_object([60, 10, 60], 18).unwrap();
            w.game_time = if name == "bedday" { 150. } else { 350. };
            w.player = [60.5, 10., 63.7, 0., -0.35];
        }
        "rainopen" | "rainroof" | "raingap" => {
            w.game_time = 180.;
            settings.rain = true;
            w.player = [60.5, 10., 60.5, 0., 0.];
            if name != "rainopen" {
                for z in 54..67 {
                    for x in 54..67 {
                        w.set(x, 13, z, 8);
                    }
                }
                if name == "raingap" {
                    for z in 58..62 {
                        for x in 58..62 {
                            w.set(x, 13, z, 0);
                        }
                    }
                }
            }
        }
        "first" | "rear" | "front" | "cameracycle" | "wallrear" => {
            w.player = [60.5, 10., 60.5, 0., 0.];
            settings.third_person = matches!(name, "rear" | "front" | "wallrear");
            settings.front_camera = name == "front";
            w.bag.slots[0] = crate::bag::Stack {
                id: 20,
                count: 32,
                wear: 0,
            };
            w.sync_bag();
            if name == "wallrear" {
                for y in 10..14 {
                    for x in 59..63 {
                        w.set(x, y, 62, 3);
                    }
                }
            }
        }
        _ => {}
    }
    println!(
        "V012_FIXTURE {} camera={} roof={}",
        name,
        settings.camera_mode(),
        w.sheltered([w.player[0], w.player[1] + 1.62, w.player[2]])
    );
}
