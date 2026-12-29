mod actors;
mod addons;
mod alchemy;
mod art_pack;
mod assets;
mod audio;
mod automation;
mod background_save;
mod bag;
mod chest_pair;
mod container_world;
mod containers;
mod content;
mod crafting_grid;
mod crossroads;
mod delta;
mod door_model;
mod enchant;
mod expansion;
mod farm_texture_data;
mod farming;
mod foliage;
mod forge;
mod frontier;
mod game;
mod gates;
mod gear;
mod graphics;
mod greenway;
mod hand_animation;
mod hatch;
mod held;
mod highlands;
mod homestead;
mod input;
mod inventory_v013;
mod layout;
mod lifestyle;
mod lobby;
mod mobs;
mod navigation;
mod nether_combat;
mod objects;
mod platform;
mod production;
mod production_food_data;
mod realms;
mod redstone;
mod registry;
mod render_policy;
mod reported_v015;
mod rift;
mod settings;
mod settlers;
mod skin;
mod storage;
mod survival;
mod tools;
mod trading;
mod transport_env;
mod v010;
mod v020;
mod village;
mod water;
mod wilds;
mod wing;
mod workshop;
mod world;
mod world_life;
use audio::{Audio, Sound};
use game::{Menu, UiState};
use platform::*;
use std::{
    ffi::{c_void, CString},
    path::{Path, PathBuf},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use world::World;
static STOP: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
extern "C" fn stopped(_: i32) {
    STOP.store(true, Ordering::Relaxed)
}
#[cfg(unix)]
extern "C" {
    fn signal(sig: i32, handler: usize) -> usize;
}
struct Session {
    window: *mut c_void,
    context: *mut c_void,
    joystick: *mut c_void,
}
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            if !self.joystick.is_null() {
                SDL_JoystickClose(self.joystick)
            }
            SDL_GL_DeleteContext(self.context);
            SDL_DestroyWindow(self.window);
            SDL_Quit()
        }
    }
}
fn value(args: &[String], key: &str) -> Option<String> {
    args.windows(2).find(|x| x[0] == key).map(|x| x[1].clone())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("BRICKRUST_ERROR {e}");
        std::process::exit(1)
    }
}
fn memory_kib(path: &str, field: &str) -> i64 {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|line| line.starts_with(field))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|n| n.parse().ok())
        })
        .unwrap_or(-1)
}
fn notify(text: &mut String, timer: &mut Instant, s: &str) {
    *text = s.into();
    *timer = Instant::now();
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(path) = value(&args, "--test-gates") {
        gates::test(Path::new(&path))?;
        hatch::test(&Path::new(&path).join("eggs"))?;
        greenway::test(&Path::new(&path).join("village"))?;
        forge::test(&Path::new(&path).join("forge"))?;
        enchant::test(&Path::new(&path).join("enchant"))?;
        redstone::test(&Path::new(&path).join("redstone"))?;
        alchemy::test(&Path::new(&path).join("alchemy"))?;
        art_pack::test(&Path::new(&path).join("art_pack"))?;
        automation::test(&Path::new(&path).join("automation"))?;
        transport_env::test(&Path::new(&path).join("transport"))?;
        nether_combat::test(&Path::new(&path).join("nether_combat"))?;
        return Ok(());
    }
    if let Some(path) = value(&args, "--test-lobby") {
        lobby::test(Path::new(&path))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v032") {
        highlands::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        settlers::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        crossroads::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v031") {
        homestead::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v030") {
        workshop::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v029") {
        wilds::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v028") {
        village::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v027") {
        gear::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v026") {
        realms::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v025") {
        frontier::test(Path::new(&value(&args, "--self-test").unwrap()))?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v024-leaf") {
        let p =
            PathBuf::from(value(&args, "--self-test").unwrap_or_else(|| "/tmp/contracts".into()));
        foliage::self_test(&p)?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v024-io") {
        let d =
            PathBuf::from(value(&args, "--self-test").unwrap_or_else(|| "/tmp/contracts".into()));
        background_save::self_test(&d)?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v023") {
        let p =
            PathBuf::from(value(&args, "--self-test").unwrap_or_else(|| "/tmp/contracts".into()));
        tools::self_test(&p)?;
        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v022") {
        let dir =
            PathBuf::from(value(&args, "--self-test").unwrap_or_else(|| "/tmp/contracts".into()));
        let prod = dir.join("production-v022");
        if prod.exists() {
            return Err("fixture subdirectory already exists".into());
        }
        std::fs::create_dir_all(&prod)?;
        std::fs::copy(dir.join("actual-v16.bin"), prod.join("actual-v16.bin"))?;
        production::self_test(&prod)?;
        std::fs::remove_dir_all(&prod)?;

        return Ok(());
    }
    if value(&args, "--self-test-phase").as_deref() == Some("v021") {
        render_policy::self_test()?;
        graphics::frustum_self_test();
        v020::self_test(Path::new(
            &value(&args, "--self-test").unwrap_or_else(|| "/tmp/contracts".into()),
        ))?;
        return Ok(());
    }
    if let Some(dir) = value(&args, "--self-test") {
        if value(&args, "--self-test-phase").as_deref() == Some("v020") {
            v020::self_test(Path::new(&dir))?;
            return Ok(());
        }
        if let Some(module) = value(&args, "--self-test-phase")
            .and_then(|v| v.strip_prefix("module:").map(str::to_owned))
        {
            match module.as_str() {
                "registry" => {
                    registry::self_test(Path::new(&dir))?;
                }
                "world" => {
                    world::self_test(Path::new(&dir))?;
                }
                "game" => {
                    game::self_test()?;
                }
                "actors" => {
                    actors::self_test()?;
                }
                "storage" => {
                    storage::self_test(Path::new(&dir))?;
                }
                "settings" => {
                    settings::self_test(Path::new(&dir))?;
                }
                "skin" => {
                    skin::self_test(Path::new(&dir))?;
                }
                "objects" => {
                    objects::self_test(Path::new(&dir))?;
                }
                "water" => {
                    water::self_test(Path::new(&dir))?;
                }
                "held" => {
                    held::self_test();
                }
                "bag" => {
                    bag::self_test(Path::new(&dir))?;
                }
                "v010" => {
                    v010::self_test(Path::new(&dir))?;
                }
                "lifestyle" => {
                    lifestyle::self_test(Path::new(&dir))?;
                }
                "container_world" => {
                    container_world::self_test(Path::new(&dir))?;
                }
                "containers" => {
                    containers::self_test(Path::new(&dir))?;
                }
                "crafting_grid" => {
                    crafting_grid::self_test(Path::new(&dir))?;
                }
                "reported_v015" => {
                    reported_v015::self_test(Path::new(&dir))?;
                }
                "survival" => {
                    survival::self_test(Path::new(&dir))?;
                }
                "inventory_v013" => {
                    inventory_v013::self_test(Path::new(&dir))?;
                }
                "expansion" => {
                    expansion::self_test(Path::new(&dir))?;
                }
                "navigation" => {
                    navigation::self_test()?;
                }
                "trading" => {
                    trading::self_test(Path::new(&dir))?;
                }
                "world_life" => {
                    world_life::self_test(Path::new(&dir))?;
                }
                "farming" => {
                    farming::self_test(Path::new(&dir))?;
                }
                "chest_pair" => {
                    chest_pair::self_test(Path::new(&dir))?;
                }
                "graphics" => {
                    graphics::texture_self_test();
                    graphics::bed_self_test();
                }
                "door_model" => {
                    door_model::self_test();
                    door_model::world_test(Path::new(&dir))?;
                }
                _ => return Err("unknown selftest module".into()),
            }
            return Ok(());
        }
        hand_animation::self_test();
        let phase = value(&args, "--self-test-phase");
        if phase.as_deref() != Some("legacy") {
            world_life::self_test(Path::new(&dir))?;
            farming::self_test(Path::new(&dir))?;
            chest_pair::self_test(Path::new(&dir))?;
            expansion::self_test(Path::new(&dir))?;
            door_model::self_test();
            door_model::world_test(Path::new(&dir))?;
            navigation::self_test()?;
            trading::self_test(Path::new(&dir))?;
            container_world::self_test(Path::new(&dir))?;
            containers::self_test(Path::new(&dir))?;
            crafting_grid::self_test(Path::new(&dir))?;
            reported_v015::self_test(Path::new(&dir))?;
            survival::self_test(Path::new(&dir))?;
            inventory_v013::self_test(Path::new(&dir))?;
        }
        if phase.as_deref() == Some("expansion") {
            return Ok(());
        }
        registry::self_test(Path::new(&dir))?;
        world::self_test(Path::new(&dir))?;
        game::self_test()?;
        actors::self_test()?;
        storage::self_test(Path::new(&dir))?;
        settings::self_test(Path::new(&dir))?;
        graphics::texture_self_test();
        input::emote_contract();
        skin::self_test(Path::new(&dir))?;
        objects::self_test(Path::new(&dir))?;
        water::self_test(Path::new(&dir))?;
        held::self_test();
        bag::self_test(Path::new(&dir))?;
        v010::self_test(Path::new(&dir))?;
        lifestyle::self_test(Path::new(&dir))?;
        graphics::bed_self_test();
        return Ok(());
    }
    if let Some(p) = value(&args, "--pack-self-test") {
        assets::self_test(Path::new(&p))?;
        return Ok(());
    }
    if let Some(p) = value(&args, "--audio-demo") {
        audio::write_demo(Path::new(&p))?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--audio-self-test") {
        audio::self_test()?;
        return Ok(());
    }
    if args.iter().any(|s| s == "--input-self-test") {
        unsafe {
            platform::input_contract()?;
        }
        return Ok(());
    }
    if args.iter().any(|s| s == "--version") {
        println!("BrickRust0.44.0-ALPHA original Rust voxel game; ARM64 Stock OS target");
        return Ok(());
    }
    let input_file = value(&args, "--input-config");
    let mut mapping = input::Mapping::load(input_file.as_deref().map(Path::new))?;
    println!("INPUT_MAPPING {:?}", mapping);
    let data = PathBuf::from(value(&args, "--data-dir").unwrap_or("data".into()));
    std::fs::create_dir_all(&data)?;
    addons::init(&data);
    let lobby_demo = value(&args, "--fixture-lobby");
    let start_title = lobby_demo.is_some()
        || !args
            .iter()
            .any(|s| s.starts_with("--fixture") || s == "--no-help" || s == "--frames");
    addons::select(if start_title {
        0
    } else {
        storage::active(&data)?
    });
    let mut settings = settings::Settings::load(&data)?;
    if args.iter().any(|s| s == "--fixture-front-camp") {
        settings.front_camera = true;
        settings.third_person = true;
    }
    if args.iter().any(|s| s == "--fixture-third-person") {
        settings.third_person = true;
    }
    let art = if data.join("bedrock.brpack").is_file()
        || !data.join("resources/bedrock.brpack").is_file()
    {
        data.clone()
    } else {
        data.join("resources")
    };
    let mut skins = skin::Catalog::load(&data);
    println!(
        "BRICKRUST_ART profile={} skins={} expansion={} water=animated",
        if art.join("bedrock.brpack").is_file() {
            "local"
        } else {
            "builtin"
        },
        skins.entries.len(),
        art.join("expansion.brtex").is_file()
    );
    println!("SKIN_CURRENT {}", skins.entries[skins.selected].0);
    let mut front = lobby::Lobby::new(&data, skins.selected);
    let mut slot = if start_title {
        0
    } else {
        storage::active(&data)?
    };
    let mut save = storage::slot_path(&data, slot);
    let mut w = if start_title
        || args
            .iter()
            .any(|s| s == "--fixture-highlands" || s == "--fixture-road" || s == "--fixture-gate")
    {
        World::blank(4040)
    } else if save.exists() {
        println!("LOAD_EXISTING_WORLD {}", save.display());
        World::load(&save)?
    } else {
        println!("GENERATE_NEW_WORLD seed=4040");
        World::generate(4040)
    };
    let journey = args
        .iter()
        .any(|a| a == "--fixture-travel" || a == "--fixture-v026");
    let modern = journey
        || !args.iter().any(|a| a.starts_with("--fixture-"))
        || args.iter().any(|a| a == "--fixture-v010");
    if modern {
        w.enable_slots();
    }
    if args.iter().any(|a| a == "--fixture-far") {
        w.player = w.tour_position(145, 145);
        w.dirty = true;
    }
    println!("WORLD_LOADED seed={} pos={:?} blocks_checksum={:016x} creative={} health={} inventory={:?} tools={:?}",w.seed,w.player,world::checksum(&w.blocks),w.creative,w.health,w.inventory,w.tools);
    if w.loaded_version < 5 || w.expanded_legacy {
        println!(
            "SAVE_MIGRATION_PENDING from_version={} creative={} backup_before_first_write=true",
            w.loaded_version, w.creative
        )
    }
    if args.iter().any(|s| s == "--fixture-creature") {
        for z in 55..64 {
            for x in 45..52 {
                w.set(x, 14, z, 1);
                for y in 15..22 {
                    w.set(x, y, z, 0);
                }
            }
        }
        w.player = [48.5, 15., 62.5, 0., -0.12];
        w.game_time = 350.;
        let mut a = w.actors[0].clone();
        a.kind = 1;
        a.health = 8;
        a.pos = [48.5, 15., 59.5];
        a.vy = 0.;
        a.cooldown = 1.;
        w.actors = vec![a];
    }
    if args
        .iter()
        .any(|s| s == "--fixture-gallery" || s == "--fixture-trader")
    {
        for z in 50..69 {
            for x in 36..63 {
                w.set(x, 14, z, 1);
                for y in 15..23 {
                    w.set(x, y, z, 0);
                }
            }
        }
        let kinds = if args.iter().any(|s| s == "--fixture-trader") {
            vec![2]
        } else {
            vec![2, 3, 4, 5, 6]
        };
        let initial = actors::initial(&w);
        w.actors = kinds
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let mut a = initial.iter().find(|a| a.kind == *k).unwrap().clone();
                a.pos = [
                    if kinds.len() == 1 {
                        48.5
                    } else {
                        42.5 + i as f32 * 3.
                    },
                    15.,
                    if kinds.len() == 1 { 59.5 } else { 55.5 },
                ];
                a.yaw = 0.;
                a.walk = 0.;
                a.cooldown = 0.;
                a
            })
            .collect();
        w.player = [
            48.5,
            15.,
            if kinds.len() == 1 { 62.3 } else { 65.5 },
            0.,
            -0.08,
        ];
        w.game_time = 150.;
    }
    if let Some(kind) = value(&args, "--fixture-object") {
        w.objects.clear();
        w.actors.clear();
        for z in 48..68 {
            for x in 36..64 {
                w.set(x, 14, z, 1);
                for y in 15..24 {
                    w.set(x, y, z, 0);
                }
            }
        }
        w.inventory = [0; 64];
        w.inventory[4] = 16;
        w.inventory[12] = 3;
        w.inventory[14] = 2;
        w.player = [48.5, 15., 62.5, 0., -0.35];
        w.game_time = if kind == "bed" { 350. } else { 150. };
        let id = match kind.as_str() {
            "furnace" => 17,
            "bed" => 18,
            "door" => 19,
            _ => 16,
        };
        w.creative = true;
        w.selected = id;
        w.place([48, 15, 59])?;
        w.creative = false;
        if kind == "furnace" {
            let o = &mut w.objects[0];
            o.input = 12;
            o.input_n = 1;
            o.fuel = 1;
            o.timer = 9.95;
        }
        if kind == "gallery" {
            w.creative = true;
            for (p, id) in [
                ([43, 15, 58], 17),
                ([45, 15, 58], 18),
                ([51, 15, 58], 19),
                ([53, 15, 58], 20),
                ([55, 15, 58], 21),
                ([57, 15, 58], 22),
                ([59, 15, 58], 24),
            ] {
                w.selected = id;
                w.place(p)?;
            }
            for z in 54..58 {
                for x in 42..46 {
                    w.set(x, 14, z, 4);
                    w.set(x, 15, z, 23);
                }
            }
            w.player = [50.5, 15., 66.5, 0., -0.2];
            w.creative = false;
        }
    }
    if let Some(seconds) = value(&args, "--fixture-object-tick") {
        let n: f32 = seconds.parse()?;
        if !n.is_finite() || !(0.0..=60.0).contains(&n) {
            return Err("invalid fixturetick".into());
        }
        w.tick_objects(n);
    }
    let scenario = args.iter().any(|s| s == "--fixture-scenario");
    let frames = value(&args, "--frames")
        .map(|s| s.parse::<u64>())
        .transpose()?;
    let capture = value(&args, "--capture");
    if args.iter().any(|s| s == "--fixture-reference-gallery") {
        w.objects.clear();
        w.actors.clear();
        for z in 45..75 {
            for x in 32..68 {
                w.set(x, 14, z, 1);
                for y in 15..30 {
                    w.set(x, y, z, 0);
                }
            }
        }
        for kind in 0..7 {
            w.actors.push(actors::Actor {
                young: 0,
                rest: 0,
                kind,
                health: match kind {
                    0 | 6 => 4,
                    1 | 4 => 8,
                    5 => 10,
                    _ => 20,
                },
                pos: [38.5 + kind as f32 * 3.4, 15., 56.5],
                vy: 0.,
                phase: 0.,
                cooldown: 0.,
                respawn: 0.,
                yaw: std::f32::consts::PI,
                walk: 0.,
            });
        }
        w.player = [48.5, 15., 68.5, 0., -0.12];
        w.creative = true;
    }
    if args.iter().any(|s| s == "--fixture-water-v09") {
        w.objects.clear();
        w.actors.clear();
        for z in 44..72 {
            for x in 34..64 {
                w.set(x, 14, z, 3);
                for y in 15..29 {
                    w.set(x, y, z, 0);
                }
            }
        }
        w.fluid = water::Fluid::default();
        w.set(47, 18, 53, 3);
        w.set(47, 19, 53, 23);
        for _ in 0..60 {
            w.tick_fluids(0.25);
        }
        w.player = [49.5, 15., 64.5, 0., -0.18];
        w.creative = true;
    }
    if args.iter().any(|s| s == "--fixture-underwater-v09") {
        w.player = [49.5, 15., 64.5, 0., 0.];
        w.set(49, 15, 64, 23);
        w.set(49, 16, 64, 23);
        w.oxygen = 3.;
        w.creative = false;
    }
    if let Some(case) = value(&args, "--fixture-held-v09") {
        w.game_time = 150.;
        w.objects.clear();
        w.actors.clear();
        w.creative = true;
        w.player = [48.5, 15., 63.5, 0., -0.22];
        w.selected = if matches!(
            case.as_str(),
            "torch" | "dark" | "torchlight" | "place-torch" | "remove-torch"
        ) {
            20
        } else if matches!(case.as_str(), "lamp" | "place-lamp") {
            10
        } else {
            3
        };
        for z in 48..69 {
            for x in 38..60 {
                w.set(x, 14, z, 3);
                for y in 15..26 {
                    w.set(x, y, z, 0);
                }
            }
        }
        if matches!(case.as_str(), "place-torch" | "place-lamp") {
            w.player[4] = -0.55;
        }
        if matches!(case.as_str(), "tools" | "woodpick" | "stonepick" | "axe") {
            w.tools = [60, 140, 100];
            w.set(48, 16, 60, 3);
        }
        if case == "empty" {
            w.creative = false;
            w.inventory[w.selected as usize] = 0;
        }
        if case == "third" {
            settings.third_person = true;
            w.selected = 20;
        }
        if matches!(
            case.as_str(),
            "dark"
                | "torchlight"
                | "lamplight"
                | "furnacelight"
                | "place-torch"
                | "place-lamp"
                | "remove-torch"
        ) {
            w.game_time = 450.;
            if case != "place-lamp" {
                w.selected = 20;
            }
        }
        if case == "torchlight" || case == "remove-torch" {
            w.set(48, 15, 59, 20);
        }
        if case == "lamplight" {
            w.set(48, 15, 59, 10);
        }
        if case == "furnacelight" {
            w.place_object([48, 15, 59], 17)
                .map_err(std::io::Error::other)?;
            let o = &mut w.objects[0];
            o.input = 12;
            o.input_n = 1;
            o.fuel = 1;
        }
    }
    if let Some(name) = value(&args, "--fixture-v010-scene") {
        v010::scene(&mut w, &name);
    }
    if let Some(kind) = value(&args, "--fixture-v011-animal") {
        let kind: u8 = kind.parse()?;
        if !matches!(kind, 4 | 5) {
            return Err("invalid animal fixture".into());
        }
        w = v010::arena();
        w.creative = true;
        let mut a = actors::initial(&w)[0].clone();
        a.kind = kind;
        a.health = a.max_health();
        a.pos = [60.5, 10., 60.5];
        a.yaw = if args.iter().any(|a| a == "--fixture-v011-side") {
            std::f32::consts::FRAC_PI_2
        } else {
            std::f32::consts::PI
        };
        w.actors = vec![a];
        w.player = [60.5, 10., 64.7, 0., -0.12];
    }
    if args.iter().any(|a| a == "--fixture-v011-empty") {
        w = v010::arena();
        w.player = [60.5, 10., 65.5, 0., 0.];
    }

    if let Some(name) = value(&args, "--fixture-v012-scene") {
        lifestyle::fixture(&mut w, &mut settings, &name);
    }
    if let Some(name) = value(&args, "--fixture-v013-scene") {
        inventory_v013::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v014-scene") {
        survival::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v015-scene") {
        reported_v015::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v015-grid") {
        crafting_grid::fixture(&mut w, &name);
    }
    if !start_title && (journey || !args.iter().any(|a| a.starts_with("--fixture"))) {
        w.enable_containers()?;
        w.enable_economy();
        let refresh_spawn = w.loaded_version < 16 || !save.exists() || !w.life.enabled;
        w.enable_life();
        if refresh_spawn {
            w.prepare_hostile_spawns();
        }
    }
    if let Some(name) = value(&args, "--fixture-v016-container") {
        container_world::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v017-trade") {
        trading::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v017-visual") {
        if name.starts_with("bed") {
            lifestyle::fixture(&mut w, &mut settings, "bed0");
            w.player = if name == "bedeast" {
                [63.5, 10., 61., -std::f32::consts::FRAC_PI_2, -0.35]
            } else {
                [57.5, 10., 61., std::f32::consts::FRAC_PI_2, -0.35]
            };
        } else if name.starts_with("leaf") {
            reported_v015::fixture(&mut w, "leaves");
            if name == "leafhit" {
                w.mine([60, 11, 61])?;
                println!("V017_LEAF_BREAK_PARTICLES count={}", w.leaf_fx.len());
            }
        } else {
            lifestyle::fixture(
                &mut w,
                &mut settings,
                if name == "toolrear" { "rear" } else { "front" },
            );
            w.bag.slots[0] = bag::Stack {
                id: if name == "blockfront" { 3 } else { 242 },
                count: 1,
                wear: if name == "blockfront" { 0 } else { 100 },
            };
            w.sync_bag();
        }
    }
    if let Some(name) = value(&args, "--fixture-v018-review") {
        if name.starts_with("villager") {
            reported_v015::fixture(&mut w, "villager");
            if name == "villagerback" {
                w.player = [60.5, 10., 57.5, std::f32::consts::PI, -0.15];
            }
        } else {
            w = v010::arena();
            w.actors.clear();
            w.creative = true;
            let f = name.chars().last().unwrap().to_digit(10).unwrap() as u8;
            w.player = [50., 10., 50., f as f32 * std::f32::consts::FRAC_PI_2, 0.];
            let r = if f == 0 { [1, 0] } else { [0, 1] };
            w.place_object([60, 10, 60], 19)?;
            w.place_object([60 + r[0], 10, 60 + r[1]], 19)?;
            if name.starts_with("dooropen") {
                w.toggle_door(0)?;
                w.toggle_door(1)?;
            }
            let t = [60.5 + r[0] as f32 * 0.5, 10.9, 60.5 + r[1] as f32 * 0.5];
            w.player = [t[0] + 3., 10.5, t[2] + 4., (-3f32).atan2(4.), -0.24];
        }
    }
    if let Some(name) = value(&args, "--fixture-v018-content") {
        expansion::fixture(&mut w, &name);
    }
    if let Some(name) = value(&args, "--fixture-v019-hand") {
        hand_animation::fixture(&mut w, &mut settings, &name);
    }
    if let Some(name) = value(&args, "--fixture-v019-life") {
        if name != "reload" {
            farming::fixture(&mut w, &mut settings, &name);
        }
    }
    if let Some(name) = value(&args, "--fixture-v020-scene") {
        if name != "reload" {
            v020::fixture(&mut w, &mut settings, &name);
        }
    }
    if let Some(name) = value(&args, "--fixture-v021-render") {
        if name != "reload" {
            if name.starts_with("forest") {
                v020::fixture(&mut w, &mut settings, "travel");
            } else {
                reported_v015::fixture(&mut w, "leaves");
            }
        }
    }
    if let Some(name) = value(&args, "--fixture-v022-production") {
        if !name.ends_with("reload") {
            production::fixture(&mut w, &mut settings, &name);
        }
    }
    if let Some(name) = value(&args, "--fixture-v023-tools") {
        if name != "reload" {
            tools::fixture(&mut w, &mut settings, &name);
        }
    }
    if value(&args, "--fixture-v024-save").is_some() {
        background_save::fixture(&mut w, &mut settings);
    }
    if let Some(name) = value(&args, "--fixture-v024-env") {
        foliage::fixture(&mut w, &mut settings, &name);
        println!(
            "V024_ENV_CAMERA underwater={}",
            w.water_at({
                let p = w.camera_pose(settings.camera_mode());
                [p[0], p[1] + 1.62, p[2]]
            })
        );
    }
    if let Some(name) = value(&args, "--fixture-v025") {
        frontier::scene(&mut w, &mut settings, &name);
    }
    if let Some(scene) = value(&args, "--fixture-v026") {
        settings.weather_mode = if scene == "storm" { 2 } else { 1 };
        settings.rain = false;
        if scene == "stars" {
            w.game_time = 426.;
            w.player[4] = 0.72;
        }
        if scene == "sunrise" {
            w.game_time = 34.;
            w.player[3] = 0.55;
            w.player[4] = 0.32;
        }
        if scene == "storm" {
            w.player[4] = 0.25;
        }
        if scene == "gallery" {
            w = crate::v010::arena();
            w.actors.clear();
            w.creative = true;
            w.player = [60.5, 10., 65.5, 0., -0.1];
            for i in 0..12 {
                w.set(58 + i % 5, 10 + i / 5, 60, 67 + i as u8);
            }
            for i in 0..9 {
                w.bag.slots[i] = bag::Stack {
                    id: 132 + i as u16,
                    count: 1,
                    wear: 0,
                };
            }
            w.sync_bag();
        }
        println!(
            "EXPEDITION_SCENE {} seed={} realm={} weather={}",
            scene,
            w.seed,
            realms::realm(&w),
            realms::conditions(&w, realms::weather(&w, &settings))
        );
    }
    if let Some(scene) = value(&args, "--fixture-v027") {
        gear::scene(&mut w, &mut settings, &scene);
        println!("V027_FIELD {}", scene);
    }
    if let Some(name) = value(&args, "--fixture-v029") {
        wilds::scene(&mut w, &mut slot, &mut settings, &name);
    }
    if let Some(name) = value(&args, "--fixture-v028") {
        village::scene(&mut w, &mut slot, &mut settings, &name);
    }
    let work_demo = value(&args, "--fixture-workshop");
    if let Some(name) = work_demo.as_deref() {
        w = workshop::setup(name);
        println!("WORKSHOP_CAPTURE {}", name);
    }
    if let Some(name) = value(&args, "--fixture-meadow") {
        homestead::scene(&mut w, &mut slot, &mut settings, &name);
    }
    if let Some(n) = value(&args, "--fixture-road") {
        crossroads::scene(&mut w, &mut slot, &mut settings, &n);
    }
    if let Some(n) = value(&args, "--fixture-highlands") {
        crossroads::scene(&mut w, &mut slot, &mut settings, "map");
        w.creative = false;
        w.bag.hotbar = 0;
        w.sync_bag();
        if let Ok(i) = n.parse::<usize>() {
            highlands::ride(&mut w, i)?;
            w.player[4] = if i == 8 { 0.39 } else { 0.12 };
        }
        println!("HIGHLANDS_CAPTURE {}", n);
    }
    if let Some(n) = value(&args, "--fixture-gate") {
        if data.join("world.bin").exists() {
            return Err("gate fixture expects fresh sandbox".into());
        }
        slot = 0;
        save = storage::slot_path(&data, slot);
        w = gates::fixture(&data, &n)?;
    }
    let pet_scene = value(&args, "--fixture-pets");
    if pet_scene.is_some() {
        w = hatch::demo();
    }
    let forge_scene = value(&args, "--fixture-forge");
    if forge_scene.is_some() {
        w = forge::demo();
    }
    let enchant_scene = value(&args, "--fixture-enchant");
    if enchant_scene.is_some() {
        w = enchant::demo();
    }
    let redstone_scene = value(&args, "--fixture-redstone");
    if redstone_scene.is_some() {
        w = redstone::demo();
    }
    if args.iter().any(|s| s == "--fixture-automation") {
        w = automation::demo();
    }
    if args.iter().any(|s| s == "--fixture-transport") {
        w = transport_env::demo();
    }
    if args.iter().any(|s| s == "--fixture-nether") {
        w = nether_combat::demo();
    }
    let start_position = w.player;
    unsafe {
        if SDL_Init(0x20 | 0x200 | 0x1) != 0 {
            return Err(error().into());
        }
        SDL_GL_SetAttribute(21, 4);
        SDL_GL_SetAttribute(17, 2);
        SDL_GL_SetAttribute(18, 0);
        SDL_GL_SetAttribute(5, 1);
        SDL_GL_SetAttribute(6, 16);
        let windowed = args.iter().any(|s| s == "--windowed");
        let small = args.iter().any(|s| s == "--fixture-small");
        let (width, height) = if args.iter().any(|s| s == "--fixture-v021-tiny") {
            (96, 72)
        } else if small {
            (256, 192)
        } else if windowed {
            (512, 384)
        } else {
            (1024, 768)
        };
        let title = CString::new("BrickRust - Survival and Creative").unwrap();
        let window = SDL_CreateWindow(
            title.as_ptr(),
            0,
            0,
            width,
            height,
            2 | if windowed { 4 } else { 1 },
        );
        if window.is_null() {
            let e = error();
            SDL_Quit();
            return Err(e.into());
        }
        let context = SDL_GL_CreateContext(window);
        if context.is_null() {
            let e = error();
            SDL_DestroyWindow(window);
            SDL_Quit();
            return Err(e.into());
        }
        let mut session = Session {
            window,
            context,
            joystick: ptr::null_mut(),
        };
        let swap_rc = SDL_GL_SetSwapInterval(1);
        println!("SWAP_INTERVAL_REQUEST interval=1 result={}", swap_rc);
        SDL_SetRelativeMouseMode(1);
        #[cfg(unix)]
        {
            signal(2, stopped as *const () as usize);
            signal(15, stopped as *const () as usize);
        }
        let (mut dw, mut dh) = (0, 0);
        SDL_GL_GetDrawableSize(window, &mut dw, &mut dh);
        if dw <= 0 || dh <= 0 || dw > 4096 || dh > 4096 {
            return Err("invalid GL drawable size".into());
        }
        let mut renderer = graphics::Renderer::new(&w, dw, dh, &art.join("bedrock.brpack"))?;
        let sound = if args.iter().any(|s| s == "--mute") {
            Audio::silent()
        } else {
            Audio::open()
        };
        println!("GAME_READY drawable={}x{}", dw, dh);
        let mut simulation = frontier::Clock::default();
        let mut last = Instant::now();
        let mut frame = 0u64;
        let mut menu = if start_title {
            Menu::Title
        } else if scenario || args.iter().any(|s| s == "--no-help") {
            Menu::None
        } else {
            Menu::Help
        };
        if let Some(m) = value(&args, "--fixture-menu") {
            menu = match m.as_str() {
                "inventory" => Menu::Inventory,
                "catalog" => Menu::Catalog,
                "craft" => Menu::Craft,
                "grid" => Menu::CraftGrid,
                "pause" => Menu::Pause,
                "worlds" => Menu::Worlds,
                "settings" => Menu::Settings,
                "skins" => Menu::Skins,
                "trade" => Menu::Trade,
                "emotes" => Menu::Emotes,
                "chest" => Menu::Chest,
                "furnace" => Menu::Furnace,
                "anvil" => Menu::Anvil,
                "enchant" => Menu::Enchant,
                "brew" => Menu::Brew,
                _ => Menu::None,
            };
        }
        let mut route: Option<usize> = None;
        let mut cursor = 0usize;
        let mut browser = workshop::Browser::default();
        if pet_scene.as_deref() == Some("tag") {
            menu = Menu::Catalog;
            browser.begin_tag(0, &w.tags[0]);
        }
        if pet_scene.as_deref() == Some("eggs") {
            menu = Menu::Catalog;
            browser.update(menu, &w, &mut cursor);
            browser.group = 6;
            browser.invalidate();
        }
        if forge_scene.as_deref() == Some("anvil") {
            menu = Menu::Anvil;
            cursor = 0;
        }
        if forge_scene.as_deref() == Some("lava") {
            w.bag.hotbar = 1;
            w.sync_bag();
        }
        if enchant_scene.as_deref() == Some("menu") {
            menu = Menu::Enchant;
            cursor = 2;
        }
        if redstone_scene.as_deref() == Some("brew") {
            menu = Menu::Brew;
            cursor = 0;
        }
        if let Some(name) = value(&args, "--fixture-v017-trade") {
            cursor = match name.as_str() {
                "buy" => 1,
                "locked" | "unlocked" => 2,
                _ => 0,
            };
        }
        if work_demo.as_deref() == Some("search") {
            browser.update(menu, &w, &mut cursor);
            browser.query = "MINT".into();
            browser.invalidate();
        }
        let mut shown_skin = usize::MAX;
        let mut trader = 0usize;
        let mut active_object = 0usize;
        let mut creature_tour = 0usize;
        let mut front_axis = (0, 0);
        let mut front_last = Instant::now();
        let mut old_camera_key = false;
        let mut emote: Option<(u8, f32)> = if args.iter().any(|a| a == "--fixture-v011-sit") {
            Some((3, 2.))
        } else {
            None
        };
        if let Some(n) = value(&args, "--fixture-cursor") {
            cursor = n.parse::<usize>()?.min(255);
        }
        let mut eating = survival::Eating::default();
        let mut old_hat = 0u8;
        let mut old_emote_key = false;
        let mut old = [false; 15];
        let mut vy = 0.;
        let mut grounded = false;
        let mut gates_state = gates::Transit::default();
        let mut xbox_device = false;
        let mut classic = std::fs::read_to_string(data.join("pad-layout.txt"))
            .unwrap_or_default()
            .trim()
            == "classic";
        let mut triggers = input::Triggers::default();
        let mut flying = false;
        let mut flight_slot = slot;
        let mut jump_tap: Option<Instant> = None;
        let mut old_camera_button = false;
        let mut step_distance = 0f32;
        let mut tour = 0usize;
        let mut combo = None;
        let mut saver = background_save::Saver::default();
        let mut fixture_save_gate: Option<std::sync::mpsc::Sender<()>> = None;
        let mut last_save = Instant::now();
        let mut last_door: Option<Instant> = None;
        let mut last_input_sample = Instant::now();
        let mut fps_at = Instant::now();
        let mut fps_frames = 0;
        let mut timings = render_policy::Timings::default();
        let mut fps = 0;
        let mut edits = 0;
        let mut nav_last = Instant::now() - Duration::from_secs(1);
        let mut toast = String::new();
        let mut toast_at = Instant::now();
        let mut mine_target: Option<[i32; 3]> = None;
        let mut mine_progress = 0f32;
        let mut place_wait = 0f32;
        let mut attack_wait = 0f32;
        let mut hand_animation = hand_animation::HandAnimation::default();
        let mut held_override = match value(&args, "--fixture-held-v09").as_deref() {
            Some("woodpick") => 240,
            Some("stonepick") => 241,
            Some("axe") => 242,
            _ => 0,
        };
        let mut hit_flash: Option<(usize, f32)> = None;
        loop {
            let frame_at = Instant::now();
            saver.poll(&mut w, &save)?;
            if !w.dirty {
                last_door = None;
            }
            if STOP.load(Ordering::Relaxed) {
                break;
            }
            let mut ev = Event([0; 7]);
            let mut quit = false;
            while SDL_PollEvent(&mut ev) != 0 {
                if ev.0[0] as u32 == 0x100 {
                    quit = true
                }
            }
            if quit {
                break;
            }
            if session.joystick.is_null() {
                if SDL_NumJoysticks() > 0 {
                    session.joystick = SDL_JoystickOpen(0);
                    println!("JOYSTICK_OPEN available={}", !session.joystick.is_null());
                    if !session.joystick.is_null() {
                        let name = joystick_name(session.joystick);
                        let axes = SDL_JoystickNumAxes(session.joystick);
                        if mapping.apply_device_profile(&name, axes) {
                            println!("LEGACY_TRIMUI_LOOK_MAPPING_MIGRATED 2/3 -> 3/4; config file preserved")
                        }
                        xbox_device = input::xbox_axes(&mapping, axes);
                        println!(
                            "V034_PAD trigger_axes={} classic={} LT=2 RT=5",
                            xbox_device, classic
                        );
                        println!("JOYSTICK_PROFILE name={} axes={} buttons={} hats={} raw_axes={:?} effective_look={}/{}",name,axes,SDL_JoystickNumButtons(session.joystick),SDL_JoystickNumHats(session.joystick),raw_axes(session.joystick),mapping.look_x,mapping.look_y)
                    }
                }
            } else if SDL_JoystickGetAttached(session.joystick) == 0 {
                SDL_JoystickClose(session.joystick);
                session.joystick = ptr::null_mut()
            }
            let j = session.joystick;
            if j.is_null() {
                xbox_device = false;
            }
            let mut xbox = xbox_device && !classic;
            let mut mx = 0;
            let mut my = 0;
            let mouse = SDL_GetRelativeMouseState(&mut mx, &mut my);
            let hat = if j.is_null() {
                0
            } else {
                SDL_JoystickGetHat(j, 0)
            };
            if last_input_sample.elapsed() >= Duration::from_secs(10) {
                println!(
                    "INPUT_SAMPLE raw_axes={:?} mouse_dx={} mouse_dy={} look_axes={}/{} fps={}",
                    raw_axes(j),
                    mx,
                    my,
                    mapping.look_x,
                    mapping.look_y,
                    fps
                );
                println!(
                    "PERFORMANCE fps={} rss_kib={} hwm_kib={} available_kib={}",
                    fps,
                    memory_kib("/proc/self/status", "VmRSS:"),
                    memory_kib("/proc/self/status", "VmHWM:"),
                    memory_kib("/proc/meminfo", "MemAvailable:")
                );
                timings.report();
                println!(
                    "PERFORMANCE_CONTEXT menu={:?} save_pending={} slot={} frame={}",
                    menu,
                    saver.pending(),
                    slot,
                    frame
                );
                let metric = |p: &str| {
                    std::fs::read_to_string(p)
                        .ok()
                        .and_then(|s| s.trim().parse::<i64>().ok())
                        .unwrap_or(-1)
                };
                println!(
                    "DEVICE_METRICS cpu0_khz={} thermal0_millic={} oom_kill={}",
                    metric("/sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq"),
                    metric("/sys/class/thermal/thermal_zone0/temp"),
                    memory_kib("/proc/vmstat", "oom_kill ")
                );
                let (cache_count, cache_bytes) = renderer.cache_stats();
                println!("RENDER_PROFILE drawn_chunks={} vertices={} culled_chunks={} cached_chunks={} cache_bytes={} uploads_total={} fluid_pending={} fluid_processed={}",renderer.drawn_chunks,renderer.drawn_vertices,renderer.culled_chunks,cache_count,cache_bytes,renderer.total_uploads,w.fluid.pending(),w.fluid.processed);
                last_input_sample = Instant::now();
            }
            let hat_pressed = hat & !old_hat;
            old_hat = hat;
            let emote_key = key(23);
            let emote_pressed = emote_key && !old_emote_key;
            old_emote_key = emote_key;
            let free_play = menu == Menu::None && w.sleep.is_none();
            let mut pad_camera = false;
            if xbox && free_play {
                if hat == 4 && hat_pressed == 4 && w.bag.enabled && w.bag.cursor.count == 0 {
                    match w.drop_inventory_slot(w.bag.hotbar as usize, true) {
                        Ok(()) => {
                            sound.play(Sound::Place);
                            notify(&mut toast, &mut toast_at, "DROPPED ONE")
                        }
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                }
                pad_camera = hat == 1 && hat_pressed == 1;
            }
            if menu == Menu::None
                && ((if xbox {
                    hat == 8 && hat_pressed == 8
                } else {
                    hat_pressed != 0
                }) || emote_pressed)
            {
                menu = Menu::Emotes;
                cursor = input::emote_from_hat(hat).unwrap_or(0);
                nav_last = Instant::now();
            }
            let mut keys = [
                button(j, mapping.jump) || key(44) || key(40),
                button(j, mapping.dig) || mouse & 1 != 0 || key(27),
                button(j, mapping.place) || mouse & 4 != 0 || key(42),
                button(j, mapping.cycle) || key(8),
                button(j, mapping.help) || key(43),
                button(j, mapping.pause) || key(41),
                button(j, mapping.previous) || key(47),
                button(j, mapping.next) || key(48),
                key(63),
                key(20),
                hat & 1 != 0 || key(82),
                hat & 4 != 0 || key(81),
                hat & 8 != 0 || key(80),
                hat & 2 != 0 || key(79),
                key(6),
            ];
            let mut sneaking = false;
            let pad_play = xbox && menu == Menu::None && free_play;
            let lt_rt = triggers.read(
                pad_play,
                if pad_play {
                    [axis(j, 2), axis(j, 5)]
                } else {
                    [-1., -1.]
                },
            );
            if pad_play {
                sneaking = input::play_keys(&mut keys, lt_rt, mouse, key(27), key(42));
                if hat == 2 && hat_pressed == 2 {
                    keys[3] = true;
                }
            }
            if let Some(n) = value(&args, "--fixture-v027") {
                if n == "aim" {
                    keys[1] = true;
                }
                if n == "guard" || n == "gate" {
                    keys[2] = true;
                }
                if n == "equip" {
                    keys[3] = frame == 0;
                }
                if n == "repair" {
                    keys[7] = frame == 0;
                }
            }
            if let Some(n) = value(&args, "--fixture-v025") {
                keys[2] = frame == 0 && matches!(n.as_str(), "trail" | "peel");
                keys[1] = n.starts_with("dig");
                if n == "repairdone" {
                    cursor = 9;
                    keys[7] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v019-life") {
                if matches!(
                    name.as_str(),
                    "till" | "plantcarrot" | "plantpotato" | "fertilize"
                ) {
                    keys[2] = frame == 0;
                }
                if name == "harvest" {
                    keys[1] = frame < 14;
                }
                if name == "throw" {
                    keys[6] = frame == 0;
                    keys[1] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v020-scene") {
                if name == "switch" {
                    keys[0] = frame == 0;
                }
                if name == "chest" && frame == 1 {
                    cursor = 53;
                    keys[7] = true;
                }
                if matches!(name.as_str(), "chest" | "water" | "sleep" | "wake") {
                    keys[2] = frame == 0;
                }
                if name == "travel" && frame == 10 {
                    w.player = w.tour_position(60, 60);
                }
                if name == "travel" && frame == 20 {
                    w.player = w.tour_position(350, 350);
                }
            }
            if let Some(name) = value(&args, "--fixture-v024-save") {
                if name == "craft" {
                    cursor = 9;
                    keys[7] = frame == 3;
                }
                if frame == 4 {
                    w.set(60, 20, 60, 3);
                    w.bag.slots[0].wear = 250;
                    w.dirty = true;
                    println!("V024_MAINLOOP_EDIT_DURING_SAVE frame={}", frame);
                }
            }
            if let Some(name) = value(&args, "--fixture-v024-env") {
                if matches!(name.as_str(), "grass" | "reachnear" | "reachfar") {
                    keys[1] = frame < 12;
                }
                if name == "leafdecay" {
                    if frame == 1 {
                        for y in 10..=13 {
                            w.set(60, y, 61, 0);
                        }
                    }
                    w.game_time += 2.;
                    for c in w.tick_foliage(0.1) {
                        renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                    }
                }
            }
            if let Some(name) = value(&args, "--fixture-v023-tools") {
                if name.starts_with("craft") {
                    keys[7] = frame == 0;
                }
                if name == "catalog" {
                    keys[0] = frame == 0;
                }
                if name.starts_with("mine") || name.starts_with("attack") {
                    keys[1] = frame < 20;
                }
                if name == "till" {
                    keys[2] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v022-production") {
                if matches!(
                    name.as_str(),
                    "charcoal" | "cook" | "coalblock" | "fuelquick"
                ) {
                    keys[2] = frame == 0;
                }
                if name == "fuelquick" && frame == 1 {
                    cursor = 3;
                    keys[7] = true;
                }
                if name == "catalog" {
                    keys[0] = frame == 0;
                }
                if name.starts_with("eat") {
                    keys[2] = frame < 50;
                }
                if name == "lootsheep" || name == "lootchicken" {
                    keys[1] = frame == 0;
                }
                if name == "craftarrows" || name == "crafttorch" {
                    cursor = 9;
                    keys[7] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v019-hand") {
                if name == "use" {
                    keys[2] = matches!(frame, 0 | 12);
                } else {
                    keys[1] = frame < 21;
                }
            }
            if let Some(name) = value(&args, "--fixture-v017-trade") {
                if name != "reload" && name != "aiwall" {
                    keys[0] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v018-content") {
                if name.starts_with("smelt") && name != "smeltreload" {
                    cursor = if frame < 2 {
                        3
                    } else if frame < 24 {
                        4
                    } else {
                        2
                    };
                    keys[7] = matches!(frame, 0 | 2 | 24);
                }
                if name.starts_with("trade") || name == "craft" || name == "grid" || name == "give"
                {
                    keys[0] = frame == 0;
                }
            }
            if args.iter().any(|s| s == "--fixture-v010-ui") {
                keys[3] = matches!(frame, 0 | 6 | 9);
                keys[1] = matches!(frame, 1 | 7);
                keys[0] = frame == 3;
                keys[7] = frame == 4;
                keys[2] = matches!(frame, 5 | 8);
            }
            if args.iter().any(|a| a == "--fixture-atlas") {
                keys[2] = frame == 1;
                keys[1] = frame == 3;
                if frame == 3 {
                    cursor = 8;
                }
            }
            if args.iter().any(|a| a == "--fixture-travel") {
                keys[0] = frame == 1;
            }
            if scenario {
                keys[0] = frame == 1;
                keys[1] = (16..=44).contains(&frame);
                keys[2] = frame == 49;
            }
            if let Some(name) = value(&args, "--fixture-v012-scene") {
                if matches!(name.as_str(), "sleepcycle" | "sleepcancel" | "bedday") {
                    keys[2] = frame == 0 || name == "sleepcancel" && frame == 2;
                }
                if name == "cameracycle" {
                    keys[4] = frame <= 4;
                    keys[7] = frame == 1 || frame == 3;
                }
            }
            if let Some(name) = value(&args, "--fixture-v013-scene") {
                if name == "quickmove" {
                    keys[3] = frame == 0;
                }
                if name == "collect" {
                    keys[7] = frame == 0;
                }
                if name == "cataloggive" {
                    keys[0] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v014-scene") {
                keys[2] = match name.as_str() {
                    "eat" | "eatfull" => true,
                    "eatcancel" => frame < 16,
                    "eatbench" | "craftchain" | "craftdenied" => frame == 0,
                    _ => false,
                };
                if matches!(name.as_str(), "craftchain" | "craftdenied") {
                    keys[0] = frame == 2;
                }
            }
            if let Some(name) = value(&args, "--fixture-v015-grid") {
                if matches!(name.as_str(), "grid2" | "gridpending") {
                    if frame <= 6 {
                        cursor = [0, 0, 1, 1, 3, 3, 4][frame as usize];
                        keys[1] = frame % 2 == 0;
                    }
                    if name == "grid2" && frame >= 8 {
                        cursor = if frame < 10 { 9 } else { 10 };
                        keys[0] = frame == 8 || frame == 10;
                    }
                }
                if matches!(name.as_str(), "grid3" | "gridfull") {
                    cursor = 9;
                    keys[7] = frame == 0;
                }
                if name.starts_with("beduse") {
                    keys[2] = frame == 0;
                }
            }
            if let Some(name) = value(&args, "--fixture-v014-scene") {
                if matches!(name.as_str(), "craftchain" | "craftdenied") {
                    keys[6] = frame == 1;
                }
            }
            if let Some(name) = value(&args, "--fixture-v016-container") {
                if name == "chestquick" {
                    cursor = 27;
                    keys[7] = frame == 0;
                }
                if name == "chesttake" {
                    cursor = 0;
                    keys[7] = frame == 0;
                }
                if name == "furnace" {
                    cursor = if frame < 2 { 3 } else { 4 };
                    keys[7] = frame == 0 || frame == 2;
                }
            }
            if frame == 0 {
                if let Some(name) = work_demo.as_deref() {
                    keys[match name {
                        "keyboard" | "sort" => 3,
                        "deposit" | "ready" => 6,
                        "copy" => 4,
                        "batch" => 7,
                        _ => 0,
                    }] = true;
                }
            }
            if let Some(name) = lobby_demo.as_deref() {
                keys.fill(false);
                if let Some(&k) = lobby::events(name).get(frame as usize) {
                    if k < 15 {
                        keys[k] = true
                    }
                }
            }
            let mut edge = std::array::from_fn::<bool, 15, _>(|i| keys[i] && !old[i]);
            old = keys;
            if keys[4] && keys[5] {
                let since = combo.get_or_insert(Instant::now());
                if since.elapsed() >= Duration::from_secs(2) {
                    break;
                }
            } else {
                combo = None
            }
            if menu == Menu::Title {
                if front.page == lobby::Page::Loading {
                    match front.play(&data) {
                        Ok((target, next)) => {
                            slot = target;
                            save = storage::slot_path(&data, slot);
                            w = next;
                            gates_state = gates::Transit::default();
                            renderer.set_skin(&skins.entries[skins.selected].1);
                            shown_skin = skins.selected;
                            renderer.rebuild_scene(&w)?;
                            route = None;
                            hit_flash = None;
                            emote = None;
                            held_override = 0;
                            step_distance = 0.;
                            vy = 0.;
                            grounded = false;
                            mine_target = None;
                            mine_progress = 0.;
                            place_wait = 0.;
                            attack_wait = 0.;
                            simulation.reset();
                            last = Instant::now();
                            last_save = Instant::now();
                            menu = Menu::None;
                            cursor = 0;
                            toast.clear();
                            println!(
                                "LOBBY_PLAY slot={} creative={} seed={} skin={}",
                                slot, w.creative, w.seed, skins.selected
                            );
                        }
                        Err(e) => {
                            println!("LOBBY_OPEN_FAILED {}", e);
                            front = lobby::Lobby::new(&data, skins.selected);
                            front.error = "OPEN FAILED - CHECK LOGS";
                            sound.play(Sound::Denied)
                        }
                    }
                } else {
                    let dy = (keys[11] || axis(j, mapping.move_y) > 0.60) as i32
                        - (keys[10] || axis(j, mapping.move_y) < -0.60) as i32;
                    let dx = (keys[13] || axis(j, mapping.move_x) > 0.60) as i32
                        - (keys[12] || axis(j, mapping.move_x) < -0.60) as i32;
                    if (dy, dx) != (0, 0)
                        && ((dy, dx) != front_axis
                            || front_last.elapsed() >= Duration::from_millis(190))
                    {
                        if front.page == lobby::Page::Skins {
                            front.skin = (front.skin as i32 + dy + dx)
                                .rem_euclid(skins.entries.len() as i32)
                                as usize;
                        } else {
                            front.move_by(dy, dx);
                        }
                        sound.play(Sound::Click);
                        front_last = Instant::now();
                    }
                    front_axis = (dy, dx);
                    if front.page == lobby::Page::Setup && front.row == 3 && front.style == 0 {
                        if edge[6] {
                            front.power = (front.power + 1) % 6
                        }
                        if edge[7] {
                            front.power = (front.power + 5) % 6
                        }
                    }
                    if edge[2] {
                        front.back(skins.selected);
                        sound.play(Sound::Click)
                    }
                    if edge[0] {
                        if front.confirm(&mut skins, &data) {
                            break;
                        }
                        sound.play(Sound::Click)
                    }
                    if edge[9] {
                        break;
                    }
                }
                edge.fill(false);
                keys.fill(false);
            }
            let layout_toggle = xbox_device
                && matches!(menu, Menu::None | Menu::Help)
                && keys[4]
                && keys[6]
                && (edge[4] || edge[6]);
            if layout_toggle {
                let tmp = data.join("pad-layout.tmp");
                let layout = if classic { "xbox" } else { "classic" };
                if std::fs::write(&tmp, layout)
                    .and_then(|_| std::fs::rename(tmp, data.join("pad-layout.txt")))
                    .is_ok()
                {
                    classic = !classic;
                    xbox = !classic;
                    notify(
                        &mut toast,
                        &mut toast_at,
                        if xbox {
                            "XBOX  LT USE  RT MINE"
                        } else {
                            "CLASSIC  B USE  X MINE"
                        },
                    );
                } else {
                    notify(&mut toast, &mut toast_at, "LAYOUT NOT SAVED");
                }
                menu = Menu::None;
                edge.fill(false);
                keys.fill(false);
                sneaking = false;
                triggers = input::Triggers::default();
            }
            let camera_button = xbox && button(j, 10);
            let camera_key = key(62) || pad_camera || (camera_button && !old_camera_button);
            old_camera_button = camera_button;
            if (camera_key && !old_camera_key || edge[7] && keys[4])
                && matches!(menu, Menu::None | Menu::Help | Menu::Sleep)
            {
                settings.cycle_camera();
                settings.save(&data)?;
                if menu == Menu::Help {
                    menu = Menu::None;
                }
                notify(&mut toast, &mut toast_at, settings.camera_label());
                println!("CAMERA_MODE_CHANGED {}", settings.camera_mode());
            }
            old_camera_key = camera_key;
            if edge[4]
                && !keys[7]
                && menu == Menu::Inventory
                && w.bag.enabled
                && w.creative
                && !keys[5]
            {
                match w.duplicate_stack(cursor) {
                    Ok(()) => sound.play(Sound::Click),
                    Err(e) => notify(&mut toast, &mut toast_at, e),
                }
            } else if edge[4] && !keys[7] {
                menu = if menu == Menu::Help {
                    Menu::None
                } else {
                    Menu::Help
                };
                cursor = 0;
                sound.play(Sound::Click)
            }
            if edge[5] {
                menu = if menu == Menu::None {
                    Menu::Pause
                } else {
                    Menu::None
                };
                cursor = 0;
                sound.play(Sound::Click)
            }
            browser.update(menu, &w, &mut cursor);
            if matches!(menu, Menu::Catalog | Menu::Craft) {
                let changed = browser.input(&edge, &mut cursor);
                if let Some(i) = browser.tag.filter(|_| !browser.typing) {
                    if edge[3] {
                        let msg = hatch::name(&mut w, i, &browser.query).unwrap_or_else(|e| e);
                        notify(&mut toast, &mut toast_at, msg);
                    }
                    menu = Menu::None;
                    cursor = 0;
                    browser = Default::default();
                }
                if changed {
                    if edge[0..8].iter().any(|k| *k) {
                        sound.play(Sound::Click);
                    }
                    edge[..8].fill(false);
                    edge[14] = false;
                }
                browser.update(menu, &w, &mut cursor);
            } else if menu == Menu::Chest && w.containers.enabled && (edge[3] || edge[6]) {
                let deposit = edge[6];
                match w.chest_tidy(active_object, deposit) {
                    Ok(n) => {
                        notify(
                            &mut toast,
                            &mut toast_at,
                            &if deposit {
                                format!("STORED {} ITEMS", n)
                            } else {
                                "CHEST SORTED".into()
                            },
                        );
                        sound.play(Sound::Click);
                    }
                    Err(e) => notify(&mut toast, &mut toast_at, e),
                }
                edge[..8].fill(false);
            }
            if edge[3] && menu == Menu::CraftGrid {
                menu = Menu::Inventory;
                cursor = 0;
            } else if edge[3] {
                if menu == Menu::Inventory && w.bag.enabled {
                    let res = if cursor >= 36 || gear::slot(w.bag.slots[cursor].id).is_some() {
                        w.equip(cursor)
                    } else {
                        w.inventory_action(cursor, 5)
                    };
                    match res {
                        Ok(()) => sound.play(Sound::Click),
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else {
                    menu = if menu == Menu::Inventory {
                        Menu::None
                    } else {
                        Menu::Inventory
                    };
                    cursor = if w.bag.enabled {
                        w.bag.hotbar as usize
                    } else {
                        (w.selected - 1) as usize
                    };
                    sound.play(Sound::Click);
                }
            }
            if edge[14] {
                menu = if pad_play && w.creative {
                    Menu::Catalog
                } else {
                    Menu::Craft
                };
                cursor = 0;
                sound.play(Sound::Click)
            }
            if menu != Menu::None && edge[9] {
                break;
            }
            if w.sleep.is_some() && menu == Menu::None {
                menu = Menu::Sleep;
            }
            SDL_SetRelativeMouseMode(if menu == Menu::None { 1 } else { 0 });
            if edge[8] {
                saver.save_sync(&mut w, &save)?;
                notify(&mut toast, &mut toast_at, "SAVED");
                println!("MANUAL_SAVE_OK")
            }
            let elapsed = last.elapsed().as_secs_f32();
            let dt = if frames.is_some() {
                1. / 30.
            } else {
                elapsed.min(0.05)
            };
            last = Instant::now();
            hand_animation.tick(
                dt,
                menu == Menu::None && w.sleep.is_none(),
                held::selected(&w, keys[1]),
            );

            if menu != Menu::None {
                simulation.reset();
                w.gear.reset_action();
                eating.cancel();
                if menu == Menu::Emotes {
                    if let Some(i) = input::emote_from_hat(hat) {
                        cursor = i;
                        nav_last = Instant::now();
                    }
                }
                mine_target = None;
                mine_progress = 0.;
                place_wait = 0.;
                let nav = if keys[10] || axis(j, mapping.move_y) < -0.6 {
                    -1
                } else if keys[11] || axis(j, mapping.move_y) > 0.6 {
                    1
                } else {
                    0
                };
                let side = if keys[12] || axis(j, mapping.move_x) < -0.6 {
                    -1
                } else if keys[13] || axis(j, mapping.move_x) > 0.6 {
                    1
                } else {
                    0
                };
                if (nav != 0 || side != 0) && nav_last.elapsed() >= Duration::from_millis(170) {
                    let len = match menu {
                        Menu::Inventory => {
                            if w.bag.enabled {
                                41
                            } else {
                                24
                            }
                        }
                        Menu::Catalog => browser.rows.len().max(1),
                        Menu::Chest => {
                            if w.containers.enabled {
                                w.container_slots(active_object).map_or(27, |s| s.len()) + 36
                            } else {
                                24
                            }
                        }
                        Menu::Furnace => {
                            if w.containers.enabled {
                                39
                            } else {
                                3
                            }
                        }
                        Menu::Craft => browser.rows.len().max(1),
                        Menu::CraftGrid => 46,
                        Menu::Pause => 9,
                        Menu::Settings => 8,
                        Menu::Skins => skins.entries.len(),
                        Menu::Trade => 3,
                        Menu::Anvil => 3,
                        Menu::Enchant => 4,
                        Menu::Brew => 4,
                        Menu::Emotes => 4,
                        Menu::Worlds => 11,
                        Menu::Atlas => highlands::STOPS.len(),
                        _ => 1,
                    };
                    let stride = if w.containers.enabled && menu == Menu::Chest {
                        9
                    } else if w.containers.enabled && menu == Menu::Furnace {
                        1
                    } else if menu == Menu::CraftGrid {
                        1
                    } else if menu == Menu::Catalog {
                        9
                    } else if matches!(menu, Menu::Inventory | Menu::Chest) {
                        if menu == Menu::Inventory && w.bag.enabled {
                            9
                        } else {
                            4
                        }
                    } else {
                        1
                    };
                    cursor = if browser.typing {
                        browser.navigate(side, nav);
                        cursor
                    } else if matches!(menu, Menu::Inventory | Menu::CraftGrid) && w.bag.enabled {
                        let origin = if menu == Menu::Inventory {
                            cursor
                        } else if cursor < 10 {
                            41 + cursor
                        } else {
                            cursor - 10
                        };
                        let j = layout::nav(origin, w.grid_width(), side, nav);
                        if j >= 41 {
                            menu = Menu::CraftGrid;
                            j - 41
                        } else if j >= 36 || menu == Menu::Inventory {
                            menu = Menu::Inventory;
                            j
                        } else {
                            j + 10
                        }
                    } else if menu == Menu::Chest && w.containers.enabled {
                        layout::chest(cursor, len - 36, side, nav)
                    } else if menu == Menu::Craft {
                        (cursor as i32 + nav * 5 + side).clamp(0, len as i32 - 1) as usize
                    } else {
                        (cursor as i32 + nav * stride + side).clamp(0, len as i32 - 1) as usize
                    };
                    nav_last = Instant::now();
                    sound.play(Sound::Click)
                }
                if edge[2] {
                    if menu == Menu::Sleep {
                        w.cancel_sleep();
                        toast.clear();
                        menu = Menu::None;
                    }
                    if matches!(menu, Menu::Inventory | Menu::CraftGrid) {
                        w.close_inventory();
                    }
                    if menu == Menu::Skins {
                        menu = Menu::Settings;
                        cursor = 6;
                    } else if menu == Menu::Trade {
                        menu = Menu::None;
                    } else if menu == Menu::Settings {
                        menu = Menu::Pause;
                        cursor = 6;
                    } else if menu == Menu::Worlds {
                        menu = Menu::Pause;
                        cursor = 4
                    } else {
                        menu = Menu::None
                    }
                    sound.play(Sound::Click)
                } else if menu == Menu::Atlas && (edge[0] || edge[1]) {
                    if edge[0] {
                        route = if route == Some(cursor) {
                            None
                        } else {
                            Some(cursor)
                        };
                        notify(
                            &mut toast,
                            &mut toast_at,
                            if route.is_none() {
                                "ROUTE CLEARED"
                            } else {
                                "FOLLOW THE GOLD MARKER"
                            },
                        );
                        sound.play(Sound::Click);
                        menu = Menu::None;
                    } else {
                        match highlands::ride(&mut w, cursor) {
                            Ok(name) => {
                                vy = 0.;
                                grounded = true;
                                hit_flash = None;
                                route = None;
                                simulation.reset();
                                renderer.rebuild_scene(&w)?;
                                menu = Menu::None;
                                sound.play(Sound::Craft);
                                notify(&mut toast, &mut toast_at, name);
                            }
                            Err(err) => {
                                sound.play(Sound::Denied);
                                notify(&mut toast, &mut toast_at, err);
                            }
                        }
                    }
                } else if menu == Menu::Craft && edge[7] && w.bag.enabled {
                    if let Some(&index) = browser.rows.get(cursor) {
                        match w.craft_batch(index, 16) {
                            Ok(n) => {
                                notify(
                                    &mut toast,
                                    &mut toast_at,
                                    &format!("{} X{} BATCHES", content::RECIPES[index].name, n),
                                );
                                sound.play(Sound::Craft);
                                browser.invalidate();
                            }
                            Err(e) => notify(&mut toast, &mut toast_at, e),
                        }
                    }
                } else if menu == Menu::CraftGrid && edge[6] {
                    menu = Menu::Craft;
                    cursor = 0;
                } else if menu == Menu::CraftGrid && (edge[0] || edge[1] || edge[7]) {
                    let result = if cursor == 9 {
                        w.grid_craft(edge[7])
                    } else if cursor < 9 {
                        w.grid_click(cursor, edge[1])
                    } else {
                        w.inventory_action(cursor - 10, u8::from(edge[1]))
                    };
                    match result {
                        Ok(()) => sound.play(Sound::Click),
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else if menu == Menu::Catalog && (edge[6] || edge[7]) {
                    w.rotate_hotbar(if edge[7] { 1 } else { -1 });
                } else if menu == Menu::Inventory
                    && w.bag.enabled
                    && (edge[7]
                        && !keys[6]
                        && w.bag.cursor.count == 0
                        && (cursor >= 36 || (141..=154).contains(&w.bag.slots[cursor].id))
                        || cursor >= 36 && (edge[0] || edge[1]))
                {
                    let repair = edge[7];
                    match if repair {
                        w.mend(cursor)
                    } else {
                        w.equip(cursor)
                    } {
                        Ok(()) => {
                            sound.play(Sound::Craft);
                            notify(
                                &mut toast,
                                &mut toast_at,
                                if repair {
                                    "REPAIRED - 5 XP"
                                } else {
                                    "GEAR REMOVED"
                                },
                            );
                        }
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else if w.life.enabled && menu == Menu::Inventory && keys[6] && edge[1] {
                    match w.drop_inventory_slot(cursor, false) {
                        Ok(()) => {
                            sound.play(Sound::Place);
                            notify(&mut toast, &mut toast_at, "STACK DROPPED");
                        }
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else if w.bag.enabled
                    && menu == Menu::Inventory
                    && (edge[7] || edge[1] || edge[0])
                {
                    let action = if edge[7] {
                        if keys[6] && w.creative {
                            3
                        } else if w.bag.cursor.count > 0 {
                            6
                        } else {
                            2
                        }
                    } else if edge[1] {
                        1
                    } else {
                        0
                    };
                    println!(
                        "V010_UI_ACTION frame={} slot={} action={} cursor_before={}",
                        frame, cursor, action, w.bag.cursor.count
                    );
                    match w.inventory_action(cursor, action) {
                        Ok(()) => sound.play(Sound::Click),
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else if w.bag.enabled && menu == Menu::Inventory && edge[6] {
                    menu = if w.creative {
                        Menu::Catalog
                    } else {
                        Menu::CraftGrid
                    };
                    cursor = 0;
                } else if edge[7] && menu == Menu::Inventory {
                    let mut available = vec![0u8];
                    for i in 0..3 {
                        if w.tools[i] > 0 {
                            available.push(240 + i as u8)
                        }
                    }
                    let i = available
                        .iter()
                        .position(|n| *n == held_override)
                        .unwrap_or(0);
                    held_override = available[(i + 1) % available.len()];
                    notify(
                        &mut toast,
                        &mut toast_at,
                        match held_override {
                            240 => "HOLDING WOOD PICK",
                            241 => "HOLDING STONE PICK",
                            242 => "HOLDING AXE",
                            _ => "HOLDING SELECTED BLOCK",
                        },
                    );
                } else if edge[6] && menu == Menu::Inventory {
                    match w.craft(10) {
                        Ok(_) => {
                            notify(&mut toast, &mut toast_at, "HERBAL HEAL USED");
                            sound.play(Sound::Click);
                            println!(
                                "QUICK_HEAL_OK health={} leaves={}",
                                w.health, w.inventory[6]
                            );
                        }
                        Err(msg) => {
                            notify(&mut toast, &mut toast_at, msg);
                            sound.play(Sound::Denied);
                        }
                    }
                } else if w.containers.enabled
                    && matches!(menu, Menu::Chest | Menu::Furnace)
                    && (edge[0] || edge[1] || edge[7])
                {
                    match w.container_click(active_object, cursor, edge[1], edge[7]) {
                        Ok(()) => sound.play(Sound::Click),
                        Err(e) => notify(&mut toast, &mut toast_at, e),
                    }
                } else if edge[1] && menu == Menu::Enchant && cursor < 3 {
                    if let Some(table) = enchant::nearest_table(&w) {
                        match enchant::apply(&mut w, table, (cursor + 1) as u8, true) {
                            Ok(msg) => {
                                notify(&mut toast, &mut toast_at, msg);
                                sound.play(Sound::Craft);
                                println!("ENCHANT_UNBREAKING {}", msg);
                            }
                            Err(msg) => {
                                notify(&mut toast, &mut toast_at, msg);
                                sound.play(Sound::Denied);
                            }
                        }
                    } else {
                        notify(&mut toast, &mut toast_at, "STAND NEAR ENCHANT TABLE");
                        sound.play(Sound::Denied);
                    }
                } else if edge[1] && matches!(menu, Menu::Chest | Menu::Furnace) {
                    let before = w.clone();
                    let result = if menu == Menu::Chest {
                        w.chest_transfer(active_object, cursor + 1, false, keys[7])
                    } else {
                        w.furnace_action(active_object, cursor, true)
                    };
                    match result {
                        Ok(()) => {
                            if let Err(e) = saver.save_sync(&mut w, &save) {
                                w = before;
                                return Err(e.into());
                            }
                            notify(&mut toast, &mut toast_at, "TAKEN");
                            sound.play(Sound::Click);
                        }
                        Err(msg) => notify(&mut toast, &mut toast_at, msg),
                    }
                } else if edge[1] && (menu == Menu::Inventory || menu == Menu::Craft) {
                    menu = if menu == Menu::Inventory {
                        Menu::Craft
                    } else {
                        Menu::Inventory
                    };
                    cursor = 0;
                    sound.play(Sound::Click)
                } else if edge[0] {
                    match menu {
                        Menu::Catalog => match browser
                            .rows
                            .get(cursor)
                            .ok_or("NO MATCH")
                            .and_then(|&i| w.catalog_give(i))
                        {
                            Ok(()) => sound.play(Sound::Click),
                            Err(e) => notify(&mut toast, &mut toast_at, e),
                        },
                        Menu::Inventory => {
                            let id = (cursor + 1) as u8;
                            if content::placeable(id) {
                                w.selected = id;
                                w.dirty = true;
                                menu = Menu::None;
                                sound.play(Sound::Click)
                            } else {
                                notify(&mut toast, &mut toast_at, "MATERIAL FOR CRAFTING");
                                sound.play(Sound::Denied)
                            }
                        }
                        Menu::Craft => {
                            match browser.rows.get(cursor).ok_or("NO RECIPE").and_then(|&i| {
                                if w.bag.enabled {
                                    w.craft_batch(i, 1).map(|_| content::RECIPES[i].name)
                                } else {
                                    w.craft(i)
                                }
                            }) {
                                Ok(name) => {
                                    notify(&mut toast, &mut toast_at, &format!("CRAFTED {name}"));
                                    sound.play(Sound::Craft);
                                    println!(
                                        "CRAFT_OK recipe={} inventory={:?} tools={:?}",
                                        cursor, w.inventory, w.tools
                                    )
                                }
                                Err(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied)
                                }
                            }
                        }
                        Menu::Pause => match cursor {
                            8 => {
                                saver.save_sync(&mut w, &save)?;
                                lobby::remember(&data, slot);
                                front = lobby::Lobby::new(&data, skins.selected);
                                front_axis = (0, 0);
                                menu = Menu::Title;
                                cursor = 0;
                                toast.clear();
                                route = None;
                                w = World::blank(4040);
                                renderer.rebuild_scene(&w)?;
                                flying = false;
                                jump_tap = None;
                                println!("LOBBY_RETURN");
                            }
                            0 => menu = Menu::None,
                            1 => {
                                saver.save_sync(&mut w, &save)?;
                                notify(&mut toast, &mut toast_at, "SAVED");
                                sound.play(Sound::Craft)
                            }
                            2 => {
                                w.creative = !w.creative;
                                w.dirty = true;
                                notify(
                                    &mut toast,
                                    &mut toast_at,
                                    if w.creative {
                                        "CREATIVE MODE"
                                    } else {
                                        "SURVIVAL MODE"
                                    },
                                );
                                sound.play(Sound::Click)
                            }
                            3 => {
                                w.return_home();
                                vy = 0.;
                                notify(&mut toast, &mut toast_at, "RETURNED HOME");
                                sound.play(Sound::Craft)
                            }
                            4 if (24..27).contains(&slot) => {
                                menu = Menu::Atlas;
                                cursor = highlands::near(&w).unwrap_or(0);
                            }
                            4 if slot >= 27 => {
                                notify(&mut toast, &mut toast_at, &rift::hint(&w));
                                menu = Menu::None;
                            }
                            4 => {
                                menu = Menu::Worlds;
                                cursor = realms::cursor(slot)
                            }
                            7 => {
                                settings.cycle_camera();
                                settings.save(&data)?;
                                menu = Menu::None;
                                println!("CAMERA_THIRD_PERSON {}", settings.third_person);
                            }
                            6 => {
                                menu = Menu::Settings;
                                cursor = 0;
                            }
                            _ => break,
                        },
                        Menu::Chest | Menu::Furnace => {
                            let before = w.clone();
                            let result = if menu == Menu::Chest {
                                w.chest_transfer(active_object, cursor + 1, true, keys[6])
                            } else {
                                w.furnace_action(active_object, cursor, false)
                            };
                            match result {
                                Ok(()) => {
                                    if let Err(e) = saver.save_sync(&mut w, &save) {
                                        w = before;
                                        return Err(e.into());
                                    }
                                    notify(&mut toast, &mut toast_at, "STORED / COLLECTED");
                                    sound.play(Sound::Click);
                                }
                                Err(msg) => notify(&mut toast, &mut toast_at, msg),
                            }
                        }
                        Menu::Brew => match alchemy::brew(&mut w, cursor) {
                            Ok(msg) => {
                                notify(&mut toast, &mut toast_at, &format!("BREWED {}", msg));
                                sound.play(Sound::Craft);
                                println!("BREW_POTION {}", msg);
                            }
                            Err(msg) => {
                                notify(&mut toast, &mut toast_at, msg);
                                sound.play(Sound::Denied);
                            }
                        },
                        Menu::Enchant => {
                            let res = if cursor < 3 {
                                if let Some(table) = enchant::nearest_table(&w) {
                                    enchant::apply(&mut w, table, (cursor + 1) as u8, false)
                                } else {
                                    Err("STAND NEAR ENCHANT TABLE")
                                }
                            } else {
                                enchant::disenchant(&mut w)
                            };
                            match res {
                                Ok(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Craft);
                                    println!("ENCHANT_ACTION {}", msg);
                                }
                                Err(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied);
                                }
                            }
                        }
                        Menu::Anvil => match cursor {
                            0 => match forge::anvil_repair(&mut w) {
                                Ok(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Craft);
                                    println!("ANVIL_REPAIR {}", msg);
                                }
                                Err(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied);
                                }
                            },
                            1 => match forge::anvil_combine(&mut w) {
                                Ok(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Craft);
                                    println!("ANVIL_COMBINE {}", msg);
                                }
                                Err(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied);
                                }
                            },
                            _ => {
                                if let Some(i) = forge::nearest_nameable(&w) {
                                    browser.begin_tag(i, &w.tags[i]);
                                    menu = Menu::Catalog;
                                    cursor = 0;
                                    sound.play(Sound::Click);
                                } else {
                                    notify(&mut toast, &mut toast_at, "BRING A CREATURE NEAR ANVIL");
                                    sound.play(Sound::Denied);
                                }
                            }
                        },
                        Menu::Emotes => {
                            emote = Some((cursor as u8, 3.));
                            menu = Menu::None;
                            println!("EMOTE_STARTED {}", cursor);
                            sound.play(Sound::Click);
                        }
                        Menu::Skins => {
                            if skins.entries[cursor].0 == "No skin" {
                                notify(&mut toast, &mut toast_at, "MISSING SKIN FILES");
                            } else {
                                skins.select(cursor, &data)?;
                                notify(&mut toast, &mut toast_at, "SKIN APPLIED");
                                println!("SKIN_SELECTED {}", skins.entries[cursor].0);
                            }
                            sound.play(Sound::Click);
                        }
                        Menu::Trade => {
                            let before = w.clone();
                            match w.trade(trader, cursor) {
                                Ok(msg) => match saver.save_sync(&mut w, &save) {
                                    Ok(()) => {
                                        notify(&mut toast, &mut toast_at, msg);
                                        println!(
                                            "TRADE_SAVED row={} inventory={:?}",
                                            cursor, w.inventory
                                        );
                                        sound.play(Sound::Craft);
                                    }
                                    Err(e) => {
                                        w = before;
                                        return Err(e.into());
                                    }
                                },
                                Err(msg) => {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied);
                                }
                            }
                        }
                        Menu::Settings => {
                            if cursor == 7 {
                                match w.creature_tour(creature_tour) {
                                    Ok(()) => {
                                        creature_tour += 1;
                                        vy = 0.;
                                        menu = Menu::None;
                                        notify(
                                            &mut toast,
                                            &mut toast_at,
                                            "CREATURE TOUR - B VILLAGER TO TRADE",
                                        );
                                    }
                                    Err(msg) => notify(&mut toast, &mut toast_at, msg),
                                }
                            } else if cursor == 6 {
                                menu = Menu::Skins;
                                cursor = skins.selected;
                            } else if cursor == 5 {
                                let spots = [(48, 60), (145, 45), (145, 145)];
                                tour = (tour + 1) % 3;
                                let (x, z) = spots[tour];
                                w.player = w.tour_position(x, z);
                                w.dirty = true;
                                vy = 0.;
                                step_distance = 0.;
                                menu = Menu::None;
                                notify(
                                    &mut toast,
                                    &mut toast_at,
                                    "TOUR - START / SETTINGS TO CONTINUE",
                                );
                                println!("TOUR_POSITION {:?}", w.player);
                            } else {
                                settings.change(cursor);
                                settings.save(&data)?;
                                sound.configure(&settings);
                                println!("SETTINGS_SAVED {:?}", settings);
                            }
                            sound.play(Sound::Click);
                        }
                        Menu::Worlds => {
                            let Some(target) = realms::target(slot, cursor) else {
                                notify(&mut toast, &mut toast_at, "RETURN TO YOUR SURFACE FIRST");
                                sound.play(Sound::Denied);
                                continue;
                            };
                            if target != slot {
                                let target_path = storage::slot_path(&data, target);
                                let refresh_spawn = std::fs::File::open(&target_path)
                                    .and_then(|mut f| {
                                        let mut b = [0u8; 12];
                                        std::io::Read::read_exact(&mut f, &mut b)?;
                                        Ok(u32::from_le_bytes(b[8..12].try_into().unwrap()) < 16)
                                    })
                                    .unwrap_or(true);
                                saver.finish(&mut w, &save)?;
                                match storage::switch(&data, slot, &mut w, target) {
                                    Ok(next) => {
                                        if target % 3 != slot % 3 {
                                            addons::select(target);
                                            shown_skin = usize::MAX;
                                        }
                                        renderer.rebuild_scene(&next)?;
                                        w = next;
                                        if modern {
                                            w.enable_slots();
                                        }
                                        if journey
                                            || !args.iter().any(|a| a.starts_with("--fixture"))
                                        {
                                            w.enable_containers()?;
                                            w.enable_economy();
                                            let old_policy = !w.life.enabled;
                                            w.enable_life();
                                            if refresh_spawn || old_policy {
                                                w.prepare_hostile_spawns();
                                            }
                                        }
                                        hit_flash = None;
                                        held_override = 0;
                                        simulation.reset();
                                        slot = target;
                                        gates_state = gates::Transit::default();
                                        route = None;
                                        save = storage::slot_path(&data, slot);
                                        vy = 0.;
                                        mine_target = None;
                                        mine_progress = 0.;
                                        notify(
                                            &mut toast,
                                            &mut toast_at,
                                            &if slot < 3 {
                                                format!("WORLD {} LOADED", slot + 1)
                                            } else {
                                                format!(
                                                    "{} LOADED",
                                                    realms::NAMES[(slot / 3) as usize]
                                                )
                                            },
                                        );
                                        sound.play(Sound::Craft)
                                    }
                                    Err(e) => {
                                        println!("WORLD_SWITCH_ERROR {e}");
                                        notify(
                                            &mut toast,
                                            &mut toast_at,
                                            "WORLD SWITCH FAILED - OLD SAVE KEPT",
                                        );
                                        sound.play(Sound::Denied)
                                    }
                                }
                            }
                            menu = Menu::None;
                        }
                        Menu::Help => menu = Menu::None,
                        _ => {}
                    }
                }
            } else {
                if let Some(k) = gates_state.tick(&w, dt) {
                    saver.finish(&mut w, &save)?;
                    let crossing = rift::route(&data, slot, &w, k)
                        .and_then(|t| storage::switch(&data, slot, &mut w, t).map(|n| (t, n)));
                    match crossing {
                        Ok((t, next)) => {
                            println!(
                                "GATE_CROSS old={} target={} name={}",
                                slot,
                                t,
                                gates::name(gates::kind(next.seed))
                            );
                            w = next;
                            slot = t;
                            save = storage::slot_path(&data, t);
                            renderer.rebuild_scene(&w)?;
                            route = None;
                            hit_flash = None;
                            emote = None;
                            held_override = 0;
                            vy = 0.;
                            grounded = false;
                            step_distance = 0.;
                            flying = false;
                            jump_tap = None;
                            eating.cancel();
                            mine_target = None;
                            mine_progress = 0.;
                            place_wait = 0.;
                            simulation.reset();
                            gates_state = gates::Transit {
                                lock: true,
                                ..Default::default()
                            };
                            notify(&mut toast, &mut toast_at, gates::name(gates::kind(w.seed)));
                            sound.play(Sound::Chirp);
                            last = Instant::now();
                            old = keys;
                        }
                        Err(e) => {
                            println!("GATE_CANCELLED {}", e);
                            notify(&mut toast, &mut toast_at, "GATE BLOCKED - CHECK LOGS");
                            sound.play(Sound::Denied);
                        }
                    }
                }
                if gates_state.seconds > 0. && gates_state.seconds < 0.08 {
                    notify(&mut toast, &mut toast_at, "GATE CHARGING - STAND STILL");
                }
                {
                    let [x, y, z, _, _] = w.player;
                    if slot >= 27 && gates::kind(w.seed) == 2 && y < 2. && !w.creative {
                        w.return_home();
                        vy = 0.;
                        notify(&mut toast, &mut toast_at, "VOID RESCUE");
                    } else if w.get(x.floor() as i32, y.floor() as i32, z.floor() as i32)
                        == forge::LAVA_BLOCK
                        && !w.creative
                        && !alchemy::fire_immune(&w)
                    {
                        gates_state.heat -= dt;
                        if gates_state.heat <= 0. {
                            gates_state.heat = 0.6;
                            w.defend(4, [x, y, z]);
                            sound.play(Sound::Hurt);
                            notify(&mut toast, &mut toast_at, "LAVA BURN");
                            if w.health == 0 {
                                w.return_home();
                                vy = 0.;
                            }
                            w.dirty = true;
                        }
                    }
                }
                let can_guard = w.gear.worn[4].id == gear::SHIELD
                    && (w.bag.active().count == 0
                        || tools::active(&w).is_some_and(|t| t.kind == tools::Kind::Sword));
                w.gear.guard = can_guard && keys[2] && !keys[1] && !w.creative;
                let v_fwd = -axis(j, mapping.move_y) + if key(26) { 1. } else { 0. }
                    - if key(22) { 1. } else { 0. };
                let v_side = axis(j, mapping.move_x) + if key(7) { 1. } else { 0. }
                    - if key(4) { 1. } else { 0. };
                let mut v_jump = edge[0];
                for _ in 0..simulation.advance(if frames.is_some() { dt } else { elapsed }) {
                    let dt = 0.05;
                    if !args.iter().any(|s| s == "--fixture-v024-freeze-foliage") {
                        for chunk in w.tick_foliage(dt) {
                            renderer.edited(&w, chunk[0] * 16 + 8, chunk[1] * 16 + 8);
                        }
                    }

                    for chunk in w.tick_farming(dt) {
                        renderer.invalidate(chunk[0], chunk[1]);
                    }
                    let (picked, _) = w.tick_loose_items(dt);
                    if picked > 0 {
                        sound.play(Sound::Click);
                        notify(&mut toast, &mut toast_at, "ITEM PICKED UP");
                    }
                    for c in w.tick_fluids(dt) {
                        renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                    }
                    alchemy::tick_effects(&mut w, dt);
                    for c in automation::tick_20hz(&mut w) {
                        renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                    }
                    {
                        let (t_chunks, t_msg) =
                            transport_env::tick_20hz(&mut w, v_fwd, v_side, v_jump);
                        v_jump = false;
                        for c in t_chunks {
                            renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                        }
                        if let Some(msg) = t_msg {
                            sound.play(Sound::Chirp);
                            notify(&mut toast, &mut toast_at, msg);
                        }
                    }
                    {
                        let (n_chunks, n_msg) = nether_combat::tick_20hz(&mut w);
                        for c in n_chunks {
                            renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                        }
                        if let Some(msg) = n_msg {
                            sound.play(Sound::Hit);
                            notify(&mut toast, &mut toast_at, &msg);
                        }
                    }
                    {
                        let pc = [
                            w.player[0].floor() as i32,
                            w.player[1].floor() as i32,
                            w.player[2].floor() as i32,
                        ];
                        if w.get(pc[0], pc[1], pc[2]) == redstone::PLATE {
                            let (chunks, _) = redstone::update_near(&mut w, pc);
                            for c in chunks {
                                renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                            }
                        }
                    }
                    if w.tick_breath(dt) {
                        sound.play(Sound::Denied);
                    }
                    if w.tick_hunger(dt) {
                        sound.play(Sound::Hurt);
                    }
                    w.raining = realms::weather(&w, &settings) > 0 && realms::realm(&w) == 0;
                    w.tick(dt);
                    if let Some(msg) = wing::tick(&mut w, dt) {
                        if msg == "RESPAWN" {
                            vy = 0.;
                            flying = false;
                        }
                        sound.play(if msg.starts_with("HIT") {
                            Sound::Hurt
                        } else {
                            Sound::Low
                        });
                        notify(&mut toast, &mut toast_at, msg);
                    }
                    let before = w.wing.hp;
                    if let Some(i) = w.tick_shots(dt) {
                        hit_flash = Some((i, 0.24));
                        sound.play(Sound::Hit);
                    }
                    if before != w.wing.hp {
                        sound.play(if w.wing.hp == 0 {
                            Sound::Craft
                        } else {
                            Sound::Hit
                        });
                        notify(
                            &mut toast,
                            &mut toast_at,
                            if w.wing.hp == 0 {
                                "EMBERWING DOWN   +120 XP"
                            } else {
                                "ARROW HIT"
                            },
                        );
                    }
                    if !args.iter().any(|a| {
                        a == "--fixture-v011-animal" || a == "--fixture-v015-freeze-actors"
                    }) && w.tick_actors(dt)
                    {
                        sound.play(Sound::Hurt);
                        notify(
                            &mut toast,
                            &mut toast_at,
                            "CREATURE ATTACK - USE HERBAL HEAL",
                        )
                    };
                }
                for c in std::mem::take(&mut w.visual_edits) {
                    renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                }
                emote = emote.and_then(|(id, t)| if t > dt { Some((id, t - dt)) } else { None });
                attack_wait = (attack_wait - dt).max(0.);
                hit_flash =
                    hit_flash.and_then(|(i, t)| if t > dt { Some((i, t - dt)) } else { None });
                let invert = if mapping.invert_y { -1. } else { 1. };
                w.player[3] += axis(j, mapping.look_x) * 2.2 * dt + mx as f32 * 0.003;
                w.player[4] =
                    (w.player[4] - axis(j, mapping.look_y) * invert * 1.8 * dt - my as f32 * 0.003)
                        .clamp(-1.45, 1.45);
                let mut forward = -axis(j, mapping.move_y) + if key(26) { 1. } else { 0. }
                    - if key(22) { 1. } else { 0. };
                let mut strafe = axis(j, mapping.move_x) + if key(7) { 1. } else { 0. }
                    - if key(4) { 1. } else { 0. };
                if scenario {
                    forward = if frame < 15 { 0.7 } else { 0. };
                    strafe = 0.;
                    w.player[4] = -0.55
                }
                let norm = (forward * forward + strafe * strafe).sqrt().max(1.);
                forward /= norm;
                strafe /= norm;
                if !xbox || !w.creative || slot != flight_slot {
                    flying = false;
                    jump_tap = None;
                }
                flight_slot = slot;
                if xbox && w.creative && edge[0] {
                    if jump_tap.is_some_and(|t| t.elapsed() < Duration::from_millis(340)) {
                        flying = !flying;
                        jump_tap = None;
                        vy = 0.;
                        notify(
                            &mut toast,
                            &mut toast_at,
                            if flying { "FLIGHT ON" } else { "FLIGHT OFF" },
                        );
                    } else {
                        jump_tap = Some(Instant::now());
                    }
                }
                if !flying && grounded && edge[0] {
                    w.exhaustion(if keys[6] && keys[7] { 0.2 } else { 0.05 });
                    vy = 5.8;
                    grounded = false;
                    sound.play(Sound::Jump)
                }
                let in_water = w.water_at([w.player[0], w.player[1] + 0.6, w.player[2]])
                    || w.water_at([w.player[0], w.player[1] + 0.05, w.player[2]]);
                vy = if flying {
                    grounded = false;
                    if keys[0] && w.player[1] < world::Y as f32 + 12. {
                        5.
                    } else if sneaking {
                        -5.
                    } else {
                        0.
                    }
                } else if in_water && sneaking {
                    -3.
                } else if in_water {
                    if keys[0] {
                        2.5
                    } else {
                        (vy - 3. * dt).max(-1.5)
                    }
                } else {
                    (vy - 15. * dt).max(-20.)
                };
                let yaw = w.player[3];
                let sprinting = !sneaking
                    && ((keys[6] && keys[7]) || key(225) || (xbox && button(j, 9)))
                    && (w.creative || w.hunger.food > 6)
                    && eating.elapsed == 0.;
                let speed = if sneaking && !flying {
                    1.25
                } else if w.gear.guard || w.gear.charge > 0. {
                    1.45
                } else if sprinting {
                    6.0
                } else {
                    3.8
                };
                let speed = if in_water { speed * 0.55 } else { speed };
                let speed = speed * alchemy::speed_scale(&w);
                let speed = if eating.elapsed > 0. {
                    speed * 0.2
                } else {
                    speed
                };
                let old_xz = [w.player[0], w.player[2]];
                if transport_env::is_riding(&w) {
                    vy = 0.;
                    grounded = true;
                } else {
                    let movement = [
                        (yaw.sin() * forward + yaw.cos() * strafe) * speed * dt,
                        vy * dt,
                        (-yaw.cos() * forward + yaw.sin() * strafe) * speed * dt,
                    ];
                    for axis in [0, 2, 1] {
                        let before = w.player[axis];
                        let mut next = [w.player[0], w.player[1], w.player[2]];
                        next[axis] += movement[axis];
                        if axis != 1
                            && sneaking
                            && grounded
                            && !flying
                            && !in_water
                            && !w.blocked([next[0], next[1] - 0.55, next[2]])
                        {
                            continue;
                        }
                        let actor_blocked = axis != 1 && w.actor_blocks_player(next);
                        w.player[axis] = next[axis];
                        if actor_blocked || w.blocked(next) {
                            w.player[axis] = before;
                            if axis == 1 {
                                grounded = movement[1] <= 0.;
                                if grounded {
                                    let health = w.health;
                                    if w.fall_damage(-vy) {
                                        notify(
                                            &mut toast,
                                            &mut toast_at,
                                            if w.life.enabled {
                                                "RESPAWNED - CHECK DROPPED ITEMS"
                                            } else {
                                                "RESPAWNED - BAG KEPT"
                                            },
                                        )
                                    }
                                    if health != w.health {
                                        sound.play(Sound::Hurt)
                                    }
                                }
                                vy = 0.
                            }
                        }
                    }
                }
                if w.player[1] > world::Y as f32 + 16. {
                    return Err("player height out of bounds".into());
                }
                if grounded {
                    step_distance += ((w.player[0] - old_xz[0]).powi(2)
                        + (w.player[2] - old_xz[1]).powi(2))
                    .sqrt();
                }
                let travelled =
                    ((w.player[0] - old_xz[0]).powi(2) + (w.player[2] - old_xz[1]).powi(2)).sqrt();
                w.exhaustion(
                    travelled
                        * if in_water {
                            0.01
                        } else if sprinting {
                            0.1
                        } else {
                            0.
                        },
                );
                if step_distance >= 1.6 {
                    step_distance = 0.;
                    let floor = w.get(
                        w.player[0] as i32,
                        (w.player[1] - 0.1) as i32,
                        w.player[2] as i32,
                    );
                    sound.play(match floor {
                        5 | 8 | 9 => Sound::StepWood,
                        3 | 7 | 11 | 12 | 13 => Sound::StepStone,
                        _ => Sound::StepGrass,
                    });
                }
                if edge[7] && !keys[6] && !keys[4] {
                    held_override = 0;
                    if w.bag.enabled {
                        w.rotate_hotbar(1)
                    } else {
                        w.selected = content::cycle(w.selected, 1);
                    }
                    w.dirty = true
                }
                if edge[6] && !keys[7] {
                    held_override = 0;
                    if w.bag.enabled {
                        w.rotate_hotbar(-1)
                    } else {
                        w.selected = content::cycle(w.selected, -1);
                    }
                    w.dirty = true
                }
                let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
                let aim = world::direction(w.player[3], w.player[4]);
                let creature = w.actor_target(eye, aim, 3.2);
                if edge[2] && w.bag.enabled && alchemy::is_potion(w.bag.active().id) {
                    match alchemy::drink(&mut w) {
                        Ok(msg) => {
                            hand_animation.request(hand_animation::Action::Use);
                            sound.play(Sound::Chirp);
                            notify(&mut toast, &mut toast_at, msg);
                            println!("POTION_DRINK {}", msg);
                        }
                        Err(e) => {
                            sound.play(Sound::Denied);
                            notify(&mut toast, &mut toast_at, e);
                        }
                    }
                    old = keys;
                    continue;
                }
                if edge[2] && w.bag.enabled && matches!(w.bag.active().id, 225..=229) {
                    let id = w.bag.active().id;
                    if id == 229 {
                        if !w.creative && !forge::has_anvil(&w) {
                            notify(&mut toast, &mut toast_at, "PLACE AN ANVIL NEARBY (1 XP)");
                            sound.play(Sound::Denied);
                        } else if let Some(i) = creature {
                            browser.begin_tag(i, &w.tags[i]);
                            menu = Menu::Catalog;
                            cursor = 0;
                            sound.play(Sound::Click);
                        } else {
                            notify(&mut toast, &mut toast_at, "AIM AT A CREATURE");
                        }
                    } else if !w.creative {
                        notify(&mut toast, &mut toast_at, "CREATIVE ONLY");
                    } else {
                        let cell = w.ray(eye, aim).map(|h| h.1);
                        match hatch::spawn(&mut w, id, cell, creature) {
                            Ok(msg) => {
                                hand_animation.request(hand_animation::Action::Use);
                                sound.play(Sound::Chirp);
                                notify(&mut toast, &mut toast_at, msg);
                            }
                            Err(e) => {
                                sound.play(Sound::Denied);
                                notify(&mut toast, &mut toast_at, e);
                            }
                        }
                    }
                    old = keys;
                    continue;
                }
                let animal = creature.filter(|&i| w.herd_action(i));
                if edge[2] {
                    if let Some(i) = animal {
                        match w.tend(i) {
                            Ok(msg) => {
                                sound.play(if w.actors[i].kind == 9 {
                                    Sound::Low
                                } else {
                                    Sound::Chirp
                                });
                                hand_animation.request(hand_animation::Action::Use);
                                notify(&mut toast, &mut toast_at, msg);
                            }
                            Err(e) => notify(&mut toast, &mut toast_at, e),
                        }
                    }
                }
                if edge[2] {
                    if let Some(i) = creature {
                        if w.actors[i].kind == 2 {
                            trader = i;
                            menu = Menu::Trade;
                            cursor = 0;
                            notify(&mut toast, &mut toast_at, "VILLAGER TRADING");
                            continue;
                        }
                    }
                }
                let aiming = w.bag.enabled && w.bag.active().id == gear::BOW;
                if edge[6] || edge[7] {
                    w.gear.charge = 0.;
                }
                match w.bow(keys[1], dt) {
                    Ok(true) => {
                        sound.play(Sound::Hit);
                        hand_animation.request(hand_animation::Action::Attack);
                    }
                    Err(e) => {
                        notify(&mut toast, &mut toast_at, e);
                        sound.play(Sound::Denied);
                    }
                    _ => {}
                }
                let dragon = if !aiming && keys[1] && creature.is_none() {
                    wing::sight(&w, eye, aim)
                } else {
                    0
                };
                if dragon > 0 && attack_wait <= 0. {
                    attack_wait = 0.4;
                    hand_animation.request(hand_animation::Action::Attack);
                    let msg = wing::strike(&mut w, dragon, None);
                    notify(&mut toast, &mut toast_at, msg);
                    sound.play(if w.wing.hp == 0 {
                        Sound::Craft
                    } else {
                        Sound::Hit
                    });
                }
                if !aiming && keys[1] && creature.is_some() && attack_wait <= 0. {
                    attack_wait = 0.4;
                    hand_animation.request(hand_animation::Action::Attack);
                    let critical = !w.creative
                        && !grounded
                        && !flying
                        && vy < -0.5
                        && !w.water_at([w.player[0], w.player[1] + 0.3, w.player[2]]);
                    let mace_bonus = if !w.creative && !grounded && !flying {
                        nether_combat::mace_smash_bonus(&w, vy)
                    } else {
                        0
                    };
                    let strike_res = if mace_bonus > 0 {
                        vy = 0.;
                        w.strike_ex(creature.unwrap(), Some(7u8.saturating_add(mace_bonus)), false)
                    } else {
                        w.strike_ex(creature.unwrap(), None, critical)
                    };
                    match strike_res {
                        Ok(msg) => {
                            let display_msg = if mace_bonus > 0 { "MACE SMASH!" } else { msg };
                            notify(&mut toast, &mut toast_at, display_msg);
                            sound.play(Sound::Hit);
                            hit_flash = Some((creature.unwrap(), if critical || mace_bonus > 0 { 0.42 } else { 0.28 }));
                            println!("CREATURE_STRIKE {}", display_msg)
                        }
                        Err(msg) => {
                            notify(&mut toast, &mut toast_at, msg);
                            sound.play(Sound::Denied)
                        }
                    }
                }
                let hit = if dragon > 0 || creature.is_some() {
                    None
                } else {
                    w.ray(eye, aim)
                };
                if slot < 30 && edge[2] && w.bag.enabled {
                    if let Some(msg) =
                        gates::use_on(&mut w, hit.map(|h| h.0), &mut gates_state.note)
                    {
                        if let Some(([x, _, z], _)) = hit {
                            for i in -1..=1 {
                                for j in -1..=1 {
                                    renderer.invalidate(x / 16 + i, z / 16 + j)
                                }
                            }
                        }
                        sound.play(if msg.starts_with("1/3") {
                            Sound::Low
                        } else if msg.starts_with("2/3") {
                            Sound::Chirp
                        } else if msg.starts_with("RESET") {
                            Sound::Denied
                        } else {
                            Sound::Craft
                        });
                        println!("GATE_ACTION {}", msg);
                        notify(&mut toast, &mut toast_at, &msg);
                        place_wait = 0.4;
                        old = keys;
                        continue;
                    }
                }
                if slot < 27 && edge[2] && w.bag.active().count == 0 {
                    if let Some(row) = hit.and_then(|(p, _)| gear::waypoint(&w, p, slot)) {
                        menu = Menu::Worlds;
                        cursor = row;
                        w.gear.reset_action();
                        sound.play(Sound::Click);
                        continue;
                    }
                }
                let interactive = animal.is_some()
                    || hit.is_some_and(|(p, _)| {
                        settlers::plan(&w, p).is_some()
                            || w.farm_can_use(p)
                            || w.garden_action(p)
                            || matches!(w.get(p[0], p[1], p[2]), 9 | 47..=49 | 95..=97)
                            || w.object_at(p)
                                .is_some_and(|i| matches!(w.objects[i].kind, 16..=19))
                    });
                let food_use = keys[2]
                    && w.bag.enabled
                    && survival::food_profile(w.bag.active().id).is_some()
                    && !interactive;
                if !aiming && keys[1] && !food_use {
                    if dragon == 0 && creature.is_none() {
                        hand_animation.request(hand_animation::Action::Mine);
                    }
                }
                if edge[2] || food_use {
                    hand_animation.request(hand_animation::Action::Use);
                }
                match eating.tick(&mut w, food_use, dt) {
                    Ok(true) => {
                        sound.play(Sound::Craft);
                        notify(&mut toast, &mut toast_at, "ATE FOOD");
                    }
                    Err(e) if edge[2] => notify(&mut toast, &mut toast_at, e),
                    _ => {}
                }
                if slot >= 27 && edge[2] && w.bag.active().id == 176 {
                    notify(&mut toast, &mut toast_at, &rift::hint(&w));
                    continue;
                }
                if slot < 27 && w.bag.enabled && w.bag.active().id == 176 && !interactive && edge[2]
                {
                    menu = if slot >= 24 {
                        Menu::Atlas
                    } else {
                        Menu::Worlds
                    };
                    cursor = if slot < 24 {
                        10
                    } else {
                        route.unwrap_or_else(|| highlands::near(&w).unwrap_or(0))
                    };
                    w.gear.reset_action();
                    old = keys;
                    continue;
                }
                let scan = w.bag.enabled && w.bag.active().id == 140 && !interactive && keys[2];
                if scan && edge[2] {
                    notify(&mut toast, &mut toast_at, &realms::find(&w));
                    sound.play(Sound::Click);
                }
                let mut consumed = food_use || scan || w.gear.guard && !interactive;
                if !consumed && keys[2] && edge[2] && transport_env::is_riding(&w) {
                    if let Some((msg, chunks)) = transport_env::use_action(&mut w, hit) {
                        consumed = true;
                        for c in chunks {
                            renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                        }
                        sound.play(Sound::Click);
                        notify(&mut toast, &mut toast_at, &msg);
                    }
                }
                if let Some((p, adjacent)) = hit {
                    if !consumed && keys[2] && settlers::plan(&w, p).is_some() {
                        consumed = true;
                        if edge[2] {
                            match settlers::build(&mut w, p) {
                                Ok(msg) => {
                                    for dx in [-6, 0, 6] {
                                        for dz in [-6, 0, 6] {
                                            renderer.edited(&w, p[0] + dx, p[2] + dz)
                                        }
                                    }
                                    edits += 1;
                                    sound.play(Sound::Craft);
                                    notify(&mut toast, &mut toast_at, msg);
                                }
                                Err(msg) => {
                                    sound.play(Sound::Denied);
                                    notify(&mut toast, &mut toast_at, msg);
                                }
                            }
                        }
                    }
                    if !consumed && keys[2] && w.garden_action(p) {
                        consumed = true;
                        if edge[2] {
                            match w.garden_use(p) {
                                Ok(msg) => {
                                    renderer.edited(&w, p[0], p[2]);
                                    edits += 1;
                                    sound.play(Sound::Chirp);
                                    hand_animation.request(hand_animation::Action::Use);
                                    notify(&mut toast, &mut toast_at, msg);
                                }
                                Err(e) => notify(&mut toast, &mut toast_at, e),
                            }
                        }
                    }
                    if !consumed && keys[2] && frontier::action(&w, p).is_some() {
                        consumed = true;
                        if edge[2] {
                            match frontier::use_tool(&mut w, p) {
                                Ok(msg) => {
                                    renderer.edited(&w, p[0], p[2]);
                                    edits += 1;
                                    sound.play(Sound::Dig);
                                    notify(&mut toast, &mut toast_at, msg);
                                    println!("FIELD_ACTION {}", msg);
                                }
                                Err(e) => notify(&mut toast, &mut toast_at, e),
                            }
                        }
                    }
                    if !consumed && w.farm_can_use(p) {
                        consumed = true;
                        if keys[2] && (edge[2] || place_wait <= 0.) {
                            place_wait = 0.22;
                            match w.farm_use(p) {
                                Ok((message, pos)) => {
                                    renderer.edited(&w, pos[0], pos[2]);
                                    sound.play(Sound::Place);
                                    hand_animation.request(hand_animation::Action::Use);
                                    notify(&mut toast, &mut toast_at, message);
                                }
                                Err(e) => {
                                    if edge[2] {
                                        notify(&mut toast, &mut toast_at, e);
                                    }
                                }
                            }
                        }
                    }
                    if !consumed
                        && !interactive
                        && w.bag.enabled
                        && matches!(w.bag.active().id, 32 | 33 | forge::LAVA_BUCKET)
                    {
                        consumed = true;
                        if edge[2] {
                            match w.bucket_use(p, adjacent) {
                                Ok(q) => {
                                    renderer.edited(&w, q[0], q[2]);
                                    sound.play(Sound::Place);
                                    hand_animation.request(hand_animation::Action::Use);
                                }
                                Err(e) => notify(&mut toast, &mut toast_at, e),
                            }
                        }
                    }
                    if !consumed && keys[2] && edge[2] {
                        if let Some((msg, chunks)) = nether_combat::interact(&mut w, Some((p, adjacent))) {
                            consumed = true;
                            for c in chunks {
                                renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                            }
                            sound.play(if msg.contains("EXPLODED") {
                                Sound::Hurt
                            } else {
                                Sound::Craft
                            });
                            hand_animation.request(hand_animation::Action::Use);
                            notify(&mut toast, &mut toast_at, &msg);
                            println!("NETHER_ACTION {}", msg);
                        }
                    }
                    if !consumed && matches!(w.get(p[0], p[1], p[2]), 47..=49 | 95..=97) && keys[2]
                    {
                        consumed = true;
                        if edge[2] {
                            notify(
                                &mut toast,
                                &mut toast_at,
                                match w.get(p[0], p[1], p[2]) {
                                    47 => "TOOLSMITH JOBSITE",
                                    48 => "FLETCHER JOBSITE",
                                    95 => "BAKER JOBSITE",
                                    96 => "MASON JOBSITE",
                                    97 => "HERBALIST JOBSITE",
                                    _ => "SHEPHERD JOBSITE",
                                },
                            );
                        }
                    }
                    if !consumed && keys[2] && edge[2] {
                        if let Some((msg, chunks)) = redstone::interact(&mut w, p) {
                            consumed = true;
                            for c in chunks {
                                renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                            }
                            sound.play(if msg.contains("TNT") {
                                Sound::Hurt
                            } else {
                                Sound::Click
                            });
                            notify(&mut toast, &mut toast_at, msg);
                            println!("REDSTONE_ACTION {}", msg);
                        } else if let Some((msg, chunks)) = automation::interact(&mut w, p) {
                            consumed = true;
                            for c in chunks {
                                renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                            }
                            sound.play(if msg.contains("TNT") {
                                Sound::Hurt
                            } else {
                                Sound::Click
                            });
                            notify(&mut toast, &mut toast_at, &msg);
                            println!("AUTOMATION_ACTION {}", msg);
                        }
                    }
                    if !consumed && w.get(p[0], p[1], p[2]) == alchemy::BREW_BLOCK && keys[2] {
                        consumed = true;
                        if edge[2] {
                            menu = Menu::Brew;
                            cursor = 0;
                            sound.play(Sound::Click);
                            println!("BREW_OPENED");
                        }
                    }
                    if !consumed && w.get(p[0], p[1], p[2]) == enchant::ENCHANT_BLOCK && keys[2] {
                        consumed = true;
                        if edge[2] {
                            menu = Menu::Enchant;
                            cursor = 0;
                            sound.play(Sound::Click);
                            println!("ENCHANT_OPENED");
                        }
                    }
                    if !consumed && w.get(p[0], p[1], p[2]) == forge::ANVIL_BLOCK && keys[2] {
                        consumed = true;
                        if edge[2] {
                            menu = Menu::Anvil;
                            cursor = 0;
                            sound.play(Sound::Click);
                            println!("ANVIL_OPENED");
                        }
                    }
                    if !consumed && w.get(p[0], p[1], p[2]) == 9 && keys[2] {
                        consumed = true;
                        if edge[2] {
                            menu = Menu::CraftGrid;
                            cursor = 0;
                            println!("WORKBENCH_OPENED_GRID");
                        }
                    }
                    if let Some(i) = w.object_at(p) {
                        if !consumed && matches!(w.objects[i].kind, 16..=19) {
                            consumed = keys[2];
                            if edge[2] {
                                active_object = i;
                                cursor = 0;
                                match w.objects[i].kind {
                                    16 => {
                                        if w.containers.enabled {
                                            w.enable_containers()?;
                                            w.enable_economy();
                                        }
                                        menu = Menu::Chest;
                                    }
                                    17 => {
                                        if w.containers.enabled {
                                            w.enable_containers()?;
                                            w.enable_economy();
                                        }
                                        menu = Menu::Furnace;
                                    }
                                    18 => match w.begin_sleep(i) {
                                        Ok(message) => {
                                            vy = 0.;
                                            if w.sleep.is_some() {
                                                menu = Menu::Sleep;
                                            }
                                            saver.save_sync(&mut w, &save)?;
                                            notify(&mut toast, &mut toast_at, message);
                                        }

                                        Err(msg) => notify(&mut toast, &mut toast_at, msg),
                                    },
                                    19 => {
                                        match w.toggle_door(i) {
                                            Ok(()) => {
                                                // Only the hinge moved. The door mesh is drawn in the dynamic batch.
                                                last_door = Some(Instant::now());
                                                sound.play(Sound::Click);
                                                println!("DOOR_TOGGLE frame={} open={} autosave=deferred",frame,w.objects[i].flags&1);
                                            }
                                            Err(msg) => notify(&mut toast, &mut toast_at, msg),
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                if !consumed && keys[2] && edge[2] {
                    if let Some((msg, chunks)) = nether_combat::interact(&mut w, hit) {
                        consumed = true;
                        for c in chunks {
                            renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                        }
                        sound.play(Sound::Hit);
                        hand_animation.request(hand_animation::Action::Use);
                        notify(&mut toast, &mut toast_at, &msg);
                        println!("NETHER_ACTION {}", msg);
                    } else if let Some((msg, chunks)) = transport_env::use_action(&mut w, hit) {
                        consumed = true;
                        for c in chunks {
                            renderer.edited(&w, c[0] * 16 + 8, c[1] * 16 + 8);
                        }
                        sound.play(Sound::Click);
                        hand_animation.request(hand_animation::Action::Use);
                        notify(&mut toast, &mut toast_at, &msg);
                        println!("TRANSPORT_ACTION {}", msg);
                    }
                }
                let mut progress_for_ui = 0.;
                if let Some((target, adjacent)) = hit {
                    if !aiming && keys[1] && !food_use {
                        if mine_target != Some(target) {
                            mine_target = Some(target);
                            mine_progress = 0.
                        }
                        match w.mining_seconds(w.get(target[0], target[1], target[2])) {
                            Ok(seconds) => {
                                mine_progress += dt;
                                progress_for_ui = mine_progress / seconds;
                                if mine_progress >= seconds {
                                    match w.mine(target) {
                                        Ok(drop) => {
                                            w.exhaustion(0.005);
                                            renderer.edited(&w, target[0], target[2]);
                                            if matches!(drop, 56 | 136 | 224 | 0) {
                                                for i in -1..=1 {
                                                    for j in -1..=1 {
                                                        renderer.invalidate(
                                                            target[0] / 16 + i,
                                                            target[2] / 16 + j,
                                                        )
                                                    }
                                                }
                                            }
                                            edits += 1;
                                            sound.play(Sound::Dig);
                                            let message = if drop == 0 {
                                                "BLOCK CLEARED - NO ITEM DROP".to_owned()
                                            } else {
                                                format!(
                                                    "{} {}",
                                                    if w.life.enabled && !w.creative {
                                                        "DROPPED"
                                                    } else {
                                                        "COLLECTED"
                                                    },
                                                    bag::name(drop as u16)
                                                )
                                            };
                                            println!(
                                                "MINING_RESULT drop_id={} text={}",
                                                drop, message
                                            );
                                            notify(&mut toast, &mut toast_at, &message);
                                            println!(
                                                "BLOCK_EDIT {} {} {} id=0 collected={} count={}",
                                                target[0],
                                                target[1],
                                                target[2],
                                                drop,
                                                if w.bag.enabled {
                                                    w.bag.total(drop as u16)
                                                } else {
                                                    w.inventory
                                                        .get(drop as usize)
                                                        .copied()
                                                        .unwrap_or(0)
                                                }
                                            );
                                        }
                                        Err(msg) => {
                                            notify(&mut toast, &mut toast_at, msg);
                                            sound.play(Sound::Denied)
                                        }
                                    }
                                    mine_progress = 0.;
                                    mine_target = None;
                                }
                            }
                            Err(msg) => {
                                mine_progress = 0.;
                                if edge[1] {
                                    notify(&mut toast, &mut toast_at, msg);
                                    sound.play(Sound::Denied)
                                }
                            }
                        }
                    } else {
                        mine_target = None;
                        mine_progress = 0.;
                    }
                    place_wait -= dt;
                    if keys[2] && held_override == 0 && !consumed && (edge[2] || place_wait <= 0.) {
                        place_wait = 0.22;
                        let placement = if water::is(w.get(target[0], target[1], target[2]))
                            && w.selected != 23
                        {
                            target
                        } else {
                            adjacent
                        };
                        match w.place(placement) {
                            Ok(()) => {
                                renderer.edited(&w, placement[0], placement[2]);
                                edits += 1;
                                sound.play(Sound::Place);
                                hand_animation.request(hand_animation::Action::Use);
                                println!(
                                    "BLOCK_EDIT {} {} {} id={} remaining={}",
                                    placement[0],
                                    placement[1],
                                    placement[2],
                                    w.selected,
                                    w.inventory[w.selected as usize]
                                );
                            }
                            Err(msg) => {
                                notify(&mut toast, &mut toast_at, msg);
                                if edge[2] {
                                    sound.play(Sound::Denied)
                                }
                            }
                        }
                    }
                    if !keys[2] {
                        place_wait = 0.;
                    }
                } else {
                    mine_target = None;
                    mine_progress = 0.;
                    place_wait = 0.;
                }
                // Store normalized progress separately from accumulated mining seconds.
                if progress_for_ui > 1. {
                    progress_for_ui = 0.
                }
                let _ = progress_for_ui;
            }
            if menu == Menu::Sleep
                && w.tick_sleep(if args.iter().any(|a| a == "--fixture-v012-sleep-cycle") {
                    0.5
                } else {
                    dt
                })
            {
                settings.rain = false;
                if settings.weather_mode == 2 {
                    settings.weather_mode = 0;
                }
                settings.save(&data)?;
                menu = Menu::None;
                saver.save_sync(&mut w, &save)?;
                notify(&mut toast, &mut toast_at, "GOOD MORNING - SPAWN SET");
            }
            let progress = mine_target
                .and_then(|p| w.mining_seconds(w.get(p[0], p[1], p[2])).ok())
                .map(|n| mine_progress / n)
                .unwrap_or(0.);
            if matches!(menu, Menu::None | Menu::Furnace) {
                for c in
                    w.tick_objects(if args.iter().any(|a| a == "--fixture-v016-fast-furnace") {
                        0.5
                    } else {
                        dt
                    })
                {
                    renderer.invalidate(c[0], c[1]);
                }
            }
            let preview = if menu == Menu::Title {
                front.skin
            } else if menu == Menu::Skins {
                cursor.min(skins.entries.len() - 1)
            } else {
                skins.selected
            };
            if shown_skin != preview {
                renderer.set_skin(&skins.entries[preview].1);
                shown_skin = preview;
            }
            if edge[0] && matches!(menu, Menu::Catalog | Menu::Craft) {
                browser.invalidate();
            }
            browser.update(menu, &w, &mut cursor);
            let ui = UiState {
                xbox,
                sneaking,
                flying,
                front: &front,
                route,
                browser: &browser,
                menu,
                cursor,
                object: active_object,
                trader,
                toast: if toast_at.elapsed() < Duration::from_secs(3) {
                    &toast
                } else {
                    ""
                },
                progress: if eating.elapsed > 0. {
                    eating.progress()
                } else {
                    progress
                },
                oxygen: w.oxygen,
                player_walk: step_distance * 5.,
                held: if !keys[1]
                    && (240..=242).contains(&held_override)
                    && w.tools[(held_override - 240) as usize] > 0
                {
                    held_override as u16
                } else {
                    held::selected(&w, keys[1])
                },
                fps,
                slot,
                swing: hand_animation.remaining,
                hit: hit_flash,
                emote,
                skins: &skins.entries,
                settings: &settings,
            };
            let mut climate = settings.clone();
            climate.rain = realms::weather(&w, &settings) > 0;
            sound.configure_environment(
                &climate,
                w.sheltered([w.player[0], w.player[1] + 1.62, w.player[2]]),
            );
            if let Some(name) = value(&args, "--fixture-v021-render") {
                if name == "forestturn" && frame == 40 {
                    w.player[3] += std::f32::consts::PI;
                }
                if name == "dirty" {
                    for _ in 0..40 {
                        renderer.edited(&w, 60, 61);
                    }
                }
            }
            let simulation_us = frame_at.elapsed().as_micros() as u64;
            let draw_at = Instant::now();
            // Synthetic menu key sequences need only their final observation. Device rendering is unchanged.
            if lobby_demo.is_none() || frames.is_none() || frames == Some(frame + 1) {
                renderer.draw(&w, &ui);
            }
            let render_us = draw_at.elapsed().as_micros() as u64;
            if args.iter().any(|s| s == "--fixture-v021-render")
                && (frame % 10 == 0 || frames == Some(frame + 1))
            {
                let (cached, bytes) = renderer.cache_stats();
                println!("V021_RENDER_CHECK frame={} drawn={} vertices={} culled={} uploads={} total_uploads={} cached={} bytes={} dirty={}",frame,renderer.drawn_chunks,renderer.drawn_vertices,renderer.culled_chunks,renderer.frame_uploads,renderer.total_uploads,cached,bytes,renderer.pending_meshes());
                assert!(renderer.frame_uploads <= 2 && cached <= 121 && bytes <= 64 * 1024 * 1024);
            }
            if args.iter().any(|a| a == "--fixture-v020-scene") && frame % 10 == 0 {
                let (count, bytes) = renderer.cache_stats();
                println!(
                    "V020_MESH_CACHE frame={} count={} bytes={}",
                    frame, count, bytes
                );
                assert!(count <= 121 && bytes <= 64 * 1024 * 1024);
            }
            if frame % 300 == 0 {
                println!(
                    "RENDER_STATS world=512x48x512 view={} chunks={} vertices={}",
                    settings.view * 16,
                    renderer.drawn_chunks,
                    renderer.drawn_vertices
                );
            }
            if args.iter().any(|a| a == "--fixture-v019-hand")
                && hand_animation::CAPTURE_FRAMES.contains(&frame)
            {
                if let Some(dir) = value(&args, "--fixture-v019-sequence") {
                    std::fs::create_dir_all(&dir)?;
                    renderer.capture(&Path::new(&dir).join(format!("f{frame}.ppm")))?;
                    println!(
                        "V019_HAND_FRAME frame={} remaining={} starts={}",
                        frame, hand_animation.remaining, hand_animation.starts
                    );
                }
            }
            let end = frames.map(|n| frame + 1 >= n).unwrap_or(false);
            if end {
                if let Some(ref file) = capture {
                    renderer.capture(Path::new(file))?;
                    println!("ACTUAL_GL_FRAME_CAPTURED {}", file)
                }
            }
            let swap_at = Instant::now();
            SDL_GL_SwapWindow(window);
            timings.add(
                simulation_us,
                render_us,
                swap_at.elapsed().as_micros() as u64,
                renderer.frame_uploads,
            );
            frame += 1;
            fps_frames += 1;
            if fps_at.elapsed() >= Duration::from_secs(1) {
                fps = (fps_frames as f32 / fps_at.elapsed().as_secs_f32()).round() as u32;
                fps_frames = 0;
                fps_at = Instant::now()
            }
            if value(&args, "--fixture-v024-save").is_some() {
                if frame == 2 {
                    fixture_save_gate = Some(saver.start_gated_fixture(&mut w, &save)?);
                }
                if frame == 5 {
                    assert!(saver.pending());
                    println!("V024_MAINLOOP_ALIVE_WITH_WRITER_PENDING frame={}", frame);
                }
                if frame == 6 {
                    fixture_save_gate
                        .take()
                        .unwrap()
                        .send(())
                        .map_err(|_| "save fixture worker exited early")?;
                }
            }
            if menu != Menu::Title
                && (last_save.elapsed() >= Duration::from_secs(45)
                    || last_door.is_some_and(|v| v.elapsed() >= Duration::from_secs(4)))
                && w.dirty
                && !saver.pending()
            {
                if saver.start(&mut w, &save)? {
                    last_door = None;
                    last_save = Instant::now();
                }
            }
            if end {
                break;
            }
            let before_sleep = frame_at.elapsed();
            let sleep_at = Instant::now();
            if frames.is_none() {
                let target = Duration::from_micros(33333);
                if before_sleep < target {
                    std::thread::sleep(target - before_sleep);
                }
            }
            let wall_us = frame_at.elapsed().as_micros();
            if wall_us >= 50000 {
                println!("FRAME_STALL frame={} menu={:?} wall_us={} work_us={} sleep_us={} save_pending={}",frame,menu,wall_us,before_sleep.as_micros(),sleep_at.elapsed().as_micros(),saver.pending());
            }
        }
        if menu != Menu::Title {
            saver.save_sync(&mut w, &save)?;
            println!("WORLD_SAVED seed={} pos={:?} blocks_checksum={:016x} frames={} edits={} movement={:.4} inventory={:?} tools={:?} creative={} health={}",w.seed,w.player,world::checksum(&w.blocks),frame,edits,((w.player[0]-start_position[0]).powi(2)+(w.player[2]-start_position[2]).powi(2)).sqrt(),w.inventory,w.tools,w.creative,w.health);
        } else {
            println!("LOBBY_EXIT_NO_WORLD_WRITE")
        }
        drop(sound);
        drop(renderer);
        drop(session);
    }
    println!("BRICKRUST_CLEAN_EXIT");
    Ok(())
}
