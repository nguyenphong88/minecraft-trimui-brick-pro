//! Next consolidated milestone foundation; NOT connected to runtime objects/UI yet.
//! Never write a sidecar over user worlds. Integration needs a versioned world codec.
use crate::bag::{limit, valid, Stack};
fn check(s: Stack) -> Result<(), &'static str> {
    if !valid(s)
        || s.count > limit(s.id)
        || s.count > 0 && !crate::registry::valid_wear(s.id, s.wear)
    {
        Err("INVALID STACK")
    } else {
        Ok(())
    }
}
pub fn move_stack(
    source: &mut Stack,
    destination: &mut [Stack],
    max: u16,
) -> Result<u16, &'static str> {
    check(*source)?;
    for s in destination.iter() {
        check(*s)?;
    }
    if source.count == 0 {
        return Err("EMPTY SOURCE");
    }
    let mut staged = destination.to_vec();
    let mut left = source.count.min(max);
    let requested = left;
    for s in &mut staged {
        if s.id == source.id && s.wear == source.wear {
            let n = (limit(s.id) - s.count).min(left);
            s.count += n;
            left -= n;
        }
    }
    for s in &mut staged {
        if left == 0 {
            break;
        }
        if s.count == 0 {
            let n = limit(source.id).min(left);
            *s = Stack {
                count: n,
                ..*source
            };
            left -= n;
        }
    }
    let moved = requested - left;
    if moved == 0 {
        return Err("DESTINATION FULL");
    }
    destination.copy_from_slice(&staged);
    source.count -= moved;
    if source.count == 0 {
        *source = Stack::default();
    }
    Ok(moved)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Chest {
    pub slots: [Stack; 27],
    pub legacy_overflow: Vec<Stack>,
}
impl Default for Chest {
    fn default() -> Self {
        Self {
            slots: [Stack::default(); 27],
            legacy_overflow: Vec::new(),
        }
    }
}
impl Chest {
    pub fn from_legacy(counts: &[u16; 32]) -> Result<Self, &'static str> {
        if counts[0] != 0 {
            return Err("LEGACY AIR COUNT");
        }
        let mut c = Self::default();
        for (id, count) in counts.iter().copied().enumerate().skip(1) {
            if count == 0 {
                continue;
            }
            if count > 999 {
                return Err("LEGACY COUNT RANGE");
            }
            let mut source = Stack {
                id: id as u16,
                count: count.min(limit(id as u16)),
                wear: 0,
            };
            if limit(source.id) == 0 || !crate::registry::valid_wear(source.id, 0) {
                return Err("UNSUPPORTED LEGACY ITEM");
            }
            let mut remaining = count;
            while remaining > 0 {
                source = Stack {
                    id: id as u16,
                    count: remaining.min(limit(id as u16)),
                    wear: 0,
                };
                let before = source.count;
                let _ = move_stack(&mut source, &mut c.slots, before);
                let moved = before - source.count;
                remaining -= moved;
                if source.count > 0 {
                    c.legacy_overflow.push(source);
                    remaining -= source.count;
                }
            }
        }
        c.validate()?;
        Ok(c)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.legacy_overflow.len() > 4096 {
            return Err("OVERFLOW BOUND");
        }
        for s in self.slots.iter().chain(self.legacy_overflow.iter()) {
            check(*s)?;
        }
        if self.legacy_overflow.iter().any(|s| s.count == 0) {
            return Err("EMPTY OVERFLOW");
        };
        Ok(())
    }
    pub fn reclaim(&mut self) -> Result<(), &'static str> {
        self.validate()?;
        for s in &mut self.legacy_overflow {
            let _ = move_stack(s, &mut self.slots, u16::MAX);
        }
        self.legacy_overflow.retain(|s| s.count > 0);
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut out = b"BRKCHS01".to_vec();
        out.extend_from_slice(&27u16.to_le_bytes());
        out.extend_from_slice(&(self.legacy_overflow.len() as u16).to_le_bytes());
        for s in self.slots.iter().chain(self.legacy_overflow.iter()) {
            for n in [s.id, s.count, s.wear] {
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        let sum = crate::world::checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        Ok(out)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() < 20
            || &b[..8] != b"BRKCHS01"
            || u16::from_le_bytes(b[8..10].try_into().unwrap()) != 27
        {
            return Err("CHEST HEADER");
        }
        let count = u16::from_le_bytes(b[10..12].try_into().unwrap()) as usize;
        if count > 4096 || b.len() != 20 + (27 + count) * 6 {
            return Err("CHEST SIZE");
        }
        if crate::world::checksum(&b[..b.len() - 8])
            != u64::from_le_bytes(b[b.len() - 8..].try_into().unwrap())
        {
            return Err("CHEST CHECKSUM");
        }
        let mut c = Self::default();
        c.legacy_overflow.resize(count, Stack::default());
        for (i, s) in c
            .slots
            .iter_mut()
            .chain(c.legacy_overflow.iter_mut())
            .enumerate()
        {
            let o = 12 + i * 6;
            *s = Stack {
                id: u16::from_le_bytes(b[o..o + 2].try_into().unwrap()),
                count: u16::from_le_bytes(b[o + 2..o + 4].try_into().unwrap()),
                wear: u16::from_le_bytes(b[o + 4..o + 6].try_into().unwrap()),
            };
        }
        c.validate()?;
        Ok(c)
    }
}
// Integer20Hz foundation avoids float drift: regular smelting200ticks, coal1600ticks.
// Fuel timings reference MinecraftWiki/Furnace; full Bedrock runtime oracle remains NOT TESTED.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Furnace {
    pub input: Stack,
    pub fuel: Stack,
    pub output: Stack,
    pub burn: u16,
    pub cook: u16,
}
pub(crate) fn smelt(id: u16) -> Option<u16> {
    match id {
        44 => Some(37),
        125 => Some(85),
        5 => Some(92),
        12 => Some(3),
        4 => Some(51),
        71 => Some(72),
        30 => Some(74),
        73 => Some(97),
        93 => Some(94),
        95 => Some(96),
        76 => Some(89),
        193 => Some(194),
        198 => Some(213),
        260 => Some(261),
        263 => Some(264),
        _ => None,
    }
}
impl Furnace {
    pub fn validate(&self) -> Result<(), &'static str> {
        for s in [self.input, self.fuel, self.output] {
            check(s)?;
        }
        if self.burn > 20000 || self.cook >= 200 {
            return Err("FURNACE TIMER");
        };
        Ok(())
    }
    pub fn can_smelt(&self) -> bool {
        self.input.count > 0
            && smelt(self.input.id).is_some_and(|id| {
                self.output.count == 0
                    || self.output.id == id
                        && self.output.wear == 0
                        && self.output.count < limit(id)
            })
    }
    pub fn insert(
        &mut self,
        slot: usize,
        source: &mut Stack,
        max: u16,
    ) -> Result<u16, &'static str> {
        self.validate()?;
        check(*source)?;
        let target = match slot {
            0 if smelt(source.id).is_some() => &mut self.input,
            1 if crate::production::fuel_ticks(source.id).is_some() => &mut self.fuel,
            2 => return Err("OUTPUT TAKE ONLY"),
            _ => return Err("ITEM NOT ACCEPTED"),
        };
        move_stack(source, std::slice::from_mut(target), max)
    }
    pub fn tick(&mut self) -> Result<bool, &'static str> {
        self.validate()?;
        if self.burn == 0
            && self.can_smelt()
            && crate::production::fuel_ticks(self.fuel.id).is_some()
            && self.fuel.count > 0
        {
            let duration = crate::production::fuel_ticks(self.fuel.id).unwrap();
            let was_lava = self.fuel.id == crate::forge::LAVA_BUCKET;
            self.fuel.count -= 1;
            if self.fuel.count == 0 {
                self.fuel = if was_lava {
                    Stack {
                        id: 32,
                        count: 1,
                        wear: 0,
                    }
                } else {
                    Stack::default()
                };
            }
            self.burn = duration;
        }
        let active = self.burn > 0;
        if active {
            self.burn -= 1;
        }
        if active && self.can_smelt() {
            self.cook += 1;
            if self.cook == 200 {
                self.cook = 0;
                let id = smelt(self.input.id).unwrap();
                self.input.count -= 1;
                if self.input.count == 0 {
                    self.input = Stack::default();
                }
                if self.output.count == 0 {
                    self.output = Stack {
                        id,
                        count: 1,
                        wear: 0,
                    };
                } else {
                    self.output.count += 1;
                }
                return Ok(true);
            }
        } else {
            self.cook = 0;
        }
        Ok(false)
    }
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut out = b"BRKFUR01".to_vec();
        for s in [self.input, self.fuel, self.output] {
            for n in [s.id, s.count, s.wear] {
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        out.extend_from_slice(&self.burn.to_le_bytes());
        out.extend_from_slice(&self.cook.to_le_bytes());
        let sum = crate::world::checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        Ok(out)
    }
    pub fn decode(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() != 38
            || &b[..8] != b"BRKFUR01"
            || crate::world::checksum(&b[..30]) != u64::from_le_bytes(b[30..].try_into().unwrap())
        {
            return Err("FURNACE CODEC");
        }
        let stack = |i: usize| {
            let o = 8 + i * 6;
            Stack {
                id: u16::from_le_bytes(b[o..o + 2].try_into().unwrap()),
                count: u16::from_le_bytes(b[o + 2..o + 4].try_into().unwrap()),
                wear: u16::from_le_bytes(b[o + 4..o + 6].try_into().unwrap()),
            }
        };
        let f = Self {
            input: stack(0),
            fuel: stack(1),
            output: stack(2),
            burn: u16::from_le_bytes(b[26..28].try_into().unwrap()),
            cook: u16::from_le_bytes(b[28..30].try_into().unwrap()),
        };
        f.validate()?;
        Ok(f)
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    use std::collections::BTreeMap;
    fn signature(s: impl Iterator<Item = Stack>) -> BTreeMap<(u16, u16), u32> {
        let mut m = BTreeMap::new();
        for v in s {
            if v.count > 0 {
                *m.entry((v.id, v.wear)).or_default() += v.count as u32;
            }
        }
        m
    }
    let mut old = [0u16; 32];
    for i in [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 29,
        30,
    ] {
        old[i] = 999;
    }
    let mut chest = Chest::from_legacy(&old).unwrap();
    assert!(!chest.legacy_overflow.is_empty());
    let expected: BTreeMap<_, _> = old
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, n)| ((i as u16, 0), *n as u32))
        .collect();
    assert_eq!(
        signature(
            chest
                .slots
                .iter()
                .chain(chest.legacy_overflow.iter())
                .copied()
        ),
        expected
    );
    let bytes = chest.encode().unwrap();
    assert_eq!(Chest::decode(&bytes).unwrap(), chest);
    for i in 0..bytes.len() {
        let mut b = bytes.clone();
        b[i] ^= 1;
        assert!(Chest::decode(&b).is_err());
    }
    // Legacyoverflow migration+codec is already checked above. Stress actual27slot
    // transfers separately so every operation does not rescan999unstackablebackups.
    let removed = chest.slots[0];
    chest.slots[0] = Stack::default();
    chest.reclaim().unwrap();
    assert_eq!(
        signature(
            chest
                .slots
                .iter()
                .chain(chest.legacy_overflow.iter())
                .copied()
                .chain(std::iter::once(removed))
        ),
        expected
    );
    chest = Chest::default();
    for i in 0..27 {
        chest.slots[i] = Stack {
            id: if i % 2 == 0 { 4 } else { 29 },
            count: 1 + (i as u16 * 7) % 64,
            wear: 0,
        };
    }
    let expected = signature(chest.slots.iter().copied());
    let mut bag = [Stack::default(); 36];
    let mut rng = 4040u32;
    for _ in 0..12000 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = ((rng >> 8) % 27) as usize;
        let b = ((rng >> 16) % 36) as usize;
        if rng & 1 == 0 {
            let _ = move_stack(
                &mut chest.slots[a],
                &mut bag,
                if rng & 2 == 0 { 1 } else { 64 },
            );
        } else {
            let _ = move_stack(&mut bag[b], &mut chest.slots, 64);
        }
        chest.reclaim().unwrap();
        assert_eq!(
            signature(
                chest
                    .slots
                    .iter()
                    .chain(chest.legacy_overflow.iter())
                    .chain(bag.iter())
                    .copied()
            ),
            expected
        );
    }
    let path = dir.join("container-foundation.bin");
    std::fs::write(&path, chest.encode().unwrap())?;
    assert_eq!(Chest::decode(&std::fs::read(&path)?).unwrap(), chest);
    // Separate same-type tools with distinct wear must never merge.
    let mut tool = Stack {
        id: 240,
        count: 1,
        wear: 17,
    };
    let mut targets = [
        Stack {
            id: 240,
            count: 1,
            wear: 59,
        },
        Stack::default(),
    ];
    move_stack(&mut tool, &mut targets, 1).unwrap();
    assert_eq!(targets[1].wear, 17);
    assert_eq!(targets[0].wear, 59);
    let before = targets;
    let mut bad = Stack {
        id: 65535,
        count: 1,
        wear: 0,
    };
    assert!(move_stack(&mut bad, &mut targets, 64).is_err());
    assert_eq!(before, targets);
    let mut f = Furnace {
        input: Stack {
            id: 44,
            count: 9,
            wear: 0,
        },
        fuel: Stack {
            id: 14,
            count: 1,
            wear: 0,
        },
        ..Default::default()
    };
    for _ in 0..199 {
        assert!(!f.tick().unwrap());
    }
    assert_eq!(f.output.count, 0);
    assert_eq!(f.input.count, 9);
    assert_eq!(f.fuel.count, 0);
    assert!(f.tick().unwrap());
    assert_eq!(
        f.output,
        Stack {
            id: 37,
            count: 1,
            wear: 0
        }
    );
    let bytes = f.encode().unwrap();
    f = Furnace::decode(&bytes).unwrap();
    for _ in 0..1400 {
        f.tick().unwrap();
    }
    assert_eq!(f.output.count, 8);
    assert_eq!(f.input.count, 1);
    assert_eq!(f.burn, 0);
    for _ in 0..200 {
        f.tick().unwrap();
    }
    assert_eq!(f.output.count, 8);
    let mut idle = Furnace {
        input: Stack {
            id: 12,
            count: 1,
            wear: 0,
        },
        fuel: Stack {
            id: 14,
            count: 2,
            wear: 0,
        },
        ..Default::default()
    };
    for _ in 0..200 {
        idle.tick().unwrap();
    }
    assert_eq!(idle.output.id, 3);
    assert_eq!(idle.fuel.count, 1);
    let burn = idle.burn;
    for _ in 0..10 {
        idle.tick().unwrap();
    }
    assert_eq!(idle.burn, burn - 10);
    idle.output = Stack {
        id: 3,
        count: 64,
        wear: 0,
    };
    idle.input = Stack {
        id: 12,
        count: 1,
        wear: 0,
    };
    idle.burn = 0;
    let old = idle.clone();
    for _ in 0..50 {
        idle.tick().unwrap();
    }
    assert_eq!(idle, old);
    let mut item = Stack {
        id: 4,
        count: 1,
        wear: 0,
    };
    assert!(idle.insert(0, &mut item, 1).is_err());
    assert!(idle.insert(1, &mut item, 1).is_err());
    assert!(idle.insert(2, &mut item, 1).is_err());
    for i in 0..bytes.len() {
        let mut bad = bytes.clone();
        bad[i] ^= 1;
        assert!(Furnace::decode(&bad).is_err());
    }
    println!("V016_FOUNDATION_CHEST27_LEGACY_OVERFLOW_12000_TRANSFER_WEAR_CODEC_FURNACE200_1600_BLOCKED_FUEL_REOPEN_PASS");
    Ok(())
}
