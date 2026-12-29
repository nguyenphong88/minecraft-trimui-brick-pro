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
pub const BLOCK_KEYS: [&str; 155] = [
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
    "brickrust:gold_ore",
    "brickrust:gem_ore",
    "brickrust:peeled_log",
    "brickrust:trail",
    "brickrust:ember_rock",
    "brickrust:ash_sand",
    "brickrust:fire_opal",
    "brickrust:frost_stone",
    "brickrust:snow_drift",
    "brickrust:sky_crystal",
    "brickrust:ember_brick",
    "brickrust:frost_tile",
    "brickrust:sun_lantern",
    "brickrust:moon_lantern",
    "brickrust:rune_pillar",
    "brickrust:dusk_mosaic",
    "brickrust:red_clay",
    "brickrust:chalk",
    "brickrust:azure_tile",
    "brickrust:roof_tile",
    "brickrust:thatch",
    "brickrust:willow_planks",
    "brickrust:cut_slate",
    "brickrust:path_brick",
    "brickrust:striped_canopy",
    "brickrust:jade_mosaic",
    "brickrust:brine_stone",
    "brickrust:pine_log",
    "brickrust:pine_boards",
    "brickrust:sun_brick",
    "brickrust:deep_shale",
    "brickrust:jade_ore",
    "brickrust:baking_table",
    "brickrust:mason_bench",
    "brickrust:herb_table",
    "brickrust:river_rock",
    "brickrust:moss_brick",
    "brickrust:cedar_board",
    "brickrust:honey_tile",
    "brickrust:slate_paver",
    "brickrust:mint_crate",
    "brickrust:star_crystal",
    "brickrust:compost_box",
    "brickrust:hay_bale",
    "brickrust:orchard_tile",
    "brickrust:blue_timber",
    "brickrust:sun_weave",
    "brickrust:barn_brick",
    "brickrust:mod_block_0",
    "brickrust:mod_block_1",
    "brickrust:mod_block_2",
    "brickrust:mod_block_3",
    "brickrust:nether_gate",
    "brickrust:nether_axis",
    "brickrust:end_well",
    "brickrust:sift_gate",
    "brickrust:end_frame",
    "brickrust:eye_frame",
    "brickrust:lava",
    "brickrust:anvil",
    "brickrust:enchanting_table",
    "brickrust:redstone_dust_off",
    "brickrust:redstone_dust_on",
    "brickrust:redstone_torch",
    "brickrust:lever_off",
    "brickrust:lever_on",
    "brickrust:pressure_plate",
    "brickrust:redstone_lamp_off",
    "brickrust:redstone_lamp_on",
    "brickrust:tnt",
    "brickrust:brewing_stand",
    "brickrust:rainbow_wool",
    "brickrust:repeater_off",
    "brickrust:repeater_on",
    "brickrust:stone_button_off",
    "brickrust:stone_button_on",
    "brickrust:piston",
    "brickrust:piston_extended",
    "brickrust:sticky_piston",
    "brickrust:sticky_piston_extended",
    "brickrust:piston_head",
    "brickrust:hopper",
    "brickrust:daylight_sensor",
    "brickrust:fire",
    "brickrust:rail",
    "brickrust:powered_rail_off",
    "brickrust:powered_rail_on",
    "brickrust:detector_rail",
    "brickrust:gravel",
    "brickrust:ancient_debris",
    "brickrust:respawn_anchor",
    "brickrust:campfire",
];
pub const ITEMS: [ItemDef; 255] = [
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
    ItemDef {
        id: ItemId(125),
        key: "brickrust:raw_gold",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(126),
        key: "brickrust:ember_rock",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(127),
        key: "brickrust:ash_sand",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(128),
        key: "brickrust:fire_opal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(129),
        key: "brickrust:frost_stone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(130),
        key: "brickrust:snow_drift",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(131),
        key: "brickrust:sky_crystal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(132),
        key: "brickrust:ember_brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(133),
        key: "brickrust:frost_tile",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(134),
        key: "brickrust:sun_lantern",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(135),
        key: "brickrust:moon_lantern",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(136),
        key: "brickrust:rune_pillar",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(137),
        key: "brickrust:dusk_mosaic",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(138),
        key: "brickrust:sun_shard",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(139),
        key: "brickrust:moon_shard",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(140),
        key: "brickrust:ore_finder",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(141),
        key: "brickrust:wool_helm",
        stack_limit: 1,
        max_wear: 60,
    },
    ItemDef {
        id: ItemId(142),
        key: "brickrust:wool_vest",
        stack_limit: 1,
        max_wear: 90,
    },
    ItemDef {
        id: ItemId(143),
        key: "brickrust:wool_leggings",
        stack_limit: 1,
        max_wear: 85,
    },
    ItemDef {
        id: ItemId(144),
        key: "brickrust:wool_boots",
        stack_limit: 1,
        max_wear: 70,
    },
    ItemDef {
        id: ItemId(145),
        key: "brickrust:iron_helm",
        stack_limit: 1,
        max_wear: 165,
    },
    ItemDef {
        id: ItemId(146),
        key: "brickrust:iron_vest",
        stack_limit: 1,
        max_wear: 240,
    },
    ItemDef {
        id: ItemId(147),
        key: "brickrust:iron_leggings",
        stack_limit: 1,
        max_wear: 225,
    },
    ItemDef {
        id: ItemId(148),
        key: "brickrust:iron_boots",
        stack_limit: 1,
        max_wear: 195,
    },
    ItemDef {
        id: ItemId(149),
        key: "brickrust:gem_helm",
        stack_limit: 1,
        max_wear: 363,
    },
    ItemDef {
        id: ItemId(150),
        key: "brickrust:gem_vest",
        stack_limit: 1,
        max_wear: 528,
    },
    ItemDef {
        id: ItemId(151),
        key: "brickrust:gem_leggings",
        stack_limit: 1,
        max_wear: 495,
    },
    ItemDef {
        id: ItemId(152),
        key: "brickrust:gem_boots",
        stack_limit: 1,
        max_wear: 429,
    },
    ItemDef {
        id: ItemId(153),
        key: "brickrust:shield",
        stack_limit: 1,
        max_wear: 260,
    },
    ItemDef {
        id: ItemId(154),
        key: "brickrust:bow",
        stack_limit: 1,
        max_wear: 320,
    },
    ItemDef {
        id: ItemId(155),
        key: "brickrust:red_clay",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(156),
        key: "brickrust:chalk",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(157),
        key: "brickrust:azure_tile",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(158),
        key: "brickrust:roof_tile",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(159),
        key: "brickrust:thatch",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(160),
        key: "brickrust:willow_planks",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(161),
        key: "brickrust:cut_slate",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(162),
        key: "brickrust:path_brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(163),
        key: "brickrust:striped_canopy",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(164),
        key: "brickrust:jade_mosaic",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(165),
        key: "brickrust:brine_stone",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(166),
        key: "brickrust:pine_log",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(167),
        key: "brickrust:pine_boards",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(168),
        key: "brickrust:sun_brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(169),
        key: "brickrust:deep_shale",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(170),
        key: "brickrust:jade_ore",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(171),
        key: "brickrust:jade",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(172),
        key: "brickrust:root_stew",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(173),
        key: "brickrust:melon_tart",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(174),
        key: "brickrust:trail_ration",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(175),
        key: "brickrust:harvest_loaf",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(176),
        key: "brickrust:travel_map",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(177),
        key: "brickrust:baking_table",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(178),
        key: "brickrust:mason_bench",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(179),
        key: "brickrust:herb_table",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(180),
        key: "brickrust:river_rock",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(181),
        key: "brickrust:moss_brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(182),
        key: "brickrust:cedar_board",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(183),
        key: "brickrust:honey_tile",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(184),
        key: "brickrust:slate_paver",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(185),
        key: "brickrust:mint_crate",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(186),
        key: "brickrust:star_crystal",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(187),
        key: "brickrust:wild_mint",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(188),
        key: "brickrust:mint_tea",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(189),
        key: "brickrust:hill_pie",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(190),
        key: "brickrust:river_lantern",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(191),
        key: "brickrust:cave_lens",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(192),
        key: "brickrust:mint_loaf",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(193),
        key: "brickrust:fresh_egg",
        stack_limit: 16,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(194),
        key: "brickrust:fried_egg",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(195),
        key: "brickrust:fresh_milk",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(196),
        key: "brickrust:farm_shears",
        stack_limit: 1,
        max_wear: 64,
    },
    ItemDef {
        id: ItemId(197),
        key: "brickrust:ruby_berry",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(198),
        key: "brickrust:tomato",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(199),
        key: "brickrust:tomato_soup",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(200),
        key: "brickrust:berry_tart",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(201),
        key: "brickrust:compost_box",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(202),
        key: "brickrust:hay_bale",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(203),
        key: "brickrust:orchard_tile",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(204),
        key: "brickrust:blue_timber",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(205),
        key: "brickrust:sun_weave",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(206),
        key: "brickrust:barn_brick",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(207),
        key: "brickrust:custard",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(208),
        key: "brickrust:berry_milk",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(209),
        key: "brickrust:beet_stew",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(210),
        key: "brickrust:seed_cake",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(211),
        key: "brickrust:field_lunch",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(212),
        key: "brickrust:oat_biscuit",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(213),
        key: "brickrust:roast_tomato",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(214),
        key: "brickrust:mod_slot_0",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(215),
        key: "brickrust:mod_slot_1",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(216),
        key: "brickrust:mod_slot_2",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(217),
        key: "brickrust:mod_slot_3",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(218),
        key: "brickrust:mod_slot_4",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(219),
        key: "brickrust:mod_slot_5",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(220),
        key: "brickrust:mod_slot_6",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(221),
        key: "brickrust:mod_slot_7",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(222),
        key: "brickrust:flint_and_steel",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(223),
        key: "brickrust:end_eye",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(224),
        key: "brickrust:end_frame",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(225),
        key: "brickrust:pig_spawn_egg",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(226),
        key: "brickrust:sheep_spawn_egg",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(227),
        key: "brickrust:chicken_spawn_egg",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(228),
        key: "brickrust:cow_spawn_egg",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(229),
        key: "brickrust:name_tag",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(230),
        key: "brickrust:lava_bucket",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(231),
        key: "brickrust:anvil",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(232),
        key: "brickrust:enchanting_table",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(233),
        key: "brickrust:redstone_dust",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(234),
        key: "brickrust:redstone_torch",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(235),
        key: "brickrust:lever",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(236),
        key: "brickrust:pressure_plate",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(237),
        key: "brickrust:redstone_lamp",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(238),
        key: "brickrust:tnt",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(239),
        key: "brickrust:brewing_stand",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(243),
        key: "brickrust:potion_speed",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(244),
        key: "brickrust:potion_regen",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(245),
        key: "brickrust:potion_fire_res",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(246),
        key: "brickrust:potion_strength",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(247),
        key: "brickrust:rainbow_wool",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(248),
        key: "brickrust:repeater",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(249),
        key: "brickrust:stone_button",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(250),
        key: "brickrust:piston",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(251),
        key: "brickrust:sticky_piston",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(252),
        key: "brickrust:hopper",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(253),
        key: "brickrust:daylight_sensor",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(254),
        key: "brickrust:rail",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(255),
        key: "brickrust:powered_rail",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(256),
        key: "brickrust:detector_rail",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(257),
        key: "brickrust:minecart",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(258),
        key: "brickrust:oak_boat",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(259),
        key: "brickrust:fishing_rod",
        stack_limit: 1,
        max_wear: 64,
    },
    ItemDef {
        id: ItemId(260),
        key: "brickrust:raw_cod",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(261),
        key: "brickrust:cooked_cod",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(262),
        key: "brickrust:gravel",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(263),
        key: "brickrust:ancient_debris",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(264),
        key: "brickrust:netherite_scrap",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(265),
        key: "brickrust:netherite_ingot",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(266),
        key: "brickrust:netherite_sword",
        stack_limit: 1,
        max_wear: 2031,
    },
    ItemDef {
        id: ItemId(267),
        key: "brickrust:netherite_pickaxe",
        stack_limit: 1,
        max_wear: 2031,
    },
    ItemDef {
        id: ItemId(268),
        key: "brickrust:crossbow",
        stack_limit: 1,
        max_wear: 465,
    },
    ItemDef {
        id: ItemId(269),
        key: "brickrust:respawn_anchor",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(270),
        key: "brickrust:campfire",
        stack_limit: 64,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(271),
        key: "brickrust:totem_of_undying",
        stack_limit: 1,
        max_wear: 0,
    },
    ItemDef {
        id: ItemId(272),
        key: "brickrust:trident",
        stack_limit: 1,
        max_wear: 250,
    },
    ItemDef {
        id: ItemId(273),
        key: "brickrust:mace",
        stack_limit: 1,
        max_wear: 500,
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
