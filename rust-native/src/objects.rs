use crate::{content::STACK_MAX, world::World};
pub const MAX: usize = 128;
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub facing: u8,
    pub p: [i32; 3],
    pub kind: u8,
    pub flags: u8,
    pub timer: f32,
    pub input: u8,
    pub output: u8,
    pub input_n: u16,
    pub fuel: u16,
    pub output_n: u16,
    pub slots: [u16; 32],
}
impl Object {
    fn new(p: [i32; 3], kind: u8) -> Self {
        Self {
            facing: 0,
            p,
            kind,
            flags: 0,
            timer: 0.,
            input: 0,
            output: 0,
            input_n: 0,
            fuel: 0,
            output_n: 0,
            slots: [0; 32],
        }
    }
    pub fn front_face(&self) -> usize {
        [4, 5, 0, 1][self.facing.min(3) as usize]
    }
    pub fn cells(&self) -> Vec<([i32; 3], u8)> {
        let [x, y, z] = self.p;
        match self.kind {
            18 => {
                let d = crate::lifestyle::bed_direction(self.facing);
                vec![(self.p, 18), ([x + d[0], y, z + d[1]], 26)]
            }
            19 => vec![
                (self.p, if self.flags & 1 == 0 { 19 } else { 25 }),
                ([x, y + 1, z], if self.flags & 1 == 0 { 27 } else { 28 }),
            ],
            _ => vec![(self.p, self.kind)],
        }
    }
}
pub fn encode(objects: &[Object]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + objects.len() * 96);
    out.extend_from_slice(&(objects.len() as u16).to_le_bytes());
    for a in objects {
        let mut b = [0u8; 96];
        for i in 0..3 {
            b[i * 2..i * 2 + 2].copy_from_slice(&(a.p[i] as u16).to_le_bytes())
        }
        b[6] = a.kind;
        b[7] = a.flags;
        b[20] = a.facing;
        b[8..12].copy_from_slice(&a.timer.to_le_bytes());
        b[12] = a.input;
        b[13] = a.output;
        for (i, n) in [a.input_n, a.fuel, a.output_n].iter().enumerate() {
            b[14 + i * 2..16 + i * 2].copy_from_slice(&n.to_le_bytes())
        }
        for (i, n) in a.slots.iter().enumerate() {
            b[32 + i * 2..34 + i * 2].copy_from_slice(&n.to_le_bytes())
        }
        out.extend_from_slice(&b)
    }
    out
}
pub fn decode(data: &[u8], w: &World) -> Result<Vec<Object>, &'static str> {
    if data.len() < 2 {
        return Err("object header");
    };
    let count = u16::from_le_bytes(data[..2].try_into().unwrap()) as usize;
    if count > MAX || data.len() != 2 + count * 96 {
        return Err("object count/size");
    };
    let mut out = Vec::new();
    let mut occupied = std::collections::HashSet::new();
    for i in 0..count {
        let b = &data[2 + i * 96..2 + (i + 1) * 96];
        let mut a = Object::new([0; 3], b[6]);
        for k in 0..3 {
            a.p[k] = u16::from_le_bytes(b[k * 2..k * 2 + 2].try_into().unwrap()) as i32;
        }
        a.flags = b[7];
        a.facing = b[20];
        a.timer = f32::from_le_bytes(b[8..12].try_into().unwrap());
        a.input = b[12];
        a.output = b[13];
        a.input_n = u16::from_le_bytes(b[14..16].try_into().unwrap());
        a.fuel = u16::from_le_bytes(b[16..18].try_into().unwrap());
        a.output_n = u16::from_le_bytes(b[18..20].try_into().unwrap());
        for k in 0..32 {
            a.slots[k] = u16::from_le_bytes(b[32 + k * 2..34 + k * 2].try_into().unwrap());
        }
        if !matches!(a.kind, 16 | 17 | 18 | 19 | 24)
            || !a.timer.is_finite()
            || a.timer < 0.
            || a.timer > if a.kind == 24 { 60. } else { 10. }
            || a.input_n > 999
            || a.output_n > 999
            || a.fuel > 64
            || a.slots.iter().any(|n| *n > STACK_MAX)
            || a.slots[0] != 0
            || a.slots[25..29].iter().any(|n| *n != 0)
            || a.slots[31] != 0
            || a.flags
                > if a.kind == 17 {
                    7
                } else if a.kind == 19 {
                    3
                } else {
                    0
                }
            || !matches!(a.input, 0 | 5 | 12 | 44)
            || !matches!(a.output, 0 | 11 | 14 | 37)
            || b[21..32].iter().any(|v| *v != 0)
            || a.facing > 3
            || a.kind != 16 && a.kind != 17 && a.kind != 18 && a.kind != 19 && a.facing != 0
        {
            return Err("invalid object state");
        };
        if a.kind != 16 && a.slots.iter().any(|n| *n != 0) {
            return Err("nonchest contents");
        };
        if a.kind != 17
            && (a.input != 0 || a.output != 0 || a.input_n != 0 || a.fuel != 0 || a.output_n != 0)
        {
            return Err("nonfurnace state");
        };
        if a.kind == 17
            && ((a.input_n > 0 && !matches!(a.input, 5 | 12 | 44))
                || (a.output_n > 0 && !matches!(a.output, 11 | 14 | 37)))
        {
            return Err("furnace type");
        };
        for (p, id) in a.cells() {
            if !World::inside(p[0], p[1], p[2])
                || p[1] == 0
                || w.get(p[0], p[1], p[2]) != id
                || !occupied.insert(World::index(p[0], p[1], p[2]))
            {
                return Err("object position/block/duplicate");
            }
        }
        out.push(a)
    }
    for (i, b) in w.blocks.iter().enumerate() {
        if matches!(*b,16..=19|24..=28) && !occupied.contains(&i) {
            return Err("orphan object block");
        }
    }
    Ok(out)
}
impl World {
    pub fn object_at(&self, p: [i32; 3]) -> Option<usize> {
        self.objects
            .iter()
            .position(|o| o.cells().iter().any(|(cell, _)| *cell == p))
    }
    pub fn place_object(&mut self, p: [i32; 3], id: u8) -> Result<(), &'static str> {
        if (47..=49).contains(&id) && self.job_sites.len() >= 128 {
            return Err("JOBSITE LIMIT");
        }
        if id == 60 && self.life.enabled && self.life.soils.len() >= crate::world_life::MAX_FIELDS {
            return Err("FARMLAND LIMIT");
        }
        let record = matches!(id, 16..=19 | 24);
        if record && self.objects.len() >= MAX {
            return Err("WORLD OBJECT LIMIT");
        };
        let mut obj = Object::new(p, id);
        if id == 18 && self.bag.enabled {
            let yaw = self.player[3];
            let dx = yaw.sin();
            let dz = -yaw.cos();
            obj.facing = if dx.abs() > dz.abs() {
                if dx > 0. {
                    2
                } else {
                    3
                }
            } else if dz > 0. {
                0
            } else {
                1
            };
        }
        if id == 17 || id == 16 {
            let dx = self.player[0] - (p[0] as f32 + 0.5);
            let dz = self.player[2] - (p[2] as f32 + 0.5);
            obj.facing = if dx.abs() > dz.abs() {
                if dx > 0. {
                    2
                } else {
                    3
                }
            } else {
                if dz > 0. {
                    0
                } else {
                    1
                }
            };
        }

        if id == 16 {
            let dx = self.player[3].sin();
            let dz = -self.player[3].cos();
            obj.facing = if dx.abs() > dz.abs() {
                if dx > 0. {
                    3
                } else {
                    2
                }
            } else {
                if dz > 0. {
                    1
                } else {
                    0
                }
            };
        }
        if id == 16 {
            let axis = if obj.facing < 2 { 0 } else { 2 };
            let candidates: Vec<_> = self
                .objects
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.kind == 16
                        && b.facing == obj.facing
                        && b.p[1] == p[1]
                        && (b.p[axis] - p[axis]).abs() == 1
                        && b.p[2 - axis] == p[2 - axis]
                })
                .map(|(i, _)| i)
                .collect();
            if candidates.len() > 1 || candidates.iter().any(|i| self.chest_keys(*i).len() > 1) {
                return Err("DOUBLE CHEST LIMIT");
            }
        }

        let mut partner = None;

        if id == 19 && self.bag.enabled {
            obj.facing = (self.player[3] / std::f32::consts::FRAC_PI_2)
                .round()
                .rem_euclid(4.) as u8;
            for (i, o) in self.objects.iter().enumerate() {
                if o.kind != 19 {
                    continue;
                }
                if let Some((old, new)) =
                    crate::door_model::pair((o.p, o.door(false)), (p, obj.door(false)))
                {
                    if o.flags & 1 != 0 {
                        return Err("CLOSE ADJACENT DOOR FIRST");
                    }
                    let paired = self.objects.iter().enumerate().any(|(j, b)| {
                        j != i
                            && b.kind == 19
                            && crate::door_model::pair((o.p, o.door(false)), (b.p, b.door(false)))
                                .is_some()
                    });
                    if !paired {
                        partner = Some((i, old.right_hinge));
                        obj.flags = (new.right_hinge as u8) << 1;
                    }
                    break;
                }
            }
        }
        let cells = if record { obj.cells() } else { vec![(p, id)] };
        if cells.iter().any(|(c, _)| {
            !World::inside(c[0], c[1], c[2])
                || c[1] == 0
                || (self.get(c[0], c[1], c[2]) != 0
                    && !crate::water::is(self.get(c[0], c[1], c[2])))
        }) {
            return Err("NEED EMPTY SPACE");
        };
        if id != 23
            && cells
                .iter()
                .filter(|(c, _)| c[1] == p[1])
                .any(|(c, _)| !crate::content::solid(self.get(c[0], c[1] - 1, c[2])))
        {
            return Err("NEEDS SUPPORT BELOW");
        };
        if matches!(id, 21 | 22 | 24) && !matches!(self.get(p[0], p[1] - 1, p[2]), 1 | 2 | 4) {
            return Err("PLANT ON GRASS DIRT OR SAND");
        };
        for (c, _) in &cells {
            if self
                .actors
                .iter()
                .any(|a| crate::actors::overlaps(a, c.map(|v| v as f32), c.map(|v| v as f32 + 1.)))
            {
                return Err("CREATURE IS IN THE WAY");
            }
        }
        let replaced: Vec<u8> = cells
            .iter()
            .map(|(c, _)| self.get(c[0], c[1], c[2]))
            .collect();
        for (c, id) in &cells {
            self.set(c[0], c[1], c[2], *id);
        }
        if record {
            self.objects.push(obj.clone());
        }
        if self.blocked([self.player[0], self.player[1], self.player[2]]) {
            for ((c, _), old) in cells.iter().zip(replaced) {
                self.set(c[0], c[1], c[2], old);
            }
            if record {
                self.objects.pop();
            }
            return Err("PLAYER IS IN THE WAY");
        };
        if let Some((i, hinge)) = partner {
            self.objects[i].flags = (self.objects[i].flags & 1) | ((hinge as u8) << 1);
        }
        Ok(())
    }
    pub fn break_object_legacy(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        let i = self.object_at(p).ok_or("NO OBJECT")?;
        let key = self.objects[i].p;
        if !self.container_empty(key) {
            return Err("EMPTY CONTAINER AND LET FUEL FINISH FIRST");
        }
        let o = &self.objects[i];
        if o.kind == 16 && o.slots.iter().any(|n| *n > 0) {
            return Err("EMPTY CHEST BEFORE BREAKING");
        };
        if o.kind == 17 && (o.input_n > 0 || o.output_n > 0 || o.fuel > 0) {
            return Err("EMPTY FURNACE BEFORE BREAKING");
        };
        let id = o.kind;
        if !self.creative && !self.bag.enabled && self.inventory[id as usize] >= 999 {
            return Err("BAG FULL");
        };
        let cells = o.cells();
        for (c, _) in cells {
            self.set(c[0], c[1], c[2], 0);
        }
        self.objects.remove(i);
        self.containers.entries.remove(&key);
        if !self.creative {
            self.inventory[id as usize] += 1;
        }
        self.dirty = true;
        Ok(id)
    }
    pub fn chest_transfer_legacy(
        &mut self,
        i: usize,
        id: usize,
        put: bool,
        all: bool,
    ) -> Result<(), &'static str> {
        if !(1..=24).contains(&id) {
            return Err("ITEM TYPE");
        };
        let o = self.objects.get_mut(i).ok_or("NO CHEST")?;
        if o.kind != 16 {
            return Err("NO CHEST");
        };
        let destination_cap: u16 = if !put && self.bag.enabled { 4096 } else { 999 };
        let (src, dst) = if put {
            (&mut self.inventory[id], &mut o.slots[id])
        } else {
            (&mut o.slots[id], &mut self.inventory[id])
        };
        let n = (*src)
            .min(destination_cap.saturating_sub(*dst))
            .min(if all { 999 } else { 1 });
        if n == 0 {
            return Err("EMPTY SOURCE OR DESTINATION FULL");
        };
        *src -= n;
        *dst += n;
        self.dirty = true;
        Ok(())
    }
    pub fn furnace_action_legacy(
        &mut self,
        i: usize,
        row: usize,
        take: bool,
    ) -> Result<(), &'static str> {
        let o = self.objects.get_mut(i).ok_or("NO FURNACE")?;
        if o.kind != 17 {
            return Err("NO FURNACE");
        };
        match row {
            0 => {
                let id = if self.bag.enabled {
                    self.bag.active().id as u8
                } else {
                    self.selected
                };
                if take {
                    if o.input_n == 0 {
                        return Err("NO INPUT");
                    };
                    if !self.bag.enabled && self.inventory[o.input as usize] >= 999 {
                        return Err("BAG FULL");
                    };
                    self.inventory[o.input as usize] += 1;
                    o.input_n -= 1;
                    if o.input_n == 0 {
                        o.input = 0;
                        o.timer = 0.;
                    }
                } else {
                    if !matches!(id, 5 | 12 | 44) {
                        return Err("HOLD WOOD, COBBLE OR IRON ORE");
                    };
                    if o.input_n >= if self.bag.enabled { 64 } else { 999 }
                        || o.input_n > 0 && o.input != id
                    {
                        return Err("REMOVE CURRENT INPUT FIRST");
                    };
                    if self.inventory[id as usize] == 0 {
                        return Err("NO INPUT IN BAG");
                    };
                    self.inventory[id as usize] -= 1;
                    o.input = id;
                    o.input_n += 1;
                }
            }
            1 => {
                if take {
                    if o.fuel == 0 || !self.bag.enabled && self.inventory[14] >= 999 {
                        return Err("NO FUEL OR BAG FULL");
                    };
                    o.fuel -= 1;
                    self.inventory[14] += 1;
                } else {
                    if o.fuel >= 64 || self.inventory[14] == 0 {
                        return Err("NEED COAL - MAX 64");
                    };
                    o.fuel += 1;
                    self.inventory[14] -= 1;
                }
            }
            _ => {
                if o.output_n == 0 || !self.bag.enabled && self.inventory[o.output as usize] >= 999
                {
                    return Err("NO OUTPUT OR BAG FULL");
                };
                o.output_n -= 1;
                self.inventory[o.output as usize] += 1;
                if o.output_n == 0 {
                    o.output = 0;
                }
            }
        };
        self.dirty = true;
        Ok(())
    }
    pub fn toggle_door(&mut self, i: usize) -> Result<(), &'static str> {
        let o = self.objects.get(i).ok_or("NO DOOR")?;
        if o.kind != 19 {
            return Err("NO DOOR");
        };
        let before = o.flags;
        self.objects[i].flags ^= 1;
        let cells = self.objects[i].cells();
        for (c, id) in &cells {
            self.set(c[0], c[1], c[2], *id);
        }
        let blocked = self.blocked([self.player[0], self.player[1], self.player[2]])
            || cells.iter().any(|(c, id)| {
                self.actors.iter().any(|a| {
                    a.health > 0
                        && self.shape_collides(
                            *id,
                            *c,
                            [a.pos[0] - a.radius(), a.pos[1], a.pos[2] - a.radius()],
                            [
                                a.pos[0] + a.radius(),
                                a.pos[1] + a.height(),
                                a.pos[2] + a.radius(),
                            ],
                        )
                })
            });
        if blocked {
            self.objects[i].flags = before;
            for (c, id) in self.objects[i].cells() {
                self.set(c[0], c[1], c[2], id);
            }
            return Err("SOMEONE IS IN THE DOOR");
        };
        Ok(())
    }
    pub fn sleep_bed(&mut self, i: usize) -> Result<(), &'static str> {
        let o = self.objects.get(i).ok_or("NO BED")?;
        if o.kind != 18 {
            return Err("NO BED");
        };
        if self.game_time < 300. || self.game_time >= 540. {
            return Err("SLEEP AT NIGHT");
        };
        if self.actors.iter().any(|a| {
            matches!(a.kind, 1 | 3)
                && a.health > 0
                && (a.pos[0] - o.p[0] as f32).powi(2) + (a.pos[2] - o.p[2] as f32).powi(2) < 64.
        }) {
            return Err("MONSTER TOO CLOSE");
        };
        if o.cells().iter().any(|(c, _)| {
            self.get(c[0], c[1] + 1, c[2]) != 0 || self.get(c[0], c[1] + 2, c[2]) != 0
        }) {
            return Err("BED NEEDS HEADROOM");
        };
        let [x, y, z] = o.p;
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 2)] {
            let p = [(x + dx) as f32 + 0.5, y as f32, (z + dz) as f32 + 0.5];
            if !self.blocked(p)
                && !self.actor_blocks_player(p)
                && crate::content::solid(self.get(x + dx, y - 1, z + dz))
            {
                self.spawn = p;
                self.player[..3].copy_from_slice(&p);
                self.game_time = 90.;
                self.dirty = true;
                return Ok(());
            }
        }
        Err("NO SAFE SPACE BESIDE BED")
    }
    pub fn tick_objects(&mut self, dt: f32) -> Vec<[i32; 2]> {
        let mut modern = self.tick_containers(dt);
        let mut list = std::mem::take(&mut self.objects);
        let mut edits = Vec::new();
        let mut grown = Vec::new();
        for (i, o) in list.iter_mut().enumerate() {
            if !self.containers.enabled
                && o.kind == 17
                && o.input_n > 0
                && (o.fuel > 0 || o.flags > 0)
            {
                let output = if o.input == 44 {
                    37
                } else if o.input == 5 {
                    14
                } else {
                    11
                };
                if o.output_n >= if self.bag.enabled { 64 } else { 999 }
                    || o.output_n > 0 && o.output != output
                {
                    continue;
                }
                o.timer += dt;
                self.dirty = true;
                if o.timer >= 10. {
                    o.timer = 0.;
                    if o.flags == 0 {
                        o.fuel -= 1;
                        o.flags = 8;
                    }
                    o.flags -= 1;
                    o.input_n -= 1;
                    if o.input_n == 0 {
                        o.input = 0;
                    }
                    o.output = output;
                    o.output_n += 1;
                }
            } else if o.kind == 24 {
                o.timer = (o.timer + dt).min(60.);
                self.dirty = true;
                if o.timer >= 60. {
                    let [x, y, z] = o.p;
                    let mut cells = Vec::new();
                    for yy in y..y + 3 {
                        cells.push(([x, yy, z], 5));
                    }
                    for yy in y + 2..=y + 4 {
                        for zz in z - 1..=z + 1 {
                            for xx in x - 1..=x + 1 {
                                if xx != x || zz != z || yy >= y + 3 {
                                    cells.push(([xx, yy, zz], 6));
                                }
                            }
                        }
                    }
                    if cells.iter().all(|(p, _)| {
                        World::inside(p[0], p[1], p[2])
                            && (self.get(p[0], p[1], p[2]) == 0 || *p == o.p)
                    }) {
                        for (p, id) in cells {
                            self.set(p[0], p[1], p[2], id);
                            edits.push([p[0] / 16, p[2] / 16]);
                        }
                        grown.push(i);
                    }
                }
            }
        }
        for i in grown.into_iter().rev() {
            list.remove(i);
        }
        self.objects = list;
        edits.sort();
        edits.dedup();
        edits.append(&mut modern);
        edits
    }
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    use std::fs;
    let mut w = World::generate(4040);
    w.actors.clear();
    w.player = [45.5, 30., 45.5, 0., 0.];
    for z in 38..58 {
        for x in 38..58 {
            for y in 28..38 {
                w.set(x, y, z, if y == 29 { 3 } else { 0 });
            }
        }
    }
    w.creative = false;
    w.inventory[16] = 1;
    w.selected = 16;
    w.place([48, 30, 48]).unwrap();
    w.inventory[4] = 16;
    let i = w.object_at([48, 30, 48]).unwrap();
    w.chest_transfer(i, 4, true, true).unwrap();
    assert_eq!(w.inventory[4], 0);
    assert_eq!(w.objects[i].slots[4], 16);
    assert!(w.mine([48, 30, 48]).is_err());
    let path = dir.join("objects-save.bin");
    w.save(&path)?;
    let mut r = World::load(&path)?;
    assert_eq!(w.objects, r.objects);
    r.chest_transfer(i, 4, false, true).unwrap();
    assert_eq!(r.inventory[4], 16);
    r.mine([48, 30, 48]).unwrap();
    assert_eq!(r.inventory[16], 1);
    r.inventory[17] = 1;
    r.selected = 17;
    r.place([50, 30, 48]).unwrap();
    let f = r.object_at([50, 30, 48]).unwrap();
    r.inventory[12] = 2;
    r.inventory[14] = 1;
    r.selected = 12;
    r.furnace_action(f, 0, false).unwrap();
    r.furnace_action(f, 1, false).unwrap();
    r.tick_objects(5.);
    r.save(&path)?;
    let mut r = World::load(&path)?;
    assert_eq!(r.objects[f].timer, 5.);
    r.tick_objects(5.);
    assert_eq!(r.objects[f].output_n, 1);
    r.furnace_action(f, 2, true).unwrap();
    assert_eq!(r.inventory[11], 1);
    r.save(&path)?;
    assert_eq!(World::load(&path)?.inventory[11], 1);
    r.inventory[19] = 1;
    r.selected = 19;
    r.place([52, 30, 48]).unwrap();
    let door = r.object_at([52, 31, 48]).unwrap();
    r.toggle_door(door).unwrap();
    assert_eq!(r.get(52, 30, 48), 25);
    assert!(!r.blocked([52.6, 30., 48.5]));
    r.mine([52, 31, 48]).unwrap();
    assert_eq!(r.get(52, 30, 48), 0);
    assert_eq!(r.inventory[19], 1);
    r.inventory[18] = 1;
    r.selected = 18;
    r.place([48, 30, 51]).unwrap();
    r.game_time = 350.;
    let bed = r.object_at([48, 30, 52]).unwrap();
    r.sleep_bed(bed).unwrap();
    assert_eq!(r.game_time, 90.);
    r.save(&path)?;
    assert_eq!(World::load(&path)?.spawn, r.spawn);
    r.inventory[24] = 1;
    r.selected = 24;
    r.set(54, 29, 54, 2);
    r.place([54, 30, 54]).unwrap();
    r.tick_objects(60.);
    assert_eq!(r.get(54, 30, 54), 5);
    assert!(r.object_at([54, 30, 54]).is_none());
    r.save(&path)?;
    assert_eq!(World::load(&path)?.blocks, r.blocks);
    let mut bad = fs::read(&path)?;
    let end = bad.len() - 1;
    bad[end] ^= 1;
    let badpath = dir.join("bad-object-save.bin");
    fs::write(&badpath, &bad)?;
    assert!(World::load(&badpath).is_err());
    assert_eq!(fs::read(badpath)?, bad);
    let mut q = r.clone();
    q.player = [45.5, 30., 45.5, 0., 0.];
    q.inventory[16] = 1;
    q.selected = 16;
    q.place([46, 30, 50]).unwrap();
    let ci = q.object_at([46, 30, 50]).unwrap();
    q.objects[ci].slots[4] = 999;
    q.inventory[4] = 5;
    let before = q.inventory;
    assert!(q.chest_transfer(ci, 4, true, true).is_err());
    assert_eq!(q.inventory, before);
    assert_eq!(q.objects[ci].slots[4], 999);
    q.objects[ci].slots[4] = 3;
    q.inventory[4] = 999;
    assert!(q.chest_transfer(ci, 4, false, true).is_err());
    assert_eq!(q.objects[ci].slots[4], 3);
    q.selected = 18;
    q.inventory[18] = 1;
    q.set(56, 30, 52, 3);
    assert!(q.place([56, 30, 51]).is_err());
    assert_eq!(q.get(56, 30, 51), 0);
    assert_eq!(q.get(56, 30, 52), 3);
    assert_eq!(q.inventory[18], 1);
    q.selected = 19;
    q.inventory[19] = 1;
    q.place([56, 30, 49]).unwrap();
    let di = q.object_at([56, 30, 49]).unwrap();
    q.toggle_door(di).unwrap();
    q.player = [56.6, 30., 49.1, 0., 0.];
    assert!(q.toggle_door(di).is_err());
    assert_eq!(q.objects[di].flags, 1);
    assert_eq!(q.get(56, 30, 49), 25);
    let dupe = encode(&[q.objects[ci].clone(), q.objects[ci].clone()]);
    assert!(decode(&dupe, &q).is_err());
    assert!(decode(&dupe[..dupe.len() - 1], &q).is_err());
    let beforefile = fs::read(&path)?;
    q.objects[ci].timer = f32::NAN;
    assert!(q.save(&path).is_err());
    assert_eq!(fs::read(&path)?, beforefile);
    let mut v4 = beforefile[..53 + crate::world::VOLUME + 64 + crate::actors::BYTES].to_vec();
    v4[8..12].copy_from_slice(&4u32.to_le_bytes());
    v4[52] = 2;
    for b in &mut v4[53..53 + crate::world::VOLUME] {
        if *b > 13 {
            *b = 0;
        }
    }
    let crc = crate::world::checksum(&v4);
    v4.extend_from_slice(&crc.to_le_bytes());
    let old = dir.join("real-v4-contract.bin");
    fs::write(&old, &v4)?;
    let mut upgraded = World::load(&old)?;
    assert!(upgraded.objects.is_empty());
    upgraded.save(&old)?;
    assert_eq!(fs::read(old.with_extension("v4-backup.bin"))?, v4);
    let reopened = World::load(&old)?;
    assert_eq!(upgraded.inventory, reopened.inventory);
    assert_eq!(upgraded.blocks, reopened.blocks);
    let mut wet = reopened.clone();
    wet.player = [55.5, 30.1, 55.5, 0., 0.];
    wet.set(55, 30, 55, 23);
    assert!(!wet.blocked([55.5, 30.1, 55.5]));
    let hp = wet.health;
    assert!(!wet.fall_damage(20.));
    assert_eq!(wet.health, hp);
    wet.set(55, 30, 55, 21);
    assert!(!wet.blocked([55.5, 30.1, 55.5]));
    println!("BRICKRUST_OBJECTS_FULLBAG_LINKED_ROLLBACK_INVALID_PRESERVED_V4_BACKUP_PASS");
    println!("BRICKRUST_OBJECTS_CHEST_FURNACE_TIMED_RELOAD_DOOR_BED_GROWTH_PASS");
    Ok(())
}

impl World {
    pub fn break_object(&mut self, p: [i32; 3]) -> Result<u8, &'static str> {
        let key = self.object_at(p).map(|i| self.objects[i].p);
        if let Some(key) = key {
            if !self.container_empty(key) {
                return Err("EMPTY CONTAINER AND LET FUEL FINISH FIRST");
            }
        }
        let result = self.bag_transaction(|w| w.break_object_legacy(p));
        if result.is_ok() {
            if let Some(key) = key {
                self.containers.entries.remove(&key);
            }
        }
        result
    }
    pub fn chest_transfer(
        &mut self,
        i: usize,
        id: usize,
        put: bool,
        all: bool,
    ) -> Result<(), &'static str> {
        self.bag_transaction(|w| w.chest_transfer_legacy(i, id, put, all))
    }
    pub fn furnace_action(&mut self, i: usize, row: usize, take: bool) -> Result<(), &'static str> {
        self.bag_transaction(|w| w.furnace_action_legacy(i, row, take))
    }
}
