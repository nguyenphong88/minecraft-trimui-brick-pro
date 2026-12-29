//! Bounded native playback. Third-person easing follows the pinned Bedrock attack curve;
//! full render-controller/first-person Molang equivalence remains unverified.
pub const CAPTURE_FRAMES: &[u64] = &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 32];
pub const DURATION: f32 = 0.30;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Mine,
    Attack,
    Use,
}
#[derive(Default)]
pub struct HandAnimation {
    pub remaining: f32,
    pub starts: u32,
    item: u16,
}
impl HandAnimation {
    pub fn tick(&mut self, dt: f32, enabled: bool, item: u16) {
        if !enabled || !dt.is_finite() || self.item != item {
            self.remaining = 0.;
        }
        self.item = item;
        if enabled && dt.is_finite() {
            self.remaining = (self.remaining - dt.clamp(0., 0.05)).max(0.);
        }
    }
    pub fn request(&mut self, _action: Action) {
        if self.remaining <= 0. {
            self.remaining = DURATION;
            self.starts = self.starts.saturating_add(1);
        }
    }
}
pub fn angles(remaining: f32) -> [f32; 3] {
    if !remaining.is_finite() || remaining <= 0. || remaining >= DURATION {
        return [0.; 3];
    }
    let p = 1. - remaining / DURATION;
    let e = (std::f32::consts::PI * (1. - (1. - p).powi(4))).sin();
    let a = (std::f32::consts::PI * p).sin();
    // Source pitch negated for native forward -Z; smooth yaw endpoints avoid a snap.
    [
        (e * 1.2 + a) * 30f32.to_radians(),
        e * a * 35f32.to_radians(),
        -a * 12f32.to_radians(),
    ]
}
pub fn rotate(
    v: [f32; 3],
    pivot: [f32; 3],
    yaw: f32,
    basis: [f32; 12],
    calibrate: bool,
) -> [f32; 3] {
    let (s, c) = yaw.sin_cos();
    let d = std::array::from_fn::<_, 3, _>(|i| v[i] - pivot[i]);
    let mut q = [d[0] * c - d[2] * s, d[1], d[0] * s + d[2] * c];
    if calibrate {
        let (s, c) = (-0.35f32).sin_cos();
        q = [q[0], q[1] * c - q[2] * s, q[1] * s + q[2] * c];
    }
    let t =
        std::array::from_fn::<_, 3, _>(|r| (0..3).map(|k| basis[r * 4 + k] * q[k]).sum::<f32>());
    [
        pivot[0] + t[0] * c + t[2] * s,
        pivot[1] + t[1],
        pivot[2] - t[0] * s + t[2] * c,
    ]
}
pub fn matrix([x, y, z]: [f32; 3]) -> [f32; 12] {
    let (sx, cx) = x.sin_cos();
    let (sy, cy) = y.sin_cos();
    let (sz, cz) = z.sin_cos();
    [
        cz * cy,
        cz * sy * sx - sz * cx,
        cz * sy * cx + sz * sx,
        0.,
        sz * cy,
        sz * sy * sx + cz * cx,
        sz * sy * cx - cz * sx,
        0.,
        -sy,
        cy * sx,
        cy * cx,
        0.,
    ]
}
pub fn self_test() {
    for fps in [20., 30., 60., 120.] {
        let mut h = HandAnimation::default();
        h.tick(0., true, 241);
        for _ in 0..(fps * 2.) as usize {
            h.tick(1. / fps, true, 241);
            h.request(Action::Mine);
        }
        assert!((7..=8).contains(&h.starts));
        h.tick(0., false, 241);
        assert_eq!(h.remaining, 0.);
        h.request(Action::Attack);
        h.tick(0., true, 242);
        assert_eq!(h.remaining, 0.);
        h.request(Action::Use);
        h.tick(f32::NAN, true, 242);
        assert_eq!(h.remaining, 0.);
    }
    assert_eq!(angles(0.), [0.; 3]);
    assert_eq!(angles(DURATION), [0.; 3]);
    for i in 0..=1000 {
        assert!(angles(DURATION * i as f32 / 1000.)
            .iter()
            .all(|v| v.is_finite() && v.abs() < 1.3));
    }
    let pivot = [1., 2., 3.];
    let a = matrix([0.35, 0., 0.]);
    let v = [1.4, 2.7, 3.2];
    for yaw in [0., 1., 2., 3.] {
        let p = rotate(v, pivot, yaw, a, true);
        assert!((0..3).all(|i| (p[i] - v[i]).abs() < 0.00001));
        assert_eq!(rotate(pivot, pivot, yaw, a, true), pivot);
    }
    println!("V019_HAND_REPEAT4FPS_RELEASE_MENU_ITEMSWITCH_FINITE_ENDPOINT_GRIP_BASIS_PASS");
}

pub fn fixture(w: &mut crate::world::World, settings: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.actors.clear();
    w.creative = false;
    w.player = [60.5, 10., 65.5, 0., -0.1];
    w.bag.slots.fill(crate::bag::Stack::default());
    w.bag.cursor = crate::bag::Stack::default();
    let item = if name.contains("axe") {
        242
    } else if name == "fist" {
        0
    } else {
        240
    };
    if item != 0 {
        w.bag.slots[0] = crate::bag::Stack {
            id: item,
            count: 1,
            wear: crate::content::TOOL_MAX[(item - 240) as usize],
        };
    }
    settings.third_person = name.starts_with("third");
    settings.front_camera = false;
    settings.rain = false;
    w.set(60, 11, 62, if name.contains("axe") { 5 } else { 3 });
    if name == "fist" {
        w.set(60, 11, 62, 0);
    }
    if name == "attack" {
        w.set(60, 11, 62, 0);
        let mut a = crate::world::World::generate(4040).actors[0].clone();
        a.kind = 3;
        a.health = 20;
        a.pos = [60.5, 10., 62.5];
        a.yaw = std::f32::consts::PI;
        w.actors.push(a);
    }
    if name == "use" {
        w.creative = true;
        w.set(60, 11, 62, 0);
        w.place_object([60, 10, 62], 19).unwrap();
    }
    w.sync_bag();
    println!("V019_HAND_FIXTURE {}", name);
}

// Current1.21.130 controller uses attack_rotation for both held and empty hands.
// player.entity pre_animation defines factor=sin((1-attack_time)*180), NOT1.
pub fn first_person(remaining: f32, _item: bool) -> ([f32; 3], [f32; 3]) {
    if !remaining.is_finite() || remaining <= 0. || remaining >= DURATION {
        return ([0.; 3], [0.; 3]);
    }
    let t = (1. - remaining / DURATION).clamp(0., 1.);
    let sin = |degrees: f32| degrees.to_radians().sin();
    let factor = sin((1. - t) * 180.);
    let a = sin(factor * t * 112.);
    let k = sin(factor * (1. - t).powi(2) * 280.);
    let p = [
        (-15.5 * a).max(-7.) * a,
        sin(factor * (1. - t).powi(2) * 200.) * 7.5 - factor * t * 15.,
        sin(factor * t * 120.) * 1.75,
    ];
    (
        p.map(|v| v / 16.),
        [-60. * k, 40. * k, 20. * k].map(f32::to_radians),
    )
}

// Camera basis reverses model-X relative motion. Conjugation preserves a rigid rotation.
pub fn camera_bone_delta(
    rest: ([f32; 3], [f32; 12]),
    active: ([f32; 3], [f32; 12]),
) -> ([f32; 3], [f32; 12]) {
    let mut movement = std::array::from_fn(|i| (active.0[i] - rest.0[i]) * 0.9375);
    movement[0] = -movement[0];
    let mut d = [0.; 12];
    for r in 0..3 {
        for c in 0..3 {
            let sign = if (r == 0) ^ (c == 0) { -1. } else { 1. };
            d[r * 4 + c] = sign
                * (0..3)
                    .map(|k| active.1[r * 4 + k] * rest.1[c * 4 + k])
                    .sum::<f32>();
        }
    }
    (movement, d)
}
