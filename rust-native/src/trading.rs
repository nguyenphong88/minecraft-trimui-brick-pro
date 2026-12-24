//! Source-pinned native profession/jobsite slice; full Bedrock economy/POI parity remains open.
use crate::{
    bag::Stack,
    world::{World, X, Y, Z},
};
pub const EMERALD: u16 = 39;
pub const LEGACY_BYTES: usize = 109;
pub const BYTES: usize = 29 + 29 * crate::actors::MAX_ACTORS;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Trader {
    pub xp: u16,
    pub uses: [u8; 3],
    pub restocks: u8,
    pub window: u8,
    pub profession: u8,
    pub locked: bool,
    pub choice: u8,
    pub job: Option<[i32; 3]>,
    pub cooldown: f32,
    pub work: f32,
    pub identity: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Economy {
    pub enabled: bool,
    pub day: u32,
    pub clock: f32,
    pub scan: f32,
    pub traders: [Trader; crate::actors::MAX_ACTORS],
}
impl Default for Economy {
    fn default() -> Self {
        Self {
            enabled: false,
            day: 0,
            clock: 0.,
            scan: 0.,
            traders: [Trader::default(); crate::actors::MAX_ACTORS],
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub input: u16,
    pub cost: u16,
    pub output: Stack,
    pub xp: u16,
    pub max: u8,
    pub unlock: u16,
}
const fn offer(
    input: u16,
    cost: u16,
    out: u16,
    count: u16,
    wear: u16,
    xp: u16,
    max: u8,
    unlock: u16,
) -> Offer {
    Offer {
        input,
        cost,
        output: Stack {
            id: out,
            count,
            wear,
        },
        xp,
        max,
        unlock,
    }
}
pub const OFFERS: [Offer; 3] = [
    offer(14, 15, 39, 1, 0, 2, 16, 0),
    offer(39, 1, 242, 1, 100, 1, 12, 0),
    offer(37, 4, 39, 1, 0, 10, 12, 10),
];
pub fn profession_name(p: u8) -> &'static str {
    match p {
        1 => "TOOLSMITH",
        2 => "FLETCHER",
        3 => "SHEPHERD",
        4 => "BAKER",
        5 => "MASON",
        6 => "HERBALIST",
        _ => "UNEMPLOYED",
    }
}
pub fn job_profession(id: u8) -> u8 {
    match id {
        47 => 1,
        48 => 2,
        49 => 3,
        95 => 4,
        96 => 5,
        97 => 6,
        _ => 0,
    }
}
pub fn offers(t: &Trader) -> Option<[Offer; 3]> {
    Some(match t.profession {
        1 => {
            let mut a = OFFERS;
            if t.choice == 1 {
                a[1].output = Stack {
                    id: 241,
                    count: 1,
                    wear: 140,
                };
            }
            a
        }
        4 => [
            offer(66, 8, 39, 1, 0, 3, 12, 0),
            offer(39, 1, 175, 3, 0, 2, 8, 0),
            offer(39, 1, 173, 4, 0, 3, 8, 10),
        ],
        6 => [
            offer(66, 5, 187, 6, 0, 6, 12, 0),
            offer(39, 1, 188, 4, 0, 4, 8, 0),
            offer(39, 2, 191, 1, 0, 2, 8, 10),
        ],
        5 => [
            offer(12, 12, 39, 1, 0, 3, 12, 0),
            offer(39, 1, 161, 6, 0, 2, 8, 0),
            offer(171, 1, 81, 4, 0, 3, 8, 10),
        ],
        2 => [
            offer(15, 32, 39, 1, 0, 2, 16, 0),
            offer(39, 1, 36, 16, 0, 1, 12, 0),
            offer(70, 26, 39, 1, 0, 10, 12, 10),
        ],
        3 => [
            offer(29, 18, 39, 1, 0, 2, 16, 0),
            offer(83, 12, 39, 1, 0, 10, 16, 10),
            offer(39, 1, 29, 1, 0, 5, 16, 10),
        ],
        _ => return None,
    })
}
fn hash(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325, |h, v| {
        (h ^ *v as u64).wrapping_mul(0x100000001b3)
    })
}
impl Economy {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.clock.is_finite()
            || !(0. ..600.).contains(&self.clock)
            || !self.scan.is_finite()
            || !(0. ..=0.5).contains(&self.scan)
            || self.day > 1_000_000_000
        {
            return Err("invalid economy clock");
        }
        let mut claims = std::collections::BTreeSet::new();
        for t in &self.traders {
            if let Some(p) = t.job {
                if !claims.insert(p) {
                    return Err("duplicate job claim");
                }
            }

            if t.profession > 6
                || t.choice > 1
                || t.xp > 10000
                || t.restocks > 2
                || t.window > 2
                || !t.cooldown.is_finite()
                || !(0. ..=10.).contains(&t.cooldown)
                || !t.work.is_finite()
                || !(0. ..=12.5).contains(&t.work)
            {
                return Err("invalid trader state");
            }
            if let Some(p) = t.job {
                if p[0] < 0
                    || p[0] >= X
                    || p[1] < 1
                    || p[1] >= Y
                    || p[2] < 0
                    || p[2] >= Z
                    || t.profession == 0
                {
                    return Err("invalid jobsite");
                }
            }
            if let Some(a) = offers(t) {
                if t.uses.iter().zip(a).any(|(n, o)| *n > o.max) {
                    return Err("invalid trader stock");
                }
            } else if t.xp != 0 || t.uses != [0; 3] || t.locked {
                return Err("unemployed trade state");
            }
        }
        if !self.enabled
            && (self.day != 0
                || self.clock != 0.
                || self.scan != 0.
                || self.traders != [Trader::default(); crate::actors::MAX_ACTORS])
        {
            return Err("disabled economy state");
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut b = b"BRKTRD02".to_vec();
        b.push(self.enabled as u8);
        b.extend(self.day.to_le_bytes());
        b.extend(self.clock.to_le_bytes());
        b.extend(self.scan.to_le_bytes());
        for t in self.traders {
            b.extend(t.xp.to_le_bytes());
            b.extend(t.uses);
            b.extend([
                t.restocks,
                t.window,
                t.profession,
                t.locked as u8,
                t.choice,
                t.job.is_some() as u8,
            ]);
            for v in t.job.unwrap_or([0; 3]) {
                b.extend((v as u16).to_le_bytes());
            }
            b.extend(t.cooldown.to_le_bytes());
            b.extend(t.work.to_le_bytes());
            b.extend(t.identity.to_le_bytes());
        }
        let h = hash(&b);
        b.extend(h.to_le_bytes());
        assert_eq!(b.len(), BYTES);
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() == LEGACY_BYTES && &b[..8] == b"BRKTRD01" {
            if b[8] > 1 || hash(&b[..101]) != u64::from_le_bytes(b[101..].try_into().unwrap()) {
                return Err("invalid legacy economy");
            }
            let mut e = Self {
                enabled: b[8] != 0,
                day: u32::from_le_bytes(b[9..13].try_into().unwrap()),
                clock: f32::from_le_bytes(b[13..17].try_into().unwrap()),
                ..Self::default()
            };
            for i in 0..12 {
                let p = 17 + i * 7;
                let xp = u16::from_le_bytes(b[p..p + 2].try_into().unwrap());
                let uses: [u8; 3] = b[p + 2..p + 5].try_into().unwrap();
                if uses.iter().zip([6, 3, 5]).any(|(n, m)| *n > m) {
                    return Err("legacy stock");
                };
                e.traders[i] = Trader {
                    xp,
                    uses,
                    restocks: b[p + 5],
                    window: b[p + 6],
                    profession: if e.enabled { 1 } else { 0 },
                    locked: xp > 0 || uses != [0; 3],
                    ..Trader::default()
                };
            }
            e.validate()?;
            return Ok(e);
        }
        if ![BYTES, 725, 377].contains(&b.len())
            || &b[..8] != b"BRKTRD02"
            || b[8] > 1
            || hash(&b[..b.len() - 8]) != u64::from_le_bytes(b[b.len() - 8..].try_into().unwrap())
        {
            return Err("invalid economy codec");
        }
        let mut e = Self {
            enabled: b[8] != 0,
            day: u32::from_le_bytes(b[9..13].try_into().unwrap()),
            clock: f32::from_le_bytes(b[13..17].try_into().unwrap()),
            scan: f32::from_le_bytes(b[17..21].try_into().unwrap()),
            ..Self::default()
        };
        for i in 0..(b.len() - 29) / 29 {
            let p = 21 + i * 29;
            if b[p + 8] > 1 || b[p + 10] > 1 {
                return Err("invalid trader flags");
            };
            let coords = std::array::from_fn(|k| {
                u16::from_le_bytes(b[p + 11 + k * 2..p + 13 + k * 2].try_into().unwrap()) as i32
            });
            if b[p + 10] == 0 && coords != [0; 3] {
                return Err("noncanonical absent job");
            };
            e.traders[i] = Trader {
                xp: u16::from_le_bytes(b[p..p + 2].try_into().unwrap()),
                uses: b[p + 2..p + 5].try_into().unwrap(),
                restocks: b[p + 5],
                window: b[p + 6],
                profession: b[p + 7],
                locked: b[p + 8] != 0,
                choice: b[p + 9],
                job: if b[p + 10] != 0 { Some(coords) } else { None },
                cooldown: f32::from_le_bytes(b[p + 17..p + 21].try_into().unwrap()),
                work: f32::from_le_bytes(b[p + 21..p + 25].try_into().unwrap()),
                identity: u32::from_le_bytes(b[p + 25..p + 29].try_into().unwrap()),
            };
        }
        e.validate()?;
        let mut jobs = std::collections::BTreeSet::new();
        for t in &e.traders {
            if let Some(p) = t.job {
                if !jobs.insert(p) {
                    return Err("duplicate job claim");
                }
            }
        }
        Ok(e)
    }
}
impl World {
    pub fn enable_economy(&mut self) {
        if !self.economy.enabled {
            self.economy.enabled = true;
            self.economy.clock = self.game_time.rem_euclid(600.);
            self.dirty = true;
        }
    }
    pub fn trader_status(&self, i: usize, row: usize) -> Result<(), &'static str> {
        let a = self.actors.get(i).ok_or("NO VILLAGER")?;
        if a.kind != 2 || a.health == 0 {
            return Err("NO VILLAGER");
        };
        if crate::mobs::distance(a.pos, [self.player[0], self.player[1], self.player[2]]) > 4. {
            return Err("VILLAGER TOO FAR");
        };
        if !self.visible(
            [a.pos[0], a.pos[1] + 1.5, a.pos[2]],
            [self.player[0], self.player[1] + 1., self.player[2]],
        ) {
            return Err("VILLAGER BLOCKED");
        }
        let t = self.economy.traders.get(i).ok_or("NO VILLAGER")?;
        let a = offers(t).ok_or("PLACE A BED AND JOBSITE")?;
        let o = a.get(row).ok_or("UNKNOWN OFFER")?;
        if t.xp < o.unlock {
            return Err("APPRENTICE: NEED 10 XP");
        };
        if t.uses[row] >= o.max {
            return Err("SOLD OUT - WORK AT JOBSITE");
        };
        Ok(())
    }
    pub fn economy_trade(&mut self, i: usize, row: usize) -> Result<&'static str, &'static str> {
        if !self.economy.enabled || !self.bag.enabled {
            return Err("ECONOMY NOT READY");
        };
        self.trader_status(i, row)?;
        let o = offers(&self.economy.traders[i]).unwrap()[row];
        let mut b = self.bag.clone();
        b.take(o.input, o.cost)?;
        b.add(o.output)?;
        b.validate()?;
        self.bag = b;
        let t = &mut self.economy.traders[i];
        t.uses[row] += 1;
        t.xp = t.xp.saturating_add(o.xp).min(10000);
        t.locked = true;
        let (prof, xp) = (t.profession, t.xp);
        self.sync_bag();
        self.dirty = true;
        println!(
            "ECONOMY_TRADE actor={} profession={} row={} xp={}",
            i, prof, row, xp
        );
        Ok("TRADE COMPLETE")
    }
    pub fn village_bed_near(&self, p: [f32; 3]) -> bool {
        self.objects.iter().any(|o| {
            o.kind == 18
                && (o.p[0] as f32 - p[0]).hypot(o.p[2] as f32 - p[2]) <= 32.
                && (o.p[1] as f32 - p[1]).abs() < 8.
        })
    }
    pub fn job_valid(&self, t: &Trader) -> bool {
        t.job
            .map(|p| job_profession(self.get(p[0], p[1], p[2])) == t.profession)
            .unwrap_or(false)
    }
    pub fn work_time(&self) -> bool {
        let tick = self.game_time.rem_euclid(600.) * 40.;
        (0. ..8000.).contains(&tick) || (10000. ..11000.).contains(&tick)
    }
    pub fn work_target(&self, i: usize, pos: [f32; 3]) -> Option<[f32; 3]> {
        let t = self.economy.traders.get(i)?;
        if !self.work_time() || !self.job_valid(t) || !self.village_bed_near(pos) {
            return None;
        }
        let p = t.job?;
        if self.raining
            && !self.sheltered([p[0] as f32 + 0.5, p[1] as f32 + 1.1, p[2] as f32 + 0.5])
            && t.work > 5.
        {
            return None;
        }
        if self.raining
            && t.work == 0.
            && !self.sheltered([p[0] as f32 + 0.5, p[1] as f32 + 1.1, p[2] as f32 + 0.5])
        {
            return None;
        }
        let mut options = Vec::new();
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = [
                p[0] as f32 + dx as f32 + 0.5,
                p[1] as f32,
                p[2] as f32 + dz as f32 + 0.5,
            ];
            if !crate::actors::solid(self, q, 0.3, 1.9)
                && crate::actors::solid(self, [q[0], q[1] - 0.1, q[2]], 0.3, 0.05)
            {
                options.push(q);
            }
        }
        options.into_iter().min_by(|a, b| {
            crate::mobs::distance(*a, pos).total_cmp(&crate::mobs::distance(*b, pos))
        })
    }
    pub fn tick_economy(&mut self, dt: f32) {
        if !self.economy.enabled || !dt.is_finite() {
            return;
        }
        let dt = dt.clamp(0., 0.05);
        let now = self.game_time.rem_euclid(600.);
        if now + 0.1 < self.economy.clock {
            self.economy.day = self.economy.day.saturating_add(1).min(1_000_000_000);
            for t in &mut self.economy.traders {
                t.restocks = 0;
                t.window = 0;
            }
        }
        self.economy.clock = now;
        self.economy.scan = (self.economy.scan - dt).max(0.);
        let sense = self.economy.scan == 0.;
        if sense {
            self.economy.scan = 0.5;
        }
        for i in 0..self.actors.len().min(crate::actors::MAX_ACTORS) {
            let a = self.actors[i].clone();
            if a.kind != 2 {
                continue;
            }
            let mut t = self.economy.traders[i];
            if t.identity == 0 {
                t.identity = (i + 1) as u32;
            }
            if !self.job_valid(&t) {
                t.job = None;
                t.work = 0.;
                if !t.locked {
                    t.profession = 0;
                    t.xp = 0;
                    t.uses = [0; 3];
                }
            }
            if a.health == 0 {
                t.job = None;
                t.work = 0.;
                self.economy.traders[i] = t;
                continue;
            }
            if sense && t.job.is_none() && self.village_bed_near(a.pos) {
                let mut sites: Vec<_> = self
                    .job_sites
                    .iter()
                    .filter(|(p, id)| {
                        (!t.locked || job_profession(*id) == t.profession)
                            && (p[0] as f32 + 0.5 - a.pos[0]).hypot(p[2] as f32 + 0.5 - a.pos[2])
                                <= 16.
                            && (p[1] as f32 - a.pos[1]).abs() <= 3.
                            && !self
                                .economy
                                .traders
                                .iter()
                                .enumerate()
                                .any(|(j, b)| j != i && b.job == Some(*p))
                    })
                    .copied()
                    .collect();
                sites.sort_by(|a, b| {
                    let d = |p: [i32; 3]| {
                        crate::mobs::distance(p.map(|v| v as f32 + 0.5), self.actors[i].pos)
                    };
                    d(a.0).total_cmp(&d(b.0)).then(a.0.cmp(&b.0))
                });
                if let Some((p, id)) = sites.first() {
                    if !t.locked {
                        t.profession = job_profession(*id);
                        t.choice = ((self.seed ^ t.identity as u64) & 1) as u8;
                        t.uses = [0; 3];
                    }
                    t.job = Some(*p);
                    self.dirty = true;
                    println!(
                        "JOB_CLAIM actor={} profession={} p={:?}",
                        i, t.profession, p
                    );
                }
            }
            t.cooldown = (t.cooldown - dt).max(0.);
            if t.work > 0. {
                t.work = (t.work - dt).max(0.);
                if t.work == 0. {
                    t.cooldown = 10.;
                }
            }
            self.economy.traders[i] = t;
            let target = self.work_target(i, a.pos);
            if target.is_none() && t.work > 5. {
                self.economy.traders[i].work = 0.;
                self.economy.traders[i].cooldown = 10.;
                continue;
            }
            let threatened = self.actors.iter().any(|b| {
                b.health > 0 && matches!(b.kind, 3 | 8) && crate::mobs::distance(b.pos, a.pos) < 8.
            });
            if let Some(q) = target {
                let job = t.job.unwrap();
                let visible = self.visible(
                    [a.pos[0], a.pos[1] + 1.5, a.pos[2]],
                    [
                        job[0] as f32 + 0.5,
                        job[1] as f32 + 1.1,
                        job[2] as f32 + 0.5,
                    ],
                );
                if !threatened
                    && crate::mobs::distance(q, a.pos) < 0.7
                    && visible
                    && t.cooldown == 0.
                    && t.work == 0.
                {
                    let t = &mut self.economy.traders[i];
                    t.work = 12.5;
                    if t.uses != [0; 3] && t.restocks < 2 {
                        t.uses = [0; 3];
                        t.restocks += 1;
                        self.dirty = true;
                        println!(
                            "JOB_WORK_RESUPPLY actor={} day={} restocks={}",
                            i, self.economy.day, t.restocks
                        );
                    }
                }
            }
        }
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    let mut w = crate::v010::arena();
    w.player = [60.5, 10., 64., 0., 0.];
    w.actors = vec![World::generate(4040).actors[6].clone()];
    let a = &mut w.actors[0];
    a.kind = 2;
    a.health = 20;
    a.pos = [60.5, 10., 61.5];
    w.enable_economy();
    w.game_time = 100.;
    w.tick_economy(0.05);
    assert_eq!(w.economy.traders[0].profession, 0);
    w.set(61, 10, 61, 47);
    w.tick_economy(0.05);
    assert!(w.economy.traders[0].job.is_none());
    w.creative = true;
    w.place_object([64, 10, 60], 18).unwrap();
    w.economy.scan = 0.;
    w.tick_economy(0.05);
    assert_eq!(w.economy.traders[0].profession, 1);
    w.economy.traders[0].choice = 0;
    w.bag.slots.fill(Stack::default());
    w.bag.cursor = Stack::default();
    w.bag
        .add(Stack {
            id: 14,
            count: 240,
            wear: 0,
        })
        .unwrap();
    w.sync_bag();
    for _ in 0..16 {
        w.economy_trade(0, 0).unwrap();
    }
    let snap = w.bag.clone();
    assert!(w.economy_trade(0, 0).is_err());
    assert_eq!(w.bag, snap);
    assert_eq!(w.economy.traders[0].xp, 32);
    let path = dir.join("v018-jobs.bin");
    w.save(&path)?;
    let mut r = World::load(&path)?;
    assert_eq!(r.economy, w.economy);
    assert_eq!(r.bag, w.bag);
    assert_eq!(r.job_sites, w.job_sites);
    r.economy.traders[0].work = 0.;
    r.economy.traders[0].cooldown = 0.;
    r.tick_economy(0.05);
    assert_eq!(r.economy.traders[0].restocks, 1);
    assert_eq!(r.economy.traders[0].uses, [0; 3]);
    r.economy.traders[0].uses[0] = 1;
    r.tick_economy(0.05);
    assert_eq!(r.economy.traders[0].uses[0], 1);
    r.economy.traders[0].work = 0.;
    r.economy.traders[0].cooldown = 0.;
    r.tick_economy(0.05);
    assert_eq!(r.economy.traders[0].restocks, 2);
    r.economy.traders[0].uses[0] = 1;
    r.economy.traders[0].work = 0.;
    r.economy.traders[0].cooldown = 0.;
    r.tick_economy(0.05);
    assert_eq!(r.economy.traders[0].uses[0], 1);
    r.set(61, 10, 61, 0);
    r.tick_economy(0.05);
    assert!(r.economy.traders[0].job.is_none());
    assert_eq!(r.economy.traders[0].profession, 1);
    r.set(61, 10, 61, 48);
    r.economy.scan = 0.;
    r.tick_economy(0.05);
    assert!(r.economy.traders[0].job.is_none());
    r.set(61, 10, 61, 47);
    r.economy.scan = 0.;
    r.tick_economy(0.05);
    assert_eq!(r.economy.traders[0].job, Some([61, 10, 61]));
    for prof in [2, 3] {
        let mut t = r.economy.traders[0];
        t.profession = prof;
        t.job = None;
        t.uses = [0; 3];
        assert!(offers(&t).is_some());
        let o = offers(&t).unwrap()[0];
        r.economy.traders[0] = t;
        r.bag.slots.fill(Stack::default());
        r.bag.cursor = Stack::default();
        r.bag
            .add(Stack {
                id: o.input,
                count: o.cost,
                wear: 0,
            })
            .unwrap();
        r.sync_bag();
        r.economy_trade(0, 0).unwrap();
        assert_eq!(r.bag.total(39), 1);
    }
    let good = r.economy.encode().unwrap();
    assert_eq!(Economy::decode(&good).unwrap(), r.economy);
    for i in 0..good.len() {
        let mut b = good.clone();
        b[i] ^= 1;
        assert!(Economy::decode(&b).is_err());
    }
    r.economy.traders[0].profession = 1;
    r.economy.traders[0].uses = [0; 3];
    r.bag.slots = [Stack {
        id: 3,
        count: 64,
        wear: 0,
    }; 36];
    r.bag.slots[0] = Stack {
        id: 39,
        count: 2,
        wear: 0,
    };
    r.bag.cursor = Stack::default();
    r.sync_bag();
    let snap = (r.bag.clone(), r.economy.clone());
    assert!(r.economy_trade(0, 1).is_err());
    assert_eq!((r.bag.clone(), r.economy.clone()), snap);
    std::fs::remove_file(path)?;
    let mut walking = crate::v010::arena();
    walking.actors = vec![World::generate(4040).actors[6].clone()];
    walking.actors[0].kind = 2;
    walking.actors[0].pos = [55.5, 10., 61.5];
    walking.player = [65.5, 10., 65.5, 0., 0.];
    walking.game_time = 100.;
    walking.enable_economy();
    walking.set(61, 10, 61, 47);
    walking.creative = true;
    walking.place_object([64, 10, 60], 18).unwrap();
    walking.tick_economy(0.05);
    walking.economy.traders[0].uses[0] = 1;
    assert_eq!(walking.economy.traders[0].restocks, 0);
    for _ in 0..900 {
        walking.tick(0.05);
        walking.tick_actors(0.05);
    }
    assert!(
        walking.actors[0].pos[0] > 59.5,
        "villager did not walk to work: {:?}",
        walking.actors[0].pos
    );
    assert_eq!(walking.economy.traders[0].restocks, 1);
    let mut second = walking.actors[0].clone();
    second.pos = [58.5, 10., 62.5];
    walking.actors.push(second);
    walking.economy.scan = 0.;
    walking.tick_economy(0.05);
    assert!(walking.economy.traders[1].job.is_none());
    walking.raining = true;
    walking.economy.traders[0].uses[0] = 1;
    walking.economy.traders[0].work = 0.;
    walking.economy.traders[0].cooldown = 0.;
    walking.tick_economy(0.05);
    assert_eq!(walking.economy.traders[0].uses[0], 1);
    println!("V018_REAL_VILLAGER_WALK_TO_OWN_JOB_EXCLUSIVE_CLAIM_RAIN_NO_REMOTE_RESTOCK_PASS");
    let t = &mut walking.economy.traders[0];
    t.work = 7.25;
    t.cooldown = 3.5;
    let partial = walking.economy.clone();
    assert_eq!(
        Economy::decode(&partial.encode().unwrap()).unwrap(),
        partial
    );
    let mut bad = partial.clone();
    bad.traders[1].profession = 1;
    bad.traders[1].job = bad.traders[0].job;
    assert!(bad.encode().is_err());
    walking.raining = false;
    walking.game_time = 1.;
    walking.tick_economy(0.05);
    assert_eq!(walking.economy.day, 1);
    assert_eq!(walking.economy.traders[0].restocks, 0);
    assert!((walking.economy.traders[0].cooldown - 3.45).abs() < 0.001);
    assert!((walking.economy.traders[0].work - 7.2).abs() < 0.001);
    println!("V018_PARTIAL_WORK_COOLDOWN_REOPEN_DUPLICATE_CLAIM_REJECT_DAY_RESET_PASS");

    let old = dir.join("actual-v11.bin");
    if old.exists() {
        let bytes = std::fs::read(&old)?;
        let mut w = World::load(&old)?;
        let pin = (
            w.blocks.clone(),
            w.bag.clone(),
            w.containers.clone(),
            w.actors.clone(),
        );
        w.enable_economy();
        w.save(&old)?;
        let r = World::load(&old)?;
        assert_eq!((r.blocks, r.bag, r.containers, r.actors), pin);
        assert_eq!(std::fs::read(old.with_extension("v11-backup.bin"))?, bytes);
        println!("V017_ACTUAL_V11_BYTEBACKUP_CHEST_FURNACE_BAG_ACTORS_PRESERVED_PASS");
    }
    println!("V018_PROFESSIONS3_JOB_CLAIM_BED_REQUIRED_WORK_RESUPPLY_COOLDOWN_TWICE_LOCK_LOSS_CODEC_TRADE_ROLLBACK_SAVE_REOPEN_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, name: &str) {
    if name == "reload" {
        w.enable_economy();
        w.economy.traders[0].profession = 1;
        w.economy.traders[0].locked = true;
        return;
    }
    w.blocks.fill(0);
    for x in 48..78 {
        for z in 48..78 {
            w.set(x, 9, z, 3);
        }
    }
    w.player = [60.5, 10., 65.5, 0., 0.];
    w.game_time = 350.;
    w.bag = crate::bag::Bag::default();
    w.bag.enabled = true;
    let mut a = w.actors[6].clone();
    a.kind = 2;
    a.health = 20;
    a.pos = [60.5, 10., 62.5];
    a.yaw = std::f32::consts::PI;
    a.cooldown = 0.;
    w.actors = vec![a];
    w.enable_economy();
    w.economy.traders[0].profession = 1;
    w.economy.traders[0].locked = true;
    let st = |id, count| Stack { id, count, wear: 0 };
    match name {
        "buy" => w.bag.add(st(39, 2)).unwrap(),
        "locked" => w.bag.add(st(37, 8)).unwrap(),
        "unlocked" => {
            w.bag.add(st(37, 8)).unwrap();
            w.economy.traders[0].xp = 10;
        }
        "soldout" => {
            w.bag.add(st(14, 30)).unwrap();
            w.economy.traders[0].uses[0] = 16;
        }
        "full" => {
            w.bag.slots = [st(3, 64); 36];
            w.bag.slots[0] = st(14, 30);
        }
        "aiwall" => {
            w.actors[0].kind = 3;
            w.actors[0].pos = [57.5, 10., 61.5];
            w.actors[0].yaw = 0.;
            w.player = [65.5, 10., 62.5, -std::f32::consts::FRAC_PI_2, 0.];
            w.routes[0].memory = 6.;
            w.routes[0].last = [65.5, 10., 62.5];
            for z in 59..64 {
                for y in 10..13 {
                    w.set(61, y, z, 3);
                }
            }
        }
        _ => w.bag.add(st(14, 30)).unwrap(),
    }
    w.sync_bag();
    w.dirty = true;
    println!("V017_TRADE_FIXTURE {}", name);
}
