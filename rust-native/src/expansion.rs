//! New native IDs are explicit; commercial source pixels remain in a private texture sidecar.
use crate::bag::{Bag, Stack};
pub const ITEMS: &[(u16, &str)] = &[
    (64, "PAPER"),
    (65, "BOOK"),
    (66, "WHEAT"),
    (67, "BREAD"),
    (68, "STRING"),
    (69, "LEATHER"),
    (70, "FLINT"),
    (71, "CLAY BALL"),
    (72, "BRICK ITEM"),
    (73, "RAW BEEF"),
    (74, "COOKED PORK"),
    (75, "CARROT"),
    (76, "POTATO"),
    (77, "BEETROOT"),
    (78, "PUMPKIN SEEDS"),
    (79, "MELON SLICE"),
    (80, "RED DYE"),
    (81, "BLUE DYE"),
    (82, "WHITE DYE"),
    (83, "BLACK DYE"),
    (84, "GLASS BOTTLE"),
    (85, "GOLD INGOT"),
    (86, "DIAMOND"),
    (87, "IRON NUGGET"),
    (88, "WHEAT SEEDS"),
    (89, "BAKED POTATO"),
    (90, "WOOD HOE"),
    (91, "BONE MEAL"),
];
pub fn name(id: u16) -> Option<&'static str> {
    if id == 230 {
        return Some("LAVA BUCKET");
    }
    if (263..=273).contains(&id) {
        return Some(
            [
                "ANCIENT DEBRIS",
                "NETHERITE SCRAP",
                "NETHERITE INGOT",
                "NETHERITE SWORD",
                "NETHERITE PICKAXE",
                "CROSSBOW",
                "RESPAWN ANCHOR",
                "CAMPFIRE",
                "TOTEM OF UNDYING",
                "TRIDENT",
                "MACE",
            ][(id - 263) as usize],
        );
    }
    if (254..=262).contains(&id) {
        return Some(
            [
                "RAIL",
                "POWERED RAIL",
                "DETECTOR RAIL",
                "MINECART",
                "OAK BOAT",
                "FISHING ROD",
                "RAW COD",
                "COOKED COD",
                "GRAVEL",
            ][(id - 254) as usize],
        );
    }
    if (248..=253).contains(&id) {
        return Some(
            [
                "REDSTONE REPEATER",
                "STONE BUTTON",
                "PISTON",
                "STICKY PISTON",
                "HOPPER",
                "DAYLIGHT SENSOR",
            ][(id - 248) as usize],
        );
    }
    if id == 247 {
        return Some("RAINBOW WOOL");
    }
    if (243..=246).contains(&id) {
        return Some(
            [
                "SWIFTNESS POTION",
                "REGEN POTION",
                "FIRE RESIST POTION",
                "STRENGTH POTION",
            ][(id - 243) as usize],
        );
    }
    if (233..=239).contains(&id) {
        return Some(
            [
                "REDSTONE DUST",
                "REDSTONE TORCH",
                "LEVER",
                "PRESSURE PLATE",
                "REDSTONE LAMP",
                "TNT",
                "BREWING STAND",
            ][(id - 233) as usize],
        );
    }
    if id == 232 {
        return Some("ENCHANT TABLE");
    }
    if id == 231 {
        return Some("ANVIL");
    }
    if (225..=229).contains(&id) {
        return Some(
            [
                "PIG SPAWN EGG",
                "SHEEP SPAWN EGG",
                "CHICKEN SPAWN EGG",
                "COW SPAWN EGG",
                "NAME TAG",
            ][(id - 225) as usize],
        );
    }
    if (222..=224).contains(&id) {
        return Some(["FLINT AND STEEL", "END EYE", "END FRAME"][(id - 222) as usize]);
    }
    if let Some(it) = crate::addons::item(id) {
        return Some(&it.label);
    }
    if (193..=213).contains(&id) {
        return Some(
            [
                "FRESH EGG",
                "FRIED EGG",
                "FRESH MILK",
                "FARM SHEARS",
                "RUBY BERRY",
                "TOMATO",
                "TOMATO SOUP",
                "BERRY TART",
                "COMPOST BOX",
                "HAY BALE",
                "ORCHARD TILE",
                "BLUE TIMBER",
                "SUN WEAVE",
                "BARN BRICK",
                "CUSTARD",
                "BERRY MILK",
                "BEET STEW",
                "SEED CAKE",
                "FIELD LUNCH",
                "OAT BISCUIT",
                "ROAST TOMATO",
            ][(id - 193) as usize],
        );
    }
    if (187..=192).contains(&id) {
        return Some(
            [
                "WILD MINT",
                "MINT TEA",
                "HILL PIE",
                "RIVER LANTERN",
                "CAVE LENS",
                "MINT LOAF",
            ][(id - 187) as usize],
        );
    }
    if (177..=186).contains(&id) {
        return Some(crate::content::NAMES[(id - 82) as usize]);
    }
    if (155..=170).contains(&id) {
        return Some(crate::content::NAMES[(id - 76) as usize]);
    }
    if (171..=176).contains(&id) {
        return Some(
            [
                "JADE",
                "ROOT STEW",
                "MELON TART",
                "TRAIL RATION",
                "HARVEST LOAF",
                "TRAVEL MAP",
            ][(id - 171) as usize],
        );
    }
    if id == 125 {
        return Some("RAW GOLD");
    }
    if (141..=154).contains(&id) {
        return Some(
            [
                "WOOL HELM",
                "WOOL VEST",
                "WOOL LEGGINGS",
                "WOOL BOOTS",
                "IRON HELM",
                "IRON VEST",
                "IRON LEGGINGS",
                "IRON BOOTS",
                "GEM HELM",
                "GEM VEST",
                "GEM LEGGINGS",
                "GEM BOOTS",
                "SHIELD",
                "BOW",
            ][(id - 141) as usize],
        );
    }
    if (126..=137).contains(&id) {
        return Some(crate::content::NAMES[(id - 59) as usize]);
    }
    if (138..=140).contains(&id) {
        return Some(["SUN SHARD", "MOON SHARD", "ORE FINDER"][(id - 138) as usize]);
    }
    ITEMS
        .iter()
        .find(|(n, _)| *n == id)
        .map(|x| x.1)
        .or_else(|| crate::production::name(id))
        .or_else(|| crate::tools::name(id))
}
pub fn block_tile(id: u8, face: usize) -> Option<usize> {
    if (47..=60).contains(&id) {
        Some(
            128 + (id as usize - 47) * 3
                + if face == 2 {
                    1
                } else if face == 3 {
                    2
                } else {
                    0
                },
        )
    } else {
        None
    }
}
pub fn uv(tile: usize, t: [f32; 2]) -> [f32; 2] {
    let n = tile - 128;
    [
        ((n % 16) * 16) as f32 / 256. + (0.5 + t[0] * 15.) / 256.,
        (128 + (n / 16) * 16) as f32 / 128. + (0.5 + t[1] * 15.) / 128.,
    ]
}
pub fn item_sprite(id: u16) -> Option<[f32; 2]> {
    match id {
        263 => return Some([96., 496.]),
        264 => return Some([176., 496.]),
        265 => return Some([192., 496.]),
        266 => return Some([208., 496.]),
        267 => return Some([224., 496.]),
        268 => return Some([240., 496.]),
        269 => return Some([128., 496.]),
        270 => return Some([160., 496.]),
        271 => return Some([192., 464.]),
        272 => return Some([208., 464.]),
        273 => return Some([224., 464.]),
        _ => {}
    }
    if (254..=262).contains(&id) {
        return Some([((id as usize - 254 + 6) * 16) as f32, 480.]);
    }
    if (248..=253).contains(&id) {
        return Some([((id as usize - 248) * 16) as f32, 480.]);
    }
    if id == 247 {
        return Some([176., 432.]);
    }
    if (243..=246).contains(&id) {
        return Some([(112 + (id as usize - 243) * 16) as f32, 432.]);
    }
    if (233..=239).contains(&id) {
        return Some([((id as usize - 233) * 16) as f32, 432.]);
    }
    if (222..=232).contains(&id) {
        return Some([((id - 222) * 16) as f32, 400.]);
    }
    if (214..=221).contains(&id) {
        return Some([((id - 214) * 16) as f32, 368.]);
    }
    if (155..=213).contains(&id) {
        return Some([
            ((id - 155) % 16) as f32 * 16.,
            288. + ((id - 155) / 16) as f32 * 16.,
        ]);
    }
    if id == 125 {
        return Some([240., 240.]);
    }
    if (141..=154).contains(&id) {
        return Some([(id - 141) as f32 * 16., 272.]);
    }
    if (126..=140).contains(&id) {
        return Some([((id - 126) as f32) * 16., 256.]);
    }
    if let Some(p) = crate::tools::sprite(id) {
        return Some(p);
    }
    if let Some(p) = crate::production::sprite(id) {
        return Some(p);
    }
    if (64..=91).contains(&id) {
        let n = 64 + id as usize - 64;
        Some([((n % 16) * 16) as f32, (128 + (n / 16) * 16) as f32])
    } else {
        None
    }
}
pub fn fallback_atlas(p: &mut [u8]) {
    crate::art_pack::paint_expansion_fallback(p);
}
pub fn load_texture(path: &std::path::Path) -> std::io::Result<Option<Vec<u8>>> {
    if !path.exists() {
        return Ok(None);
    }
    let b = std::fs::read(path)?;
    const LEN: usize = 256 * 128 * 4 + 3 * 64 * 64 * 4;
    if b.len() != 16 + LEN
        || &b[..8] != b"BRKEXP01"
        || crate::world::checksum(&b[16..]) != u64::from_le_bytes(b[8..16].try_into().unwrap())
    {
        return Err(std::io::Error::other("invalid expansion texture"));
    }
    Ok(Some(b[16..].to_vec()))
}
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    for id in 64..=87 {
        let mut b = Bag::default();
        b.add(Stack {
            id,
            count: 65,
            wear: 0,
        })
        .unwrap();
        assert_eq!(b.total(id), 65);
        assert_eq!(crate::bag::decode(&crate::bag::encode(&b)).unwrap(), b);
    }
    for index in 21..37 {
        let mut w = crate::v010::arena();
        w.actors.clear();
        w.player = [60.5, 10., 60.5, 0., 0.];
        w.set(62, 10, 60, 9);
        w.creative = false;
        w.bag.slots.fill(Stack::default());
        w.bag.cursor = Stack::default();
        let r = &crate::content::RECIPES[index];
        for (id, n) in r.cost {
            w.bag
                .add(Stack {
                    id: *id as u16,
                    count: *n,
                    wear: 0,
                })
                .unwrap();
        }
        w.sync_bag();
        w.craft(index).unwrap();
        if let crate::content::Output::Item(id, n) = r.output {
            assert_eq!(w.bag.total(id as u16), n);
        }
        assert!(w.bag.validate().is_ok());
    }
    println!("V018_CRAFT16_EXPANDED_INGREDIENTS_DIRECT_BAG_OUTPUT_CONSERVATION_PASS");
    let mut w = crate::v010::arena();
    w.actors.clear();
    w.player = [50., 10., 50., 0., 0.];
    for id in 47..=59 {
        let x = 70 + (id - 47) as i32;
        w.set(x, 10, 70, id);
    }
    w.bag.slots[0] = Stack {
        id: 64,
        count: 32,
        wear: 0,
    };
    w.sync_bag();
    let p = dir.join("v018-expansion.bin");
    w.save(&p)?;
    let r = crate::world::World::load(&p)?;
    assert_eq!(r.bag, w.bag);
    assert_eq!(r.blocks, w.blocks);
    std::fs::remove_file(p)?;
    drop(r);
    drop(w);
    let mut placed = crate::v010::arena();
    placed.actors.clear();
    placed.creative = false;
    placed.player = [50., 10., 50., 0., 0.];
    for id in 47..=59 {
        placed.bag.slots.fill(Stack::default());
        placed.bag.cursor = Stack::default();
        placed.bag.hotbar = 0;
        placed.bag.slots[0] = Stack {
            id: id as u16,
            count: 2,
            wear: 0,
        };
        placed.sync_bag();
        let p = [70 + (id - 47) as i32, 10, 70];
        placed.set(p[0], 9, p[2], 3);
        placed.place(p).unwrap();
        assert_eq!(placed.get(p[0], p[1], p[2]), id);
        assert_eq!(placed.bag.total(id as u16), 1);
    }
    assert_eq!(placed.job_sites.len(), 3);
    drop(placed);
    println!("V018_PLACE13_BAG_COST_JOBINDEX_PASS");
    let mut cap = crate::v010::arena();
    cap.actors.clear();
    cap.player = [50., 10., 50., 0., 0.];
    for x in 20..148 {
        assert!(cap.set(x, 10, 70, 47));
    }
    cap.bag.slots.fill(Stack::default());
    cap.bag.cursor = Stack::default();
    cap.bag.slots[0] = Stack {
        id: 47,
        count: 1,
        wear: 0,
    };
    cap.sync_bag();
    let old = cap.bag.clone();
    assert!(cap.place([150, 10, 70]).is_err());
    assert_eq!(cap.bag, old);
    assert_eq!(cap.job_sites.len(), 128);
    assert_eq!(cap.get(150, 10, 70), 0);
    for (id, food, _) in [
        (67, 5, 6.),
        (73, 3, 1.8),
        (74, 8, 12.8),
        (75, 3, 3.6),
        (76, 1, 0.6),
        (77, 1, 1.2),
        (79, 2, 1.2),
    ] {
        let mut w = crate::v010::arena();
        w.creative = false;
        w.bag.slots.fill(Stack::default());
        w.bag.slots[0] = Stack {
            id,
            count: 2,
            wear: 0,
        };
        w.hunger.food = 1;
        w.hunger.saturation = 0.;
        w.sync_bag();
        w.eat_selected().unwrap();
        assert_eq!(w.hunger.food, 1 + food);
        assert_eq!(w.bag.total(id), 1);
    }
    for (input, output) in [(4, 51), (71, 72), (30, 74)] {
        let mut f = crate::containers::Furnace::default();
        f.input = Stack {
            id: input,
            count: 2,
            wear: 0,
        };
        f.fuel = Stack {
            id: 14,
            count: 1,
            wear: 0,
        };
        for _ in 0..199 {
            assert!(!f.tick().unwrap());
        }
        assert!(f.tick().unwrap());
        assert_eq!(
            f.output,
            Stack {
                id: output,
                count: 1,
                wear: 0
            }
        );
        assert_eq!(f.input.count, 1);
        assert_eq!(f.burn, 1400);
    }
    println!("V018_FURNACE_GLASS_BRICK_COOKED_PORK200TICKS_PASS");
    drop(cap);
    for (input, output) in [(4, 51), (71, 72), (30, 74)] {
        let mut q = crate::v010::arena();
        q.actors.clear();
        q.creative = true;
        q.player = [65.5, 10., 65.5, 0., 0.];
        q.place_object([61, 10, 61], 17).unwrap();
        q.enable_containers().unwrap();
        q.bag.slots.fill(Stack::default());
        q.bag.cursor = Stack::default();
        q.bag.slots[0] = Stack {
            id: input,
            count: 2,
            wear: 0,
        };
        q.bag.slots[1] = Stack {
            id: 14,
            count: 1,
            wear: 0,
        };
        q.sync_bag();
        let i = q.object_at([61, 10, 61]).unwrap();
        q.container_click(i, 3, false, true).unwrap();
        q.container_click(i, 4, false, true).unwrap();
        for _ in 0..200 {
            q.tick_containers(0.05);
        }
        assert_eq!(
            q.container_slots(i).unwrap()[2],
            Stack {
                id: output,
                count: 1,
                wear: 0
            }
        );
        let path = dir.join("v018-furnace-ui.bin");
        q.save(&path)?;
        let mut reopened = crate::world::World::load(&path)?;
        assert_eq!(reopened.containers, q.containers);
        reopened.container_click(i, 2, false, true).unwrap();
        assert_eq!(reopened.bag.total(output), 1);
        assert_eq!(reopened.container_slots(i).unwrap()[0].count, 1);
        std::fs::remove_file(path)?;
    }
    println!("V018_FURNACE3_CONTAINER_UI_QUICKMOVE_COOK_SAVE_REOPEN_COLLECT_PASS");

    println!("V018_JOB_LIMIT_PLACEMENT_ROLLBACK_FOOD7_PROFILES_PASS");
    println!("V018_EXPANSION13BLOCK24ITEM_TYPED_STACK_SAVE_REOPEN_PASS");
    Ok(())
}

// Disposable main-loop scenes: no personal saves are opened by this path.
pub fn fixture(w: &mut crate::world::World, name: &str) {
    if name == "reload" || name == "smeltreload" {
        return;
    }
    *w = crate::v010::arena();
    w.actors.clear();
    w.creative = true;
    w.player = [66.5, 12., 72.5, 0., -0.38];
    w.bag.slots.fill(Stack::default());
    w.bag.cursor = Stack::default();
    if name == "blocks" {
        for id in 47..=59 {
            w.set(60 + (id - 47) as i32, 10, 64, id);
        }
    } else if name.starts_with("profession") || name.starts_with("trade") {
        crate::reported_v015::fixture(w, "villager");
        let prof = name.as_bytes().last().unwrap() - b'0';
        w.game_time = 100.;
        w.enable_economy();
        w.set(62, 10, 61, 46 + prof);
        w.place_object([64, 10, 60], 18).unwrap();
        w.tick_economy(0.05);
        assert_eq!(w.economy.traders[0].profession, prof);
        w.economy.traders[0].choice = 0;
        if name.starts_with("trade") {
            let o = crate::trading::offers(&w.economy.traders[0]).unwrap()[0];
            w.bag.slots.fill(Stack::default());
            w.bag.slots[0] = Stack {
                id: o.input,
                count: o.cost * 2,
                wear: 0,
            };
        }
    } else if name.starts_with("smelt") {
        let input = match name {
            "smelt1" => 4,
            "smelt2" => 71,
            _ => 30,
        };
        w.player = [60.5, 10., 65.5, 0., -0.2];
        w.place_object([60, 10, 62], 17).unwrap();
        w.enable_containers().unwrap();
        w.bag.slots[0] = Stack {
            id: input,
            count: 2,
            wear: 0,
        };
        w.bag.slots[1] = Stack {
            id: 14,
            count: 1,
            wear: 0,
        };
    } else if name == "craft" || name == "grid" {
        w.creative = false;
        w.player = [60.5, 10., 64.5, 0., -0.2];
        w.set(62, 10, 64, 9);
        if name == "craft" {
            w.bag
                .add(Stack {
                    id: 37,
                    count: 2,
                    wear: 0,
                })
                .unwrap();
            w.bag
                .add(Stack {
                    id: 8,
                    count: 4,
                    wear: 0,
                })
                .unwrap();
        } else {
            for (i, id) in [(0, 37), (1, 37), (3, 8), (4, 8), (6, 8), (7, 8)] {
                w.grid.cells[i] = Stack {
                    id,
                    count: 1,
                    wear: 0,
                };
            }
        }
    } else {
        for (i, (id, _)) in ITEMS.iter().take(24).enumerate() {
            w.bag.slots[i] = Stack {
                id: *id,
                count: 16,
                wear: 0,
            };
        }
        for id in 47..=58 {
            w.bag
                .add(Stack {
                    id: id as u16,
                    count: 16,
                    wear: 0,
                })
                .unwrap();
        }
    }
    w.sync_bag();
    println!("V018_CONTENT_FIXTURE {}", name);
}
