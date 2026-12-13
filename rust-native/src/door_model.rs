//! Door state, paired hinges and panel bounds shared by world collision and rendering.
//! Keep hinge pairing distinct from activation: a pair does not imply toggling both doors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Door {
    pub facing: u8,
    pub open: bool,
    pub right_hinge: bool,
    pub upper: bool,
}
impl Door {
    pub fn encode(self) -> Result<u8, &'static str> {
        if self.facing > 3 {
            return Err("invalid facing");
        }
        Ok(self.facing
            | ((self.open as u8) << 2)
            | ((self.right_hinge as u8) << 3)
            | ((self.upper as u8) << 4))
    }
    pub fn decode(v: u8) -> Result<Self, &'static str> {
        if v > 31 {
            return Err("invalid door bits");
        }
        Ok(Self {
            facing: v & 3,
            open: v & 4 != 0,
            right_hinge: v & 8 != 0,
            upper: v & 16 != 0,
        })
    }
    pub fn toggle(&mut self) {
        self.open = !self.open
    }
    pub fn top(self) -> Self {
        Self {
            upper: true,
            ..self
        }
    }
    pub fn turn(self) -> f32 {
        if !self.open {
            0.
        } else if self.right_hinge {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        }
    }
    // Canonical leaf is at local z=0. Proposed native panel thickness 3/16 block.
    pub fn bounds(self) -> ([f32; 3], [f32; 3]) {
        const T: f32 = 3. / 16.;
        let (a, b) = if !self.open {
            ([0., 0., 0.], [1., 1., T])
        } else if self.right_hinge {
            ([1. - T, 0., 0.], [1., 1., 1.])
        } else {
            ([0., 0., 0.], [T, 1., 1.])
        };
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for x in [a[0], b[0]] {
            for z in [a[2], b[2]] {
                let q = rotate([x, z], self.facing);
                lo[0] = lo[0].min(q[0]);
                lo[2] = lo[2].min(q[1]);
                hi[0] = hi[0].max(q[0]);
                hi[2] = hi[2].max(q[1]);
            }
        }
        lo[1] = 0.;
        hi[1] = 1.;
        (lo, hi)
    }
    pub fn collides(self, cell: [i32; 3], min: [f32; 3], max: [f32; 3]) -> bool {
        let (a, b) = self.bounds();
        (0..3).all(|k| {
            max[k] > cell[k] as f32 + a[k] + 0.001 && min[k] < cell[k] as f32 + b[k] - 0.001
        })
    }
}
fn rotate(mut p: [f32; 2], n: u8) -> [f32; 2] {
    for _ in 0..n.min(3) {
        p = [1. - p[1], p[0]];
    }
    p
}
fn right(n: u8) -> [i32; 2] {
    match n {
        0 => [1, 0],
        1 => [0, 1],
        2 => [-1, 0],
        _ => [0, -1],
    }
}
/// Returns both leaves with opposite OUTER hinges for exactly two adjacent co-facing doors.
/// Caller must preserve atomicity, existing-pair ownership and overlap checks when integrating.
pub fn pair(a: ([i32; 3], Door), b: ([i32; 3], Door)) -> Option<(Door, Door)> {
    if a.1.facing > 3 || a.1.facing != b.1.facing || a.0[1] != b.0[1] || a.1.upper || b.1.upper {
        return None;
    }
    let r = right(a.1.facing);
    let d = [b.0[0] - a.0[0], b.0[2] - a.0[2]];
    if d == r {
        Some((
            Door {
                right_hinge: false,
                ..a.1
            },
            Door {
                right_hinge: true,
                ..b.1
            },
        ))
    } else if d == r.map(|v| -v) {
        Some((
            Door {
                right_hinge: true,
                ..a.1
            },
            Door {
                right_hinge: false,
                ..b.1
            },
        ))
    } else {
        None
    }
}
pub fn self_test() {
    for bits in 0..=255u8 {
        match Door::decode(bits) {
            Ok(d) => {
                assert_eq!(d.encode().unwrap(), bits);
                let (lo, hi) = d.bounds();
                for k in 0..3 {
                    assert!(lo[k] >= 0. && hi[k] <= 1. && lo[k] < hi[k]);
                }
                let mut t = d;
                t.toggle();
                t.toggle();
                assert_eq!(t, d);
                assert_eq!(d.top().bounds(), d.bounds());
            }
            Err(_) => assert!(bits > 31),
        }
    }
    for facing in 0..4 {
        let d = Door {
            facing,
            open: false,
            right_hinge: false,
            upper: false,
        };
        let p = [60, 10, 60];
        let r = right(facing);
        let q = [60 + r[0], 10, 60 + r[1]];
        let (mut a, mut b) = pair((p, d), (q, d)).unwrap();
        assert!(!a.right_hinge && b.right_hinge);
        let (rev_b, rev_a) = pair((q, d), (p, d)).unwrap();
        assert_eq!((a, b), (rev_a, rev_b));
        assert_eq!(a.bounds(), b.bounds());
        a.toggle();
        b.toggle();
        assert!(a.turn() * b.turn() < 0.);
        assert_ne!(a.bounds(), b.bounds());
        let center = [
            (p[0] + q[0]) as f32 * 0.5 + 0.5,
            10.5,
            (p[2] + q[2]) as f32 * 0.5 + 0.5,
        ];
        let min = center.map(|v| v - 0.2);
        let max = center.map(|v| v + 0.2);
        assert!(!a.collides(p, min, max) && !b.collides(q, min, max));
        let closed = b;
        a.toggle();
        assert_eq!(b, closed);
        assert!(pair((p, d), ([q[0], 11, q[2]], d)).is_none());
        assert!(pair(
            (p, d),
            (
                q,
                Door {
                    facing: (facing + 1) % 4,
                    ..d
                }
            )
        )
        .is_none());
    }
    println!(
        "V018_DOOR_FOUNDATION32STATES_4FACING_OUTERHINGES_ORDER_INDEPENDENT_OPEN_GAP_CODEC_PASS"
    );
}

impl crate::objects::Object {
    pub fn door(&self, upper: bool) -> Door {
        Door {
            facing: self.facing,
            open: self.flags & 1 != 0,
            right_hinge: self.flags & 2 != 0,
            upper,
        }
    }
}
impl crate::world::World {
    pub fn shape_collides(&self, id: u8, cell: [i32; 3], min: [f32; 3], max: [f32; 3]) -> bool {
        if matches!(id, 19 | 25 | 27 | 28) {
            if let Some(i) = self.object_at(cell) {
                let o = &self.objects[i];
                if o.kind == 19 {
                    return o.door(cell[1] > o.p[1]).collides(cell, min, max);
                }
            }
        }
        crate::content::collides(id, cell, min, max)
    }
}
pub fn world_test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::world::World;
    for facing in 0..4 {
        let mut w = crate::v010::arena();
        w.player = [
            50.,
            10.,
            50.,
            facing as f32 * std::f32::consts::FRAC_PI_2,
            0.,
        ];
        w.creative = true;
        let p = [60, 10, 60];
        let r = right(facing);
        let q = [60 + r[0], 10, 60 + r[1]];
        w.place_object(p, 19).unwrap();
        w.place_object(q, 19).unwrap();
        let a = w.object_at(p).unwrap();
        let b = w.object_at(q).unwrap();
        assert_eq!(w.objects[a].facing, facing);
        assert!(!w.objects[a].door(false).right_hinge && w.objects[b].door(false).right_hinge);
        w.toggle_door(a).unwrap();
        w.toggle_door(b).unwrap();
        assert_eq!(w.get(p[0], 11, p[2]), 28);
        assert_eq!(
            w.objects[a].door(false).turn(),
            -w.objects[b].door(false).turn()
        );
        if facing == 0 {
            let from = [60.5, 11., 59.5];
            let to = [60.5, 11., 61.5];
            assert!(w.visible(from, to));
            w.toggle_door(a).unwrap();
            assert!(!w.visible(from, to));
            w.toggle_door(a).unwrap();
        }
        let path = dir.join(format!("v018-doorpair{facing}.bin"));
        w.save(&path)?;
        let r = World::load(&path)?;
        assert_eq!(r.objects, w.objects);
        assert_eq!(r.blocks, w.blocks);
        std::fs::remove_file(&path)?; // Only this test's freshly generated scratch save.
    }
    let p = dir.join("actual-v12.bin");
    if p.exists() {
        let bytes = std::fs::read(&p)?;
        let mut w = World::load(&p)?;
        assert_eq!(w.loaded_version, 12);
        let old = (
            w.bag.clone(),
            w.economy.clone(),
            w.containers.clone(),
            w.actors.clone(),
            w.blocks.clone(),
        );
        w.save(&p)?;
        assert_eq!(std::fs::read(p.with_extension("v12-backup.bin"))?, bytes);
        let r = World::load(&p)?;
        assert_eq!((r.bag, r.economy, r.containers, r.actors, r.blocks), old);
        std::fs::remove_file(&p)?; // Keep byte-exact backup; release the rewritten scratch copy.
    }
    println!("V018_WORLD_DOOR_PAIR4FACING_HINGE_TOGGLE_SAVE13_REOPEN_V12BACKUP_PASS");
    Ok(())
}
