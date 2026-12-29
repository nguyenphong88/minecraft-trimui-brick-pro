//! Expanded tools. Old IDs retain their save-compatible prototype wear caps.
use crate::{bag::Stack, world::World};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Pick,
    Axe,
    Sword,
    Shovel,
    Hoe,
}
#[derive(Clone, Copy, Debug)]
pub struct Tool {
    pub id: u16,
    pub name: &'static str,
    pub kind: Kind,
    pub speed: f32,
    pub tier: u8,
    pub damage: u8,
    pub slot: usize,
}
pub const TOOLS: &[Tool] = &[
    Tool {
        id: 104,
        name: "WOODEN AXE",
        kind: Kind::Axe,
        speed: 2.0,
        tier: 0,
        damage: 4,
        slot: 46,
    },
    Tool {
        id: 105,
        name: "WOODEN SWORD",
        kind: Kind::Sword,
        speed: 2.0,
        tier: 0,
        damage: 5,
        slot: 47,
    },
    Tool {
        id: 106,
        name: "WOODEN SHOVEL",
        kind: Kind::Shovel,
        speed: 2.0,
        tier: 0,
        damage: 3,
        slot: 48,
    },
    Tool {
        id: 107,
        name: "STONE SWORD",
        kind: Kind::Sword,
        speed: 4.0,
        tier: 1,
        damage: 6,
        slot: 49,
    },
    Tool {
        id: 108,
        name: "STONE SHOVEL",
        kind: Kind::Shovel,
        speed: 4.0,
        tier: 1,
        damage: 4,
        slot: 50,
    },
    Tool {
        id: 109,
        name: "STONE HOE",
        kind: Kind::Hoe,
        speed: 4.0,
        tier: 1,
        damage: 1,
        slot: 51,
    },
    Tool {
        id: 110,
        name: "IRON PICKAXE",
        kind: Kind::Pick,
        speed: 6.0,
        tier: 2,
        damage: 4,
        slot: 52,
    },
    Tool {
        id: 111,
        name: "IRON AXE",
        kind: Kind::Axe,
        speed: 6.0,
        tier: 2,
        damage: 6,
        slot: 53,
    },
    Tool {
        id: 112,
        name: "IRON SWORD",
        kind: Kind::Sword,
        speed: 6.0,
        tier: 2,
        damage: 7,
        slot: 54,
    },
    Tool {
        id: 113,
        name: "IRON SHOVEL",
        kind: Kind::Shovel,
        speed: 6.0,
        tier: 2,
        damage: 5,
        slot: 55,
    },
    Tool {
        id: 114,
        name: "IRON HOE",
        kind: Kind::Hoe,
        speed: 6.0,
        tier: 2,
        damage: 1,
        slot: 56,
    },
    Tool {
        id: 115,
        name: "GOLDEN PICKAXE",
        kind: Kind::Pick,
        speed: 12.0,
        tier: 0,
        damage: 2,
        slot: 57,
    },
    Tool {
        id: 116,
        name: "GOLDEN AXE",
        kind: Kind::Axe,
        speed: 12.0,
        tier: 0,
        damage: 4,
        slot: 58,
    },
    Tool {
        id: 117,
        name: "GOLDEN SWORD",
        kind: Kind::Sword,
        speed: 12.0,
        tier: 0,
        damage: 5,
        slot: 59,
    },
    Tool {
        id: 118,
        name: "GOLDEN SHOVEL",
        kind: Kind::Shovel,
        speed: 12.0,
        tier: 0,
        damage: 3,
        slot: 60,
    },
    Tool {
        id: 119,
        name: "GOLDEN HOE",
        kind: Kind::Hoe,
        speed: 12.0,
        tier: 0,
        damage: 1,
        slot: 61,
    },
    Tool {
        id: 120,
        name: "DIAMOND PICKAXE",
        kind: Kind::Pick,
        speed: 8.0,
        tier: 3,
        damage: 5,
        slot: 62,
    },
    Tool {
        id: 121,
        name: "DIAMOND AXE",
        kind: Kind::Axe,
        speed: 8.0,
        tier: 3,
        damage: 7,
        slot: 63,
    },
    Tool {
        id: 122,
        name: "DIAMOND SWORD",
        kind: Kind::Sword,
        speed: 8.0,
        tier: 3,
        damage: 8,
        slot: 120,
    },
    Tool {
        id: 123,
        name: "DIAMOND SHOVEL",
        kind: Kind::Shovel,
        speed: 8.0,
        tier: 3,
        damage: 6,
        slot: 121,
    },
    Tool {
        id: 124,
        name: "DIAMOND HOE",
        kind: Kind::Hoe,
        speed: 8.0,
        tier: 3,
        damage: 1,
        slot: 122,
    },
];
pub const NETHER_TOOLS: &[Tool] = &[
    Tool {
        id: 266,
        name: "NETHERITE SWORD",
        kind: Kind::Sword,
        speed: 9.0,
        tier: 4,
        damage: 10,
        slot: 0,
    },
    Tool {
        id: 267,
        name: "NETHERITE PICKAXE",
        kind: Kind::Pick,
        speed: 10.0,
        tier: 4,
        damage: 6,
        slot: 0,
    },
    Tool {
        id: 272,
        name: "TRIDENT",
        kind: Kind::Sword,
        speed: 7.0,
        tier: 3,
        damage: 9,
        slot: 0,
    },
    Tool {
        id: 273,
        name: "MACE",
        kind: Kind::Sword,
        speed: 6.0,
        tier: 3,
        damage: 7,
        slot: 0,
    },
];
pub fn get(id: u16) -> Option<&'static Tool> {
    TOOLS
        .iter()
        .find(|t| t.id == id)
        .or_else(|| NETHER_TOOLS.iter().find(|t| t.id == id))
}
pub fn is_hoe(id: u16) -> bool {
    id == 90 || get(id).is_some_and(|t| t.kind == Kind::Hoe)
}
pub fn name(id: u16) -> Option<&'static str> {
    get(id).map(|t| t.name)
}
pub fn sprite(id: u16) -> Option<[f32; 2]> {
    TOOLS.iter().find(|t| t.id == id).map(|t| {
        [
            ((t.slot % 16) * 16) as f32,
            (128 + (t.slot / 16) * 16) as f32,
        ]
    })
}
pub fn active(w: &World) -> Option<&'static Tool> {
    if w.bag.enabled && w.bag.active().count > 0 {
        crate::frontier::legacy(w.bag.active().id).or_else(|| get(w.bag.active().id))
    } else {
        None
    }
}
pub fn wear(w: &mut World, n: u16) {
    spend_slot(w, n);
    w.sync_bag();
}
// A mining transaction still has pending drops in the legacy inventory mirror.
pub fn spend_slot(w: &mut World, n: u16) {
    if w.creative || active(w).is_none() {
        return;
    }
    let idx = w.bag.hotbar as usize;
    let enc = w.enchants.slots[idx];
    if w.enchants.should_skip_wear(enc) {
        return;
    }
    let s = &mut w.bag.slots[idx];
    s.wear = s.wear.saturating_sub(n);
    if s.wear == 0 {
        *s = Stack::default();
        w.enchants.slots[idx] = crate::enchant::Enchant::default();
    }
    w.dirty = true;
}
// Timing subset: normal dry, grounded player, no enchantments/effects.
// Unsupported block families still use native hardness and remain checklist PARTIAL.
pub fn mining(t: &Tool, id: u8) -> Result<f32, &'static str> {
    let (hardness, kind, required) = match id {
        3 => (1.5, Kind::Pick, 0),
        7 | 11 | 12 | 52 => (2., Kind::Pick, 0),
        13 => (3., Kind::Pick, 0),
        44 => (3., Kind::Pick, 1),
        85 | 93 | 67 | 70 | 73..=78 => (1.8, Kind::Pick, 0),
        94 => (2.3, Kind::Pick, 1),
        84 | 90 | 91 => (1.2, Kind::Axe, 0),
        68 | 71 => (0.45, Kind::Shovel, 0),
        69 | 72 => (2.5, Kind::Pick, 1),
        63 | 64 => (3., Kind::Pick, 2),
        53 | 54 => (5., Kind::Pick, 2),
        55 => (5., Kind::Pick, 0),
        56 => (50., Kind::Pick, 3),
        152 => (30., Kind::Pick, 3),
        153 => (50., Kind::Pick, 3),
        154 => (2., Kind::Axe, 0),
        122 => (5., Kind::Pick, 0),
        123 => (5., Kind::Pick, 0),
        130 | 131 | 133 | 139..=145 => (1.5, Kind::Pick, 0),
        147..=150 => (0.7, Kind::Pick, 0),
        151 => (0.6, Kind::Shovel, 0),
        17 => (3.5, Kind::Pick, 0),
        5 | 65 => (2., Kind::Axe, 0),
        8 | 9 | 16 | 47..=50 => (2.5, Kind::Axe, 0),
        1 => (0.6, Kind::Shovel, 0),
        2 | 4 | 60 | 66 => (0.5, Kind::Shovel, 0),
        6 | 62 => (0.2, Kind::Hoe, 0),
        _ => (0.5, Kind::Axe, 0),
    };
    if kind == Kind::Pick && (t.kind != Kind::Pick || t.tier < required) {
        return Err("NEEDS CORRECT PICK TIER");
    }
    let speed = if t.kind == kind { t.speed } else { 1. };
    Ok(((hardness * 1.5 / speed * 20.).ceil() / 20.).max(0.05))
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    for t in TOOLS {
        assert_eq!(
            crate::registry::initial_wear(t.id),
            if t.id <= 106 {
                60
            } else if t.id <= 109 {
                132
            } else if t.id <= 114 {
                251
            } else if t.id <= 119 {
                33
            } else {
                1562
            }
        );
        assert!(sprite(t.id).is_some());
    }
    assert!(mining(get(110).unwrap(), 44).unwrap() < mining(get(104).unwrap(), 5).unwrap());
    assert!(mining(get(115).unwrap(), 44).is_err());
    assert!(mining(get(120).unwrap(), 56).is_ok());
    assert!(mining(get(110).unwrap(), 56).is_err());
    let mut w = World::generate(404023);
    w.enable_life();
    w.bag.enabled = true;
    w.creative = false;
    w.bag.slots.fill(Stack::default());
    for (i, t) in TOOLS.iter().enumerate() {
        w.bag.slots[i] = Stack {
            id: t.id,
            count: 1,
            wear: crate::registry::initial_wear(t.id),
        };
    }
    w.sync_bag();
    w.save(&dir.join("tools-world.bin"))?;
    let n = World::load(&dir.join("tools-world.bin"))?;
    assert_eq!(n.bag.slots, w.bag.slots);
    drop(n);
    w.bag.slots[0] = Stack {
        id: 110,
        count: 1,
        wear: 2,
    };
    w.sync_bag();
    w.set(60, 20, 60, 44);
    assert!(w.mine([60, 20, 60]).is_ok());
    assert_eq!(w.bag.active().wear, 1);
    w.set(60, 20, 60, 44);
    assert!(w.mine([60, 20, 60]).is_ok());
    assert_eq!(w.bag.active().count, 0);
    w.bag.slots[0] = Stack {
        id: 112,
        count: 1,
        wear: 2,
    };
    w.sync_bag();
    w.actors[0].health = 20;
    w.actors[0].kind = 3;
    w.strike(0).unwrap();
    assert_eq!(w.actors[0].health, 13);
    assert_eq!(w.bag.active().wear, 1);
    w.creative = true;
    wear(&mut w, 10);
    assert_eq!(w.bag.active().wear, 1);
    w.creative = false;
    wear(&mut w, 1);
    assert_eq!(w.bag.active().count, 0);

    w.player = [60.5, 10., 65.5, 0., 0.];
    w.set(62, 10, 65, 9);
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(46));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(104), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 104).unwrap().wear, 60);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(47));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(105), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 105).unwrap().wear, 60);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 8,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(48));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(106), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 106).unwrap().wear, 60);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 12,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 12,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(49));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(107), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 107).unwrap().wear, 132);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 12,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(50));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(108), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 108).unwrap().wear, 132);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 12,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 12,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(51));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(109), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 109).unwrap().wear, 132);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 2 } else { 2 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(52));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(110), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 110).unwrap().wear, 251);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(53));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(111), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 111).unwrap().wear, 251);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(54));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(112), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 112).unwrap().wear, 251);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(55));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(113), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 113).unwrap().wear, 251);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 37,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(56));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(114), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 114).unwrap().wear, 251);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 2 } else { 2 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(57));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(115), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 115).unwrap().wear, 33);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(58));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(116), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 116).unwrap().wear, 33);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(59));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(117), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 117).unwrap().wear, 33);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(60));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(118), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 118).unwrap().wear, 33);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 85,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(61));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(119), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 119).unwrap().wear, 33);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 2 } else { 2 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(62));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(120), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 120).unwrap().wear, 1562);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(63));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(121), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 121).unwrap().wear, 1562);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(64));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(122), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 122).unwrap().wear, 1562);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 0 } else { 3 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 0 } else { 6 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(65));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(123), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 123).unwrap().wear, 1562);
    }
    for mirror in [false, true] {
        w.bag.slots.fill(Stack::default());
        w.grid.cells.fill(Stack::default());
        w.grid.cells[if mirror { 0 + 2 - 0 } else { 0 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 0 + 2 - 1 } else { 1 }] = Stack {
            id: 86,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 3 + 2 - 1 } else { 4 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        w.grid.cells[if mirror { 6 + 2 - 1 } else { 7 }] = Stack {
            id: 15,
            count: 1,
            wear: 0,
        };
        assert_eq!(w.grid.recipe(3), Some(66));
        w.grid_craft(true).unwrap();
        assert_eq!(w.bag.total(124), 1);
        assert_eq!(w.bag.slots.iter().find(|v| v.id == 124).unwrap().wear, 1562);
    }

    w.bag.slots.fill(Stack {
        id: 3,
        count: 64,
        wear: 0,
    });
    let before = w.bag.clone();
    w.grid.cells.fill(Stack::default());
    w.grid.cells[0] = Stack {
        id: 37,
        count: 2,
        wear: 0,
    };
    w.grid.cells[3] = Stack {
        id: 37,
        count: 2,
        wear: 0,
    };
    w.grid.cells[6] = Stack {
        id: 15,
        count: 2,
        wear: 0,
    };
    let grid = w.grid.clone();
    assert!(w.grid_craft(true).is_err());
    assert_eq!(w.bag, before);
    assert_eq!(w.grid, grid);
    for id in [109, 114, 119, 124] {
        w.bag.slots.fill(Stack::default());
        w.bag.slots[0] = Stack {
            id,
            count: 1,
            wear: 2,
        };
        w.sync_bag();
        w.set(60, 20, 60, 2);
        w.set(60, 21, 60, 0);
        assert!(w.farm_can_use([60, 20, 60]));
        w.farm_use([60, 20, 60]).unwrap();
        assert_eq!(w.bag.active().wear, 1);
        assert_eq!(w.get(60, 20, 60), 60);
    }
    drop(w);
    let path = dir.join("actual-v17.bin");
    let original = std::fs::read(&path)?;
    let mut m = World::load(&path)?;
    assert_eq!(m.loaded_version, 17);
    let bag = m.bag.clone();
    let voxels = m.blocks.clone();
    m.save(&path)?;
    assert_eq!(
        std::fs::read(path.with_extension("v17-backup.bin"))?,
        original
    );
    drop(m);
    let n = World::load(&path)?;
    assert_eq!(n.loaded_version, crate::world::SAVE_VERSION);
    assert_eq!(n.bag, bag);
    assert_eq!(n.blocks, voxels);
    println!("V023_GRID21_MIRROR_WEAR_FULLBAG_HOES4_ACTUAL17_BYTEBACKUP_SAVE18_PASS");
    println!("BRICKRUST_V023_TOOL_REGISTRY_MINING_DAMAGE_WEAR_SAVE_REOPEN_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, s: &mut crate::settings::Settings, name: &str) {
    *w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.actors.clear();
    w.bag.slots.fill(Stack::default());
    w.grid.cells.fill(Stack::default());
    w.player = [60.5, 10., 65.5, 0., -0.1];
    s.rain = false;
    s.third_person = name.ends_with("front") || name.ends_with("rear");
    s.front_camera = name.ends_with("front");
    let id = if name.starts_with("tool") {
        name[4..]
            .split('-')
            .next()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(110)
    } else if name == "mineaxe" {
        111
    } else if name == "mineshovel" {
        113
    } else if name == "attack" {
        112
    } else if name == "till" {
        114
    } else {
        110
    };
    w.bag.slots[0] = Stack {
        id,
        count: 1,
        wear: crate::registry::initial_wear(id),
    };
    if name.starts_with("craft") {
        let index = if name == "craftdiamond" {
            62
        } else if name == "craftgold" {
            57
        } else if name == "craftsword" {
            54
        } else {
            52
        };
        w.bag.slots.fill(Stack::default());
        let recipe = &crate::content::RECIPES[index];
        let material = recipe.cost[0].0 as u16;
        let cells: &[(usize, u16)] = if name == "craftsword" {
            &[(0, material), (3, material), (6, 15)]
        } else {
            &[
                (0, material),
                (1, material),
                (2, material),
                (4, 15),
                (7, 15),
            ]
        };
        for &(slot, id) in cells {
            w.grid.cells[slot] = Stack {
                id,
                count: 2,
                wear: 0,
            };
        }
        w.set(62, 10, 65, 9);
    }
    if name.starts_with("mine") {
        w.set(
            60,
            11,
            62,
            if name == "mineaxe" {
                5
            } else if name == "mineshovel" {
                2
            } else {
                3
            },
        );
    }
    if name == "attack" {
        let mut a = World::generate(4040).actors[0].clone();
        a.kind = 3;
        a.health = 20;
        a.pos = [60.5, 10., 62.5];
        w.actors.push(a);
    }
    if name == "till" {
        w.set(60, 9, 62, 2);
        w.player[4] = -0.7;
    }
    w.sync_bag();
}
