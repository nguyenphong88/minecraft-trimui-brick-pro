//! Conservative clip-space culling and bounded deferred visual updates. Simulation is unchanged.
#[derive(Clone, Copy)]
pub struct Frustum(pub [f32; 16]);
impl Frustum {
    pub fn chunk(&self, cx: i32, cz: i32) -> bool {
        let m = self.0;
        for (axis, sign) in [(0, 1.), (0, -1.), (1, 1.), (1, -1.), (2, 1.), (2, -1.)] {
            let p: [f32; 4] = std::array::from_fn(|i| m[i * 4 + 3] + sign * m[i * 4 + axis]);
            let lo = [(cx * 16) as f32, 0., (cz * 16) as f32];
            let hi = [lo[0] + 16., crate::world::Y as f32 + 1., lo[2] + 16.];
            let far: f32 = (0..3)
                .map(|i| p[i] * if p[i] >= 0. { hi[i] } else { lo[i] })
                .sum::<f32>()
                + p[3];
            if far < -0.01 {
                return false;
            }
        }
        true
    }
}
pub fn leaf_mask(pixels: &mut [u8]) -> (usize, usize) {
    let mut holes = 0;
    let mut original = 0;
    for y in 16..32 {
        for x in 32..48 {
            let i = (y * 256 + x) * 4;
            if pixels[i + 3] < 128 {
                original += 1;
                if ((x - 32) + 2 * (y - 16)) % 3 == 0 {
                    pixels[i + 3] = 0;
                    holes += 1;
                } else {
                    pixels[i..i + 4].copy_from_slice(&[18, 56, 12, 255]);
                }
            }
        }
    }
    (holes, original)
}
#[derive(Default)]
pub struct Timings {
    pub samples: u64,
    pub simulation: u64,
    pub render: u64,
    pub swap: u64,
    pub max: u64,
    pub uploads: u64,
    bins: [u64; 32],
}
impl Timings {
    pub fn add(&mut self, simulation: u64, render: u64, swap: u64, uploads: u64) {
        let total = simulation + render + swap;
        self.samples += 1;
        self.simulation += simulation;
        self.render += render;
        self.swap += swap;
        self.max = self.max.max(total);
        self.uploads += uploads;
        self.bins[(total / 4000).min(31) as usize] += 1;
    }
    pub fn report(&mut self) {
        if self.samples == 0 {
            return;
        }
        let n = self.samples;
        let mut sum = 0;
        let mut p95 = 128000;
        for (i, v) in self.bins.iter().enumerate() {
            sum += v;
            if sum * 100 >= n * 95 {
                p95 = (i as u64 + 1) * 4000;
                break;
            }
        }
        println!("FRAME_PROFILE samples={} sim_avg_us={} render_avg_us={} swap_avg_us={} work_p95_bucket_us={} work_max_us={} mesh_uploads={}",n,self.simulation/n,self.render/n,self.swap/n,p95,self.max,self.uploads);
        *self = Self::default();
    }
}
pub fn self_test() -> std::io::Result<()> {
    let id = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let f = Frustum(id);
    assert!(f.chunk(0, 0));
    assert!(!f.chunk(2, 0));
    assert!(!f.chunk(0, -2));
    let mut pixels = vec![255; 256 * 256 * 4];
    for y in 16..32 {
        for x in 32..48 {
            pixels[(y * 256 + x) * 4 + 3] = 0;
        }
    }
    let before = pixels.clone();
    let (holes, original) = leaf_mask(&mut pixels);
    assert_eq!(original, 256);
    assert!((80..=90).contains(&holes));
    assert_eq!(&pixels[..16 * 256 * 4], &before[..16 * 256 * 4]);
    let mut t = Timings::default();
    t.add(2, 3, 4, 1);
    assert_eq!(t.max, 9);
    assert_eq!(t.uploads, 1);
    println!("V021_FRUSTUM_CONSERVATIVE_LEAF_MODERATE_MASK_BOUNDED_PROFILE_PASS");
    Ok(())
}
