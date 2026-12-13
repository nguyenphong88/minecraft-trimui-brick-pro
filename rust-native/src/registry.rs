//! Typed bridge for native v8 IDs. These are BrickRust definitions, NOT a
//! complete Minecraft registry. Numeric IDs are only for our legacy save codec.
//! Separate constructors prevent interpreting an item number as a fluid state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockId(u8);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemId(u16);
#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub id: ItemId,
    pub key: &'static str,
    pub stack_limit: u16,
    pub max_wear: u16,
}
pub const BLOCK_KEYS: [&str; 63] = [
    "brickrust:air",
    "brickrust:grass",
    "brickrust:dirt",
    "brickrust:stone",
    "brickrust:sand",
    "brickrust:wood",
    "brickrust:leaves",
    "brickrust:brick",
    "brickrust:planks",
    "brickrust:workbench",
    "brickrust:glowstone",
    "brickrust:cut_stone",
    "brickrust:cobble",
    "brickrust:coal_ore",
    "brickrust:legacy_coal",
    "brickrust:legacy_stick",
    "brickrust:chest",
    "brickrust:furnace",
    "brickrust:bed_foot",
    "brickrust:door_lower_closed",
    "brickrust:torch",
    "brickrust:tall_grass",
    "brickrust:flower",
    "brickrust:water_source",
    "brickrust:sapling",
    "brickrust:door_lower_open",
    "brickrust:bed_head",
    "brickrust:door_upper_closed",
    "brickrust:door_upper_open",
    "brickrust:water_level_1",
    "brickrust:water_level_2",
    "brickrust:water_level_3",
    "brickrust:water_level_4",
    "brickrust:water_level_5",
    "brickrust:water_level_6",
    "brickrust:water_level_7",
    "brickrust:water_level_8",
    "brickrust:water_level_9",
    "brickrust:water_level_10",
    "brickrust:water_level_11",
    "brickrust:water_level_12",
    "brickrust:water_level_13",
    "brickrust:water_level_14",
    "brickrust:water_level_15",
    "brickrust:iron_ore",
    "brickrust:wood_slab",
    "brickrust:waterlogged_wood_slab",
    "brickrust:smithing_table",
    "brickrust:fletching_table",
    "brickrust:loom",
    "brickrust:bookshelf",
    "brickrust:glass",
    "brickrust:stone_bricks",
    "brickrust:iron_block",
    "brickrust:gold_block",
    "brickrust:coal_block",
    "brickrust:obsidian",
    "brickrust:terracotta",
    "brickrust:red_wool",
    "brickrust:blue_wool",
    "brickrust:farmland",
    "brickrust:crop",
    "brickrust:placed_leaves",
];
pub const ITEMS: [ItemDef; 109] = [
    ItemDef {
        id: ItemId(1),
        key: "brickrust:grass",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(2),
        key: "brickrust:dirt",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(3),
        key: "brickrust:stone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(4),
        key: "brickrust:sand",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(5),
        key: "brickrust:wood",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(6),
        key: "brickrust:leaves",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(7),
        key: "brickrust:brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(8),
        key: "brickrust:planks",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(9),
        key: "brickrust:workbench",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(10),
        key: "brickrust:glowstone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(11),
        key: "brickrust:cut_stone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(12),
        key: "brickrust:cobble",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(13),
        key: "brickrust:coal_ore",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(14),
        key: "brickrust:coal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(15),
        key: "brickrust:stick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(16),
        key: "brickrust:chest",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(17),
        key: "brickrust:furnace",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(18),
        key: "brickrust:bed",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(19),
        key: "brickrust:door",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(20),
        key: "brickrust:torch",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(21),
        key: "brickrust:tall_grass",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(22),
        key: "brickrust:flower",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(23),
        key: "brickrust:water_legacy",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(24),
        key: "brickrust:sapling",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(29),
        key: "brickrust:wool",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(30),
        key: "brickrust:raw_meat",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(32),
        key: "brickrust:bucket",
        stack_limit: 16,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(33),
        key: "brickrust:water_bucket",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(34),
        key: "brickrust:gunpowder",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(35),
        key: "brickrust:bone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(36),
        key: "brickrust:arrow",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(37),
        key: "brickrust:iron_ingot",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(38),
        key: "brickrust:wood_slab",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(44),
        key: "brickrust:iron_ore",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(240),
        key: "brickrust:wood_pick",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(241),
        key: "brickrust:stone_pick",
        stack_limit: 1,
        max_wear: 140,
    },
    ItemDef {
        id: ItemId(242),
        key: "brickrust:axe",
        stack_limit: 1,
        max_wear: 100,
    },
    ItemDef {
        id: ItemId(39),
        key: "brickrust:emerald",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(47),
        key: "brickrust:smithing_table",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(48),
        key: "brickrust:fletching_table",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(49),
        key: "brickrust:loom",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(50),
        key: "brickrust:bookshelf",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(51),
        key: "brickrust:glass",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(52),
        key: "brickrust:stone_bricks",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(53),
        key: "brickrust:iron_block",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(54),
        key: "brickrust:gold_block",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(55),
        key: "brickrust:coal_block",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(56),
        key: "brickrust:obsidian",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(57),
        key: "brickrust:terracotta",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(58),
        key: "brickrust:red_wool",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(59),
        key: "brickrust:blue_wool",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(64),
        key: "brickrust:paper",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(65),
        key: "brickrust:book",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(66),
        key: "brickrust:wheat",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(67),
        key: "brickrust:bread",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(68),
        key: "brickrust:string",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(69),
        key: "brickrust:leather",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(70),
        key: "brickrust:flint",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(71),
        key: "brickrust:clay_ball",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(72),
        key: "brickrust:brick_item",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(73),
        key: "brickrust:beef",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(74),
        key: "brickrust:cooked_porkchop",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(75),
        key: "brickrust:carrot",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(76),
        key: "brickrust:potato",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(77),
        key: "brickrust:beetroot",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(78),
        key: "brickrust:pumpkin_seeds",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(79),
        key: "brickrust:melon_slice",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(80),
        key: "brickrust:red_dye",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(81),
        key: "brickrust:blue_dye",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(82),
        key: "brickrust:white_dye",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(83),
        key: "brickrust:black_dye",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(84),
        key: "brickrust:glass_bottle",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(85),
        key: "brickrust:gold_ingot",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(86),
        key: "brickrust:diamond",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(87),
        key: "brickrust:iron_nugget",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(60),
        key: "brickrust:farmland",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(88),
        key: "brickrust:wheat_seeds",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(89),
        key: "brickrust:baked_potato",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(90),
        key: "brickrust:wood_hoe",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(91),
        key: "brickrust:bone_meal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(92),
        key: "brickrust:charcoal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(93),
        key: "brickrust:raw_chicken",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(94),
        key: "brickrust:cooked_chicken",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(95),
        key: "brickrust:raw_mutton",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(96),
        key: "brickrust:cooked_mutton",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(97),
        key: "brickrust:cooked_beef",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(98),
        key: "brickrust:rotten_flesh",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(99),
        key: "brickrust:feather",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(104),
        key: "brickrust:wooden_axe",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(105),
        key: "brickrust:wooden_sword",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(106),
        key: "brickrust:wooden_shovel",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(107),
        key: "brickrust:stone_sword",
        stack_limit: 1,
        max_wear: 132,
    },
    ItemDef {
        id: ItemId(108),
        key: "brickrust:stone_shovel",
        stack_limit: 1,
        max_wear: 132,
    },
    ItemDef {
        id: ItemId(109),
        key: "brickrust:stone_hoe",
        stack_limit: 1,
        max_wear: 132,
    },
    ItemDef {
        id: ItemId(110),
        key: "brickrust:iron_pickaxe",
        stack_limit: 1,
        max_wear: 251,
    },
    ItemDef {
        id: ItemId(111),
        key: "brickrust:iron_axe",
        stack_limit: 1,
        max_wear: 251,
    },
    ItemDef {
        id: ItemId(112),
        key: "brickrust:iron_sword",
        stack_limit: 1,
        max_wear: 251,
    },
    ItemDef {
        id: ItemId(113),
        key: "brickrust:iron_shovel",
        stack_limit: 1,
        max_wear: 251,
    },
    ItemDef {
        id: ItemId(114),
        key: "brickrust:iron_hoe",
        stack_limit: 1,
        max_wear: 251,
    },
    ItemDef {
        id: ItemId(115),
        key: "brickrust:golden_pickaxe",
        stack_limit: 1,
        max_wear: 33,
    },
    ItemDef {
        id: ItemId(116),
        key: "brickrust:golden_axe",
        stack_limit: 1,
        max_wear: 33,
    },
    ItemDef {
        id: ItemId(117),
        key: "brickrust:golden_sword",
        stack_limit: 1,
        max_wear: 33,
    },
    ItemDef {
        id: ItemId(118),
        key: "brickrust:golden_shovel",
        stack_limit: 1,
        max_wear: 33,
    },
    ItemDef {
        id: ItemId(119),
        key: "brickrust:golden_hoe",
        stack_limit: 1,
        max_wear: 33,
    },
    ItemDef {
        id: ItemId(120),
        key: "brickrust:diamond_pickaxe",
        stack_limit: 1,
        max_wear: 1562,
    },
    ItemDef {
        id: ItemId(121),
        key: "brickrust:diamond_axe",
        stack_limit: 1,
        max_wear: 1562,
    },
    ItemDef {
        id: ItemId(122),
        key: "brickrust:diamond_sword",
        stack_limit: 1,
        max_wear: 1562,
    },
    ItemDef {
        id: ItemId(123),
        key: "brickrust:diamond_shovel",
        stack_limit: 1,
        max_wear: 1562,
    },
    ItemDef {
        id: ItemId(124),
        key: "brickrust:diamond_hoe",
        stack_limit: 1,
        max_wear: 1562,
    },
];
impl BlockId {
    pub fn from_legacy(raw: u8) -> Option<Self> {
        if (raw as usize) < BLOCK_KEYS.len() {
            Some(Self(raw))
        } else {
            None
        }
    }
    pub fn legacy(self) -> u8 {
        self.0
    }
    pub fn key(self) -> &'static str {
        BLOCK_KEYS[self.0 as usize]
    }
}
impl ItemId {
    pub fn from_legacy(raw: u16) -> Option<Self> {
        ITEMS.iter().find(|d| d.id.0 == raw).map(|d| d.id)
    }
    pub const fn legacy(self) -> u16 {
        self.0
    }
    pub fn definition(self) -> &'static ItemDef {
        // Private constructor; all ItemIds originate in this table.
        ITEMS
            .iter()
            .find(|d| d.id == self)
            .expect("registered item")
    }
    pub fn key(self) -> &'static str {
        self.definition().key
    }
}
pub fn item(raw: u16) -> Option<&'static ItemDef> {
    ItemId::from_legacy(raw).map(ItemId::definition)
}
pub fn valid_wear(raw: u16, wear: u16) -> bool {
    item(raw).is_some_and(|d| {
        if d.max_wear == 0 {
            wear == 0
        } else {
            wear > 0 && wear <= d.max_wear
        }
    })
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    use crate::{
        bag::{Bag, Stack},
        world::World,
    };
    let mut keys = std::collections::HashSet::new();
    for d in &ITEMS {
        assert!(keys.insert(d.key));
        assert_eq!(ItemId::from_legacy(d.id.legacy()), Some(d.id));
        assert!(d.key.starts_with("brickrust:"));
        let mut bag = Bag::default();
        let s = Stack {
            id: d.id.legacy(),
            count: d.stack_limit + 1,
            wear: d.max_wear,
        };
        bag.add(s).unwrap();
        bag.validate().unwrap();
        assert_eq!(bag.total(s.id), s.count);
        assert_eq!(crate::bag::decode(&crate::bag::encode(&bag)).unwrap(), bag);
    }
    for raw in 0..=u16::MAX {
        assert_eq!(
            ItemId::from_legacy(raw).is_some(),
            ITEMS.iter().any(|d| d.id.0 == raw)
        );
    }
    let mut blocks = std::collections::HashSet::new();
    for raw in 0..=u8::MAX {
        let id = BlockId::from_legacy(raw);
        assert_eq!(id.is_some(), raw <= crate::content::MAX_BLOCK);
        if let Some(id) = id {
            assert_eq!(id.legacy(), raw);
            assert!(blocks.insert(id.key()));
        }
    }
    assert_eq!(
        BlockId::from_legacy(29).unwrap().key(),
        "brickrust:water_level_1"
    );
    assert_eq!(ItemId::from_legacy(29).unwrap().key(), "brickrust:wool");
    assert_eq!(
        BlockId::from_legacy(38).unwrap().key(),
        "brickrust:water_level_10"
    );
    assert_eq!(
        ItemId::from_legacy(38).unwrap().key(),
        "brickrust:wood_slab"
    );
    let mut bag = Bag::default();
    for bad in [
        Stack {
            id: 65535,
            count: 1,
            wear: 0,
        },
        Stack {
            id: 240,
            count: 1,
            wear: 0,
        },
        Stack {
            id: 240,
            count: 1,
            wear: 61,
        },
        Stack {
            id: 4,
            count: 1,
            wear: 1,
        },
    ] {
        let old = bag.clone();
        assert!(bag.add(bad).is_err());
        assert_eq!(bag, old);
    }
    // Real v8 world save/reopen with all registered item identities and colliding fluid IDs.
    let mut w = World::generate(4040);
    w.bag.enabled = true;
    for (i, d) in ITEMS.iter().enumerate() {
        let stack = Stack {
            id: d.id.legacy(),
            count: 1,
            wear: d.max_wear,
        };
        if i < w.bag.slots.len() {
            w.bag.slots[i] = stack;
        } else {
            // Additional definitions are independently roundtripped above; last goes on cursor.
            w.bag.cursor = stack;
        }
    }
    w.bag.validate().unwrap();
    for raw in [23, 29, 30, 32, 33, 38, 43, 45, 46] {
        w.set(80 + raw as i32, 40, 80, raw);
    }
    let path = dir.join("registry-v8-world.bin");
    w.save(&path)?;
    let reopened = World::load(&path)?;
    assert_eq!(reopened.bag, w.bag);
    for raw in [23, 29, 30, 32, 33, 38, 43, 45, 46] {
        assert_eq!(reopened.get(80 + raw as i32, 40, 80), raw);
    }
    w.bag.cursor = Stack {
        id: 38,
        count: 31,
        wear: 0,
    };
    w.save(&path)?;
    assert_eq!(World::load(&path)?.bag, w.bag);
    println!("BRICKRUST_TYPED_REGISTRY_ALL_IDS_NAMESPACE_STACK_INVALID_WEAR_SAVE_REOPEN_PASS");
    Ok(())
}

pub fn initial_wear(id: u16) -> u16 {
    item(id).map(|d| d.max_wear).unwrap_or(0)
}
