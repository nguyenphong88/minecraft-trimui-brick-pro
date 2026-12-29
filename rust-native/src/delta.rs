//! One replaceable journal relative to the most recent complete v27, v28 or v29 save.
//! The background writer never mutates a base file while writing a delta.
use crate::world::{checksum, SAVE_VERSION};
use std::{
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
const PAGE: usize = 1024;
const LIMIT: usize = 1024 * 1024;
const MAGIC: &[u8; 8] = b"BRKPAGE1";
static BASE: Mutex<Option<(PathBuf, Vec<u8>)>> = Mutex::new(None);
fn bad() -> io::Error {
    io::Error::other("invalid autosave journal - files preserved")
}
fn tail(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[b.len() - 8..].try_into().unwrap())
}
fn valid(b: &[u8]) -> bool {
    b.len() > 60
        && &b[..8] == b"BRKRST01"
        && (b[8..12] == SAVE_VERSION.to_le_bytes()
            || b[8..12] == 37u32.to_le_bytes()
            || b[8..12] == 36u32.to_le_bytes()
            || b[8..12] == 35u32.to_le_bytes()
            || b[8..12] == 34u32.to_le_bytes()
            || b[8..12] == 33u32.to_le_bytes()
            || b[8..12] == 32u32.to_le_bytes()
            || b[8..12] == 31u32.to_le_bytes()
            || b[8..12] == 30u32.to_le_bytes()
            || b[8..12] == 29u32.to_le_bytes()
            || b[8..12] == 28u32.to_le_bytes()
            || b[8..12] == 27u32.to_le_bytes())
        && checksum(&b[..b.len() - 8]) == tail(b)
}
pub fn write(path: &Path, data: &[u8]) -> io::Result<bool> {
    if !path.is_file() {
        return Ok(false);
    }
    let mut f = fs::File::open(path)?;
    let n = f.metadata()?.len() as usize;
    if n < 61 || n > 16 * 1024 * 1024 || data.len() > 16 * 1024 * 1024 {
        return Ok(false);
    }
    let mut last = [0; 8];
    f.seek(SeekFrom::End(-8))?;
    f.read_exact(&mut last)?;
    let mut cache = BASE.lock().unwrap();
    if !cache
        .as_ref()
        .is_some_and(|(p, b)| p == path && b.len() == n && b.ends_with(&last))
    {
        *cache = None;
        let b = fs::read(path)?;
        if !valid(&b) || b[12..32] != data[12..32] {
            return Err(bad());
        }
        *cache = Some((path.to_owned(), b));
    }
    let base = &cache.as_ref().unwrap().1;
    if base[12..32] != data[12..32] {
        return Err(bad());
    }
    let mut buf = MAGIC.to_vec();
    buf.extend(last);
    buf.extend((data.len() as u32).to_le_bytes());
    for (i, part) in data.chunks(PAGE).enumerate() {
        let offset = i * PAGE;
        if base.get(offset..offset + part.len()) == Some(part) {
            continue;
        }
        buf.extend((i as u32).to_le_bytes());
        buf.extend(part);
        if buf.len() + 8 > LIMIT {
            return Ok(false);
        }
    }
    buf.extend(checksum(&buf).to_le_bytes());
    let tmp = path.with_extension("pages.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&buf)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path.with_extension("pages"))?;
    #[cfg(unix)]
    if let Some(p) = path.parent() {
        fs::File::open(p)?.sync_all()?
    }
    println!(
        "PAGE_COMMIT bytes={} full={} seed={}",
        buf.len(),
        data.len(),
        u64::from_le_bytes(data[12..20].try_into().unwrap())
    );
    Ok(true)
}
pub fn restore(path: &Path, mut base: Vec<u8>) -> io::Result<Vec<u8>> {
    let p = path.with_extension("pages");
    if !p.try_exists()? {
        return Ok(base);
    }
    let mut buf = vec![];
    fs::File::open(p)?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut buf)?;
    if !(28..=LIMIT).contains(&buf.len())
        || &buf[..8] != MAGIC
        || checksum(&buf[..buf.len() - 8]) != tail(&buf)
    {
        return Err(bad());
    }
    if base.len() < 61 {
        return Err(bad());
    }
    if tail(&base) != tail(&buf[0..16]) {
        println!("PAGE_STALE newer base or other save");
        return Ok(base);
    }
    if !valid(&base) {
        return Err(bad());
    }
    let size = u32::from_le_bytes(buf[16..20].try_into().unwrap()) as usize;
    if !(61..=16 * 1024 * 1024).contains(&size) {
        return Err(bad());
    }
    let mut pos = 20;
    let end = buf.len() - 8;
    let mut next = 0;
    base.resize(size, 0);
    while pos < end {
        if pos + 4 > end {
            return Err(bad());
        }
        let i = u32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if i < next || i >= size.div_ceil(PAGE) {
            return Err(bad());
        }
        next = i + 1;
        let off = i * PAGE;
        let len = PAGE.min(size - off);
        if pos + len > end {
            return Err(bad());
        }
        base[off..off + len].copy_from_slice(&buf[pos..pos + len]);
        pos += len;
    }
    if !valid(&base) {
        return Err(bad());
    }
    println!("PAGE_REPLAY pages_bytes={}", buf.len());
    Ok(base)
}
pub fn retire(path: &Path) -> io::Result<()> {
    let p = path.with_extension("pages");
    if p.try_exists()? {
        fs::remove_file(p)?
    }
    *BASE.lock().unwrap() = None;
    Ok(())
}
