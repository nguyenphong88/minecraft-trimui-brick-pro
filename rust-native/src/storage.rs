use crate::world::World;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub fn slot_path(data: &Path, slot: u8) -> PathBuf {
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
    if n > 2 {
        return Err(io::Error::other(
            "invalid active world setting; saves preserved",
        ));
    }
    Ok(n)
}
pub fn switch(data: &Path, current: u8, w: &mut World, target: u8) -> io::Result<World> {
    if target > 2 {
        return Err(io::Error::other("invalid world slot"));
    }
    w.save(&slot_path(data, current))?;
    let path = slot_path(data, target);
    let mut next = if path.exists() {
        World::load(&path)?
    } else {
        World::generate(4040 + target as u64 * 7919)
    };
    next.save(&path)?;
    let temp = data.join("active-world.tmp");
    let mut f = fs::File::create(&temp)?;
    write!(f, "{}\n", target)?;
    f.sync_all()?;
    drop(f);
    fs::rename(temp, data.join("active-world.txt"))?;
    #[cfg(unix)]
    fs::File::open(data)?.sync_all()?;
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
