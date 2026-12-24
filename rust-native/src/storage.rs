use crate::world::World;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub fn slot_path(data: &Path, slot: u8) -> PathBuf {
    if slot >= 27 {
        return data.join(format!(
            "world-{}-{}.bin",
            slot % 3 + 1,
            match slot / 3 {
                9 => "nether",
                10 => "end",
                11 => "sift",
                _ => "invalid",
            }
        ));
    }
    if slot >= 24 {
        return data.join(format!("world-{}-crossroads.bin", slot % 3 + 1));
    }
    if slot >= 9 {
        return data.join(format!(
            "world-{}-district-{}.bin",
            slot % 3 + 1,
            slot / 3 - 2
        ));
    }
    if slot >= 3 {
        return data.join(format!(
            "world-{}-{}.bin",
            slot % 3 + 1,
            if slot < 6 { "ember" } else { "frost" }
        ));
    }
    if slot == 0 {
        data.join("world.bin")
    } else {
        data.join(format!("world-{}.bin", slot + 1))
    }
}
pub fn active(data: &Path) -> io::Result<u8> {
    let p = data.join("active-world.txt");
    if !p.exists() {
        return Ok(0);
    }
    let s = fs::read_to_string(p)?;
    let n = s
        .trim()
        .parse::<u8>()
        .map_err(|_| io::Error::other("invalid active world setting; saves preserved"))?;
    if n > 35 || n >= 3 && !slot_path(data, n).is_file() {
        return Err(io::Error::other(
            "invalid active world setting; saves preserved",
        ));
    }
    Ok(n)
}
pub fn switch(data: &Path, current: u8, w: &mut World, target: u8) -> io::Result<World> {
    if target > 35
        || current > 35
        || (current >= 27 && target >= 27)
        || ((target >= 3 || current >= 3) && target % 3 != current % 3)
    {
        return Err(io::Error::other("invalid world slot"));
    }
    w.save(&slot_path(data, current))?;
    let path = slot_path(data, target);
    if current >= 27 && !path.is_file() {
        return Err(io::Error::other("missing region"));
    }
    if !path.try_exists()?
        && (path.with_extension("pages").try_exists()?
            || path.with_extension("tmp").try_exists()?)
    {
        return Err(io::Error::other("orphaned dimension save"));
    }
    let mut next = if path.exists() {
        World::load(&path)?
    } else {
        crate::realms::generate(target)
    };
    if target >= 3 && next.seed != crate::realms::seed(target) {
        return Err(io::Error::other("realm seed mismatch"));
    }
    if target >= 3 || current >= 3 {
        if target < 3 && !path.exists() {
            return Err(io::Error::other("surface missing"));
        }
        crate::realms::carry(w, &mut next);
    }
    if current >= 27 || target >= 27 {
        crate::lobby::ready(&mut next, false)?;
        crate::rift::arrive(&mut next, w, current, target)?;
    }
    next.save(&path)?;
    let temp = data.join("active-world.tmp");
    let mut f = fs::File::create(&temp)?;
    write!(f, "{}\n", target)?;
    f.sync_all()?;
    drop(f);
    fs::rename(temp, data.join("active-world.txt"))?;
    #[cfg(unix)]
    fs::File::open(data)?.sync_all()?;
    crate::lobby::remember(data, target);
    Ok(next)
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    let data = dir.join("slots");
    fs::create_dir_all(&data)?;
    let mut first = World::generate(4040);
    first.inventory[5] = 12;
    first.player = [48.5, 30., 60.5, 0.1, 0.2];
    first.save(&slot_path(&data, 0))?;
    let terrain = first.blocks.clone();
    let second = switch(&data, 0, &mut first, 1)?;
    assert_eq!(active(&data)?, 1);
    assert_ne!(second.seed, first.seed);
    let mut second = second;
    second.inventory[8] = 15;
    let restored = switch(&data, 1, &mut second, 0)?;
    assert_eq!(restored.blocks, terrain);
    assert_eq!(restored.inventory[5], 12);
    assert_eq!(restored.player, first.player);
    assert_eq!(World::load(&slot_path(&data, 1))?.inventory[8], 15);
    fs::write(data.join("active-world.txt"), "99")?;
    assert!(active(&data).is_err());
    assert_eq!(World::load(&slot_path(&data, 0))?.inventory[5], 12);
    println!("BRICKRUST_WORLD_SLOTS_SAVE_SWITCH_RESTORE_INVALID_POINTER_PASS");
    Ok(())
}
