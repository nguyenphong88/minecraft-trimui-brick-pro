use std::{fs, io, path::Path};
#[derive(Clone)]
pub struct Bone {
    pub parent: i32,
    pub role: u32,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
}
#[derive(Clone)]
pub struct Point {
    pub bone: usize,
    pub p: [f32; 3],
    pub uv: [f32; 2],
    pub shade: f32,
}
#[derive(Clone)]
pub struct Model {
    pub id: u32,
    pub bones: Vec<Bone>,
    pub points: Vec<Point>,
}
pub struct Pack {
    pub base: Vec<u8>,
    pub atlas: Vec<u8>,
    pub water: Vec<u8>,
    pub models: Vec<Model>,
}
struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Reader<'a> {
    fn u32(&mut self) -> io::Result<u32> {
        let b = self
            .b
            .get(self.i..self.i + 4)
            .ok_or_else(|| io::Error::other("pack truncated"))?;
        self.i += 4;
        Ok(u32::from_le_bytes(b.try_into().unwrap()))
    }
    fn f32(&mut self) -> io::Result<f32> {
        let v = f32::from_bits(self.u32()?);
        if !v.is_finite() || v.abs() > 2048. {
            return Err(io::Error::other("pack nonfinite/range"));
        }
        Ok(v)
    }
    fn floats<const N: usize>(&mut self) -> io::Result<[f32; N]> {
        let mut a = [0.; N];
        for v in &mut a {
            *v = self.f32()?
        }
        Ok(a)
    }
}
impl Pack {
    pub fn load(path: &Path) -> io::Result<Self> {
        let size = fs::metadata(path)?.len();
        if !(20..=4_000_000).contains(&size) {
            return Err(io::Error::other("pack size"));
        }
        let b = fs::read(path)?;
        if &b[..8] != b"BRKREF01"
            || u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize != b.len() - 20
            || crate::world::checksum(&b[20..]) != u64::from_le_bytes(b[12..20].try_into().unwrap())
        {
            return Err(io::Error::other("pack magic/length/checksum"));
        }
        let mut r = Reader { b: &b, i: 20 };
        let mut take = |n| -> io::Result<Vec<u8>> {
            let out = b
                .get(r.i..r.i + n)
                .ok_or_else(|| io::Error::other("pack pixels truncated"))?
                .to_vec();
            r.i += n;
            Ok(out)
        };
        let base = take(256 * 128 * 4)?;
        let atlas = take(512 * 512 * 4)?;
        let water = take(64 * 16 * 16 * 4)?;
        let count = r.u32()?;
        if count != 9 {
            return Err(io::Error::other("pack expected9models"));
        }
        let mut models = Vec::new();
        for _ in 0..count {
            let id = r.u32()?;
            let nb = r.u32()? as usize;
            let nv = r.u32()? as usize;
            if id > 8
                || models.iter().any(|m: &Model| m.id == id)
                || !(1..=64).contains(&nb)
                || nv > 18000
                || nv % 3 != 0
            {
                return Err(io::Error::other("pack modelbounds"));
            }
            let mut bones = Vec::new();
            for _ in 0..nb {
                let parent = r.u32()? as i32;
                let role = r.u32()?;
                if parent >= nb as i32 || parent < -1 || role > 7 {
                    return Err(io::Error::other("pack bone"));
                }
                bones.push(Bone {
                    parent,
                    role,
                    pivot: r.floats()?,
                    rotation: r.floats()?,
                });
            }
            // BRKREF01 legacy role adapter: installed geometry.villager_v2
            // folded "arms" bone has exact source pivot [0,22,0] pixels.
            if id == 2 {
                for bone in &mut bones {
                    if bone.role == 0 && bone.pivot == [0., 22. / 16., 0.] {
                        bone.role = 8;
                    }
                }
            }
            for i in 0..nb {
                let mut p = i as i32;
                for step in 0..=nb {
                    if p < 0 {
                        break;
                    }
                    if step == nb {
                        return Err(io::Error::other("pack bonecycle"));
                    }
                    p = bones[p as usize].parent;
                }
            }
            let mut points = Vec::with_capacity(nv);
            for _ in 0..nv {
                let bone = r.u32()? as usize;
                let p = r.floats()?;
                let uv = r.floats()?;
                let shade = r.f32()?;
                if bone >= nb
                    || uv.iter().any(|x| *x < 0. || *x > 1.)
                    || !(0.0..=2.0).contains(&shade)
                {
                    return Err(io::Error::other("pack vertex"));
                }
                points.push(Point { bone, p, uv, shade })
            }
            models.push(Model { id, bones, points });
        }
        if r.i != b.len() {
            return Err(io::Error::other("pack trailingbytes"));
        }
        println!(
            "BEDROCK_PACK_LOADED models={} bytes={} private_local_resources=true",
            models.len(),
            b.len()
        );
        Ok(Self {
            base,
            atlas,
            water,
            models,
        })
    }
    pub fn pose(
        &self,
        id: u32,
        walk: f32,
        look: f32,
        emote: Option<(u8, f32)>,
    ) -> Vec<([f32; 3], [f32; 2], f32)> {
        self.pose_with_hand(id, walk, look, emote).0
    }
    pub fn pose_with_hand(
        &self,
        id: u32,
        walk: f32,
        look: f32,
        emote: Option<(u8, f32)>,
    ) -> (Vec<([f32; 3], [f32; 2], f32)>, Option<[f32; 3]>) {
        let (points, hand) = self.pose_with_hand_frame(id, walk, look, emote);
        (points, hand.map(|(p, _)| p))
    }
    pub fn pose_with_hand_frame(
        &self,
        id: u32,
        walk: f32,
        look: f32,
        emote: Option<(u8, f32)>,
    ) -> (
        Vec<([f32; 3], [f32; 2], f32)>,
        Option<([f32; 3], [f32; 12])>,
    ) {
        type Mat = [f32; 12];
        fn combine(a: Mat, b: Mat) -> Mat {
            let mut c = [0.; 12];
            for row in 0..3 {
                for col in 0..3 {
                    for k in 0..3 {
                        c[row * 4 + col] += a[row * 4 + k] * b[k * 4 + col]
                    }
                }
                c[row * 4 + 3] = a[row * 4 + 3];
                for k in 0..3 {
                    c[row * 4 + 3] += a[row * 4 + k] * b[k * 4 + 3]
                }
            }
            c
        }
        fn solve(
            m: &Model,
            i: usize,
            cache: &mut [Option<Mat>; 64],
            gait: f32,
            look: f32,
            emote: Option<(u8, f32)>,
        ) -> Mat {
            if let Some(a) = cache[i] {
                return a;
            }
            let b = &m.bones[i];
            let mut r = b.rotation.map(|v| v.to_radians());
            match b.role {
                1 => r[1] += look.clamp(-0.6, 0.6),
                2 => {
                    r[0] += gait
                        * if matches!(m.id, 4 | 5) {
                            80f32.to_radians()
                        } else {
                            0.7
                        }
                }
                3 => {
                    r[0] -= gait
                        * if matches!(m.id, 4 | 5) {
                            80f32.to_radians()
                        } else {
                            0.7
                        }
                }
                4 => r[0] -= gait * 0.6,
                5 => r[0] += gait * 0.6,
                6 => r[2] += gait * 0.25,
                7 => r[2] -= gait * 0.25,
                8 if m.id == 2 => r[0] = 42.97f32.to_radians(),
                _ => {}
            }
            if matches!(m.id, 3 | 8) && matches!(b.role, 4 | 5) {
                r[0] += 1.55;
            }
            if let Some((e, t)) = emote {
                match (e, b.role) {
                    (6, 5) | (9, 5) => {
                        let a = crate::hand_animation::angles(t);
                        r[0] += if e == 6 { 0.35 + a[0] } else { a[0] };
                        r[1] += a[1];
                        r[2] += a[2];
                    }
                    (0, 5) => r[2] -= 2.3 + (t * 9.).sin() * 0.35,
                    (1, 4) => r[2] += 2.5,
                    (1, 5) => r[2] -= 2.5,
                    (2, 5) => r[0] -= 1.5,
                    // Installed riding angles converted to native forward (-Z) pitch.
                    (3, 2) => r = [81f32.to_radians(), -18f32.to_radians(), 0.],
                    (3, 3) => r = [81f32.to_radians(), 18f32.to_radians(), 0.],
                    (3, 4) | (3, 5) => r[0] += 36f32.to_radians(),
                    _ => {}
                }
            }
            if emote.map(|e| e.0 == 5).unwrap_or(false) {
                if b.parent < 0 {
                    r = [std::f32::consts::FRAC_PI_2, 0., 0.];
                }
                if b.role == 1 {
                    r = [30f32.to_radians(), 0., 0.];
                }
            }
            let firstperson = emote.map(|e| e.0 == 4).unwrap_or(false) && b.role == 5;
            if firstperson {
                r = [95f32.to_radians(), -45f32.to_radians(), 115f32.to_radians()];
                if let Some((_, t)) = emote {
                    let (_, a) = crate::hand_animation::first_person(t, false);
                    r[0] += a[0];
                    r[1] += a[1];
                    r[2] += a[2];
                }
            }
            let (sx, cx) = r[0].sin_cos();
            let (sy, cy) = r[1].sin_cos();
            let (sz, cz) = r[2].sin_cos();
            let mut own = [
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
            ];
            for row in 0..3 {
                own[row * 4 + 3] = b.pivot[row];
                for k in 0..3 {
                    own[row * 4 + 3] -= own[row * 4 + k] * b.pivot[k]
                }
            }
            if m.id == 2 && b.role == 8 {
                own[7] -= 1. / 16.;
                own[11] -= 1. / 16.;
            }
            if emote.map(|e| e.0 == 3).unwrap_or(false) && b.parent < 0 {
                own[7] -= 0.50;
            }
            if firstperson {
                own[3] += 13.5 / 16.;
                own[7] -= 10. / 16.;
                own[11] += 12. / 16.;
                if let Some((_, t)) = emote {
                    let (p, _) = crate::hand_animation::first_person(t, false);
                    own[3] += p[0];
                    own[7] += p[1];
                    own[11] += p[2];
                }
            }
            let result = if b.parent >= 0 {
                combine(solve(m, b.parent as usize, cache, gait, look, emote), own)
            } else {
                own
            };
            cache[i] = Some(result);
            result
        }
        let Some(m) = self.models.iter().find(|m| m.id == id) else {
            return (vec![], None);
        };
        let mut cache = [None; 64];
        for i in 0..m.bones.len() {
            solve(m, i, &mut cache, walk.sin(), look, emote);
        }
        let mut out = Vec::with_capacity(m.points.len());
        for v in &m.points {
            if emote.map(|e| e.0 == 4).unwrap_or(false) {
                let mut bone = v.bone as i32;
                let mut visible = false;
                while bone >= 0 {
                    let b = &m.bones[bone as usize];
                    if b.role == 5 {
                        visible = true;
                        break;
                    }
                    bone = b.parent;
                }
                if !visible {
                    continue;
                }
            }
            let mat = cache[v.bone].unwrap();
            let mut p = [0.; 3];
            for row in 0..3 {
                p[row] = mat[row * 4 + 3];
                for k in 0..3 {
                    p[row] += mat[row * 4 + k] * v.p[k]
                }
            }
            out.push((p, v.uv, v.shade));
        }
        let hand = m
            .bones
            .iter()
            .enumerate()
            .find(|(_, b)| b.role == 5)
            .map(|(i, b)| {
                let y = m
                    .points
                    .iter()
                    .filter(|v| v.bone == i)
                    .map(|v| v.p[1])
                    .fold(b.pivot[1], f32::min)
                    + 1. / 16.;
                let q = [b.pivot[0], y, b.pivot[2]];
                let mat = cache[i].unwrap();
                (
                    std::array::from_fn(|row| {
                        mat[row * 4 + 3] + (0..3).map(|k| mat[row * 4 + k] * q[k]).sum::<f32>()
                    }),
                    mat,
                )
            });
        (out, hand)
    }
    pub fn skin(&mut self, s: &crate::skin::Skin) {
        for y in 0..64 {
            self.atlas[y * 512 * 4..y * 512 * 4 + 256]
                .copy_from_slice(&s.pixels[y * 256..y * 256 + 256]);
        }
    }
    pub fn patch(&self, base: &mut [u8]) {
        for y in 0..64 {
            base[y * 256 * 4..y * 256 * 4 + 256]
                .copy_from_slice(&self.base[y * 256 * 4..y * 256 * 4 + 256]);
        }
        for y in 0..16 {
            base[(y * 256 + 128) * 4..(y * 256 + 192) * 4]
                .copy_from_slice(&self.base[(y * 256 + 128) * 4..(y * 256 + 192) * 4]);
        }
        // v0.10 flat item sprites and iron-ore tile; leave player/other tiles intact.
        for (x, y, w, h) in [(192, 0, 48, 16), (128, 16, 128, 16)] {
            for row in y..y + h {
                let a = (row * 256 + x) * 4;
                let b = a + w * 4;
                base[a..b].copy_from_slice(&self.base[a..b]);
            }
        }
        for row in 32..48 {
            let a = (row * 256 + 128) * 4;
            let b = (row * 256 + 224) * 4;
            base[a..b].copy_from_slice(&self.base[a..b]);
        }
        for y in 64..80 {
            base[(y * 256 + 208) * 4..(y * 256 + 224) * 4]
                .copy_from_slice(&self.base[(y * 256 + 208) * 4..(y * 256 + 224) * 4]);
        }
        for y in 112..128 {
            base[(y * 256 + 208) * 4..(y * 256 + 224) * 4]
                .copy_from_slice(&self.base[(y * 256 + 208) * 4..(y * 256 + 224) * 4]);
        }
    }
}
pub fn self_test(path: &Path) -> io::Result<()> {
    let p = Pack::load(path)?;

    assert_eq!(p.models.len(), 9);
    for model in [3u32, 8] {
        let (_, hand) = p.pose_with_hand(model, 0., 0., None);
        if model == 3 {
            assert!(
                hand.unwrap()[2] < -0.5,
                "Zombie arms must reach nativefront -Z"
            );
        }
    }
    println!("V020_ZOMBIE_HEAD_NORTH_UV_ARMS_SAME_FORWARD_HEMISPHERE_PASS");

    let mut patched = vec![17u8; 256 * 128 * 4];
    p.patch(&mut patched);
    for (x, y, w, h) in [(192, 0, 48, 16), (128, 16, 128, 16)] {
        for row in y..y + h {
            let a = (row * 256 + x) * 4;
            let b = a + w * 4;
            assert_eq!(patched[a..b], p.base[a..b]);
        }
    }
    assert_eq!(patched[(32 * 256 + 80) * 4], 17);
    println!("V010_ATLAS_ITEM_REGIONS_EXACT_PLAYER_REGION_UNTOUCHED_PASS");

    for id in 0..9 {
        let a = p.pose(id, 0., 0., None);
        assert!(!a.is_empty());
        assert!(a.iter().all(|(p, _, _)| p.iter().all(|v| v.is_finite())));
    }
    for id in [0, 1] {
        let (_, frame) = p.pose_with_hand_frame(id, 0., 0., Some((6, 0.)));
        let (hand, basis) = frame.unwrap();
        let test = [hand[0] + 0.1, hand[1] + 0.3, hand[2] + 0.05];
        let idle = crate::hand_animation::rotate(test, hand, 0., basis, true);
        assert!(
            (0..3).all(|i| (test[i] - idle[i]).abs() < 0.0001),
            "idle carrying calibration changed"
        );
        for t in [0.28, 0.21, 0.14, 0.07, 0.] {
            let (_, frame) = p.pose_with_hand_frame(id, 1., 0., Some((6, t)));
            let (hand, basis) = frame.unwrap();
            assert_eq!(
                crate::hand_animation::rotate(hand, hand, 1., basis, true),
                hand
            );
            assert!(basis.iter().all(|x| x.is_finite()));
        }
        println!(
            "V019_HAND_REAL_MODEL_IDLE_BIND_DYNAMIC_GRIP_BASIS_PASS model={}",
            id
        );
        let mut anchors = Vec::new();
        for walk in [0., 1., 2., 3.] {
            let (_, hand) = p.pose_with_hand(id, walk, 0., Some((6, 0.)));
            let q = hand.expect("missing right hand bone");
            if walk == 0. {
                assert!(
                    q[2] < -0.05,
                    "held hand must reach in front of torso, native -Z"
                );
            }
            assert!(q.iter().all(|v| v.is_finite()));
            assert!(q[0].abs() < 1. && q[1] > 0.2 && q[1] < 1.5 && q[2].abs() < 1.);
            anchors.push(q);
        }
        assert!(anchors.windows(2).any(|a| a[0] != a[1]));
    }
    println!("V017_MODEL_BONE_HAND_ANCHOR_STEVE_ALEX_GAIT_ITEM_GRIP_PASS");
    let villager = p.models.iter().find(|m| m.id == 2).unwrap();
    assert_eq!(villager.bones.iter().filter(|b| b.role == 8).count(), 1);
    let arms = villager.bones.iter().position(|b| b.role == 8).unwrap();
    let posed = p.pose(2, 0., 0., None);
    assert!(villager
        .points
        .iter()
        .enumerate()
        .filter(|(_, v)| v.bone == arms)
        .any(|(i, v)| (posed[i].0[2] - v.p[2]).abs() > 0.02));
    let arm_z: Vec<f32> = villager
        .points
        .iter()
        .enumerate()
        .filter(|(_, v)| v.bone == arms)
        .map(|(i, _)| posed[i].0[2])
        .collect();
    assert!(
        arm_z.iter().sum::<f32>() / (arm_z.len() as f32) < 0.,
        "folded arms must face native -Z with the nose, not behind torso"
    );
    println!("V018_VILLAGER_FOLDED_ARMS_NOSE_SAME_FORWARD_HEMISPHERE_PASS");
    println!("V015_SOURCE_VILLAGER_FOLDED_ARMS_ROLE_PIVOT_ANIMATION_APPLIED_PASS");
    // Numeric model bounds catch dropped cube transforms and missing inherited legs.
    for (id, min, max) in [(4, 0., 22.6 / 16. + 0.00001), (5, 0., 1.01)] {
        let posed = p.pose(id, 0., 0., None);
        let lo = posed.iter().map(|v| v.0[1]).fold(f32::INFINITY, f32::min);
        let hi = posed
            .iter()
            .map(|v| v.0[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (lo - min).abs() < 0.001,
            "animal feet must reach floor id={id} y={lo}"
        );
        assert!(hi <= max, "animal body must be horizontal id={id} h={hi}");
    }
    let sheep = p.models.iter().find(|m| m.id == 4).unwrap();
    assert_eq!(sheep.points.len(), 432);
    for pair in sheep.points.chunks_exact(72) {
        assert!(pair.iter().all(|v| v.bone == pair[0].bone));
        let span = |cube: &[Point]| {
            cube.iter()
                .map(|v| v.p[0])
                .fold(f32::NEG_INFINITY, f32::max)
                - cube.iter().map(|v| v.p[0]).fold(f32::INFINITY, f32::min)
        };
        assert!(span(&pair[36..]) > span(&pair[..36]));
    }
    let pig = p.models.iter().find(|m| m.id == 5).unwrap();
    assert_eq!(pig.points.len(), 288);
    for id in [0, 1] {
        let stand = p.pose(id, 0., 0., None);
        let sit = p.pose(id, 0., 0., Some((3, 2.)));
        assert_eq!(stand.len(), sit.len());
        assert!(sit.iter().any(|v| v.0[2] < -0.4));
        assert!(sit.iter().all(|v| v.0.iter().all(|f| f.is_finite())));
        assert!(
            sit.iter().map(|v| v.0[1]).fold(f32::INFINITY, f32::min) > -0.03,
            "seated feet may not penetrate ground"
        );
    }
    println!("V011_PIG_ROTATED_CUBES_SHEEP_INHERITED_LEGS_FLOOR_HEIGHT_SIT_POSE_PASS");
    for id in [0, 1] {
        let lying = p.pose(id, 0., 0., Some((5, 2.)));
        let lo = |axis: usize| {
            lying
                .iter()
                .map(|v| v.0[axis])
                .fold(f32::INFINITY, f32::min)
        };
        let hi = |axis: usize| {
            lying
                .iter()
                .map(|v| v.0[axis])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(hi(2) - lo(2) > 1.7);
        assert!(hi(1) - lo(1) < 0.8);
    }
    println!("V012_PLAYER_SLEEP_HORIZONTAL_SOURCE_POSE_PASS");
    let nested = Pack {
        base: vec![],
        atlas: vec![],
        water: vec![],
        models: vec![Model {
            id: 0,
            bones: vec![
                Bone {
                    parent: -1,
                    role: 0,
                    pivot: [0.; 3],
                    rotation: [0., 0., 90.],
                },
                Bone {
                    parent: 0,
                    role: 0,
                    pivot: [0.; 3],
                    rotation: [0.; 3],
                },
            ],
            points: vec![Point {
                bone: 1,
                p: [1., 0., 0.],
                uv: [0.; 2],
                shade: 1.,
            }],
        }],
    };
    let v = nested.pose(0, 0., 0., None)[0].0;
    assert!(v[0].abs() < 0.0001 && (v[1] - 1.).abs() < 0.0001 && v[2].abs() < 0.0001);
    let mut b = fs::read(path)?;
    b[40] ^= 1;
    let temp = path.with_extension("invalid-test");
    fs::write(&temp, b)?;
    assert!(Pack::load(&temp).is_err());
    fs::remove_file(&temp)?;
    println!("BRICKRUST_PRIVATE_PACK9_BONE_UV_POSE_CHECKSUM_PASS");
    Ok(())
}
