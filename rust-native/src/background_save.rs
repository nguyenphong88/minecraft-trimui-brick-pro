//! One bounded snapshot, one writer. Explicit save/switch/exit joins before any next disk write.
use crate::world::{World, SAVE_VERSION};
use std::{
    io,
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::Instant,
};
struct Done {
    path: PathBuf,
    seed: u64,
    old_version: u32,
}
#[derive(Default)]
pub struct Saver {
    job: Option<JoinHandle<io::Result<Done>>>,
}
impl Saver {
    pub fn start_gated_fixture(
        &mut self,
        w: &mut World,
        path: &Path,
    ) -> io::Result<std::sync::mpsc::Sender<()>> {
        let (tx, rx) = std::sync::mpsc::channel();
        if !self.start_inner(w, path, Some(rx))? {
            return Err(io::Error::other("fixture writer already pending"));
        }
        Ok(tx)
    }
    pub fn pending(&self) -> bool {
        self.job.is_some()
    }
    pub fn start(&mut self, w: &mut World, path: &Path) -> io::Result<bool> {
        self.start_inner(w, path, None)
    }
    fn start_inner(
        &mut self,
        w: &mut World,
        path: &Path,
        gate: Option<std::sync::mpsc::Receiver<()>>,
    ) -> io::Result<bool> {
        if self.pending() {
            return Ok(false);
        }
        let at = Instant::now();
        let mut snapshot = w.clone();
        let snapshot_us = at.elapsed().as_micros();
        let path = path.to_path_buf();
        let seed = w.seed;
        let old_version = w.loaded_version;
        let job = thread::Builder::new()
            .name("brickrust-save".into())
            .stack_size(256 * 1024)
            .spawn(move || {
                if let Some(gate) = gate {
                    gate.recv_timeout(std::time::Duration::from_secs(30))
                        .map_err(|_| io::Error::other("save fixture gate timeout"))?;
                }
                let at = Instant::now();
                snapshot.save(&path)?;
                println!(
                    "AUTOSAVE_COMPLETE seed={} total_us={}",
                    seed,
                    at.elapsed().as_micros()
                );
                Ok(Done {
                    path,
                    seed,
                    old_version,
                })
            })?;
        self.job = Some(job);
        w.dirty = false;
        println!(
            "AUTOSAVE_QUEUED seed={} snapshot_us={} pending_limit=1",
            seed, snapshot_us
        );
        Ok(true)
    }
    pub fn poll(&mut self, w: &mut World, path: &Path) -> io::Result<bool> {
        if self.job.as_ref().is_some_and(|h| h.is_finished()) {
            self.finish(w, path)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn finish(&mut self, w: &mut World, path: &Path) -> io::Result<()> {
        let Some(job) = self.job.take() else {
            return Ok(());
        };
        let result = job
            .join()
            .map_err(|_| io::Error::other("background save panicked"))
            .and_then(|r| r);
        match result {
            Ok(done) => {
                if done.path == path && done.seed == w.seed && w.loaded_version == done.old_version
                {
                    w.loaded_version = SAVE_VERSION;
                    w.migrated_v1 = false;
                    w.expanded_legacy = false;
                }
                Ok(())
            }
            Err(e) => {
                w.dirty = true;
                Err(e)
            }
        }
    }
    pub fn save_sync(&mut self, w: &mut World, path: &Path) -> io::Result<()> {
        self.finish(w, path)?;
        w.save(path)
    }
}
impl Drop for Saver {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            match job.join() {
                Ok(Ok(_)) => {}
                Ok(Err(e)) => eprintln!("BACKGROUND_SAVE_EXIT_ERROR {e}"),
                Err(_) => eprintln!("BACKGROUND_SAVE_EXIT_PANIC"),
            }
        }
    }
}
pub fn self_test(dir: &Path) -> io::Result<()> {
    use crate::bag::Stack;
    use std::sync::mpsc::channel;
    std::fs::create_dir_all(dir)?;
    let mut w = crate::v010::arena();
    w.enable_life();
    w.bag.slots[0] = Stack {
        id: 110,
        count: 1,
        wear: 251,
    };
    w.sync_bag();
    w.set(60, 20, 60, 2);
    let p = dir.join("async-world.bin");
    let (tx, rx) = channel();
    let mut saver = Saver::default();
    assert!(saver.start_inner(&mut w, &p, Some(rx))?);
    assert!(saver.pending());
    assert!(!w.dirty);
    assert!(!saver.poll(&mut w, &p)?);
    assert!(!saver.start(&mut w, &p)?);
    w.set(60, 20, 60, 3);
    w.bag.slots[0].wear = 250;
    w.dirty = true;
    assert!(w.dirty);
    tx.send(()).unwrap();
    saver.finish(&mut w, &p)?;
    assert!(w.dirty);
    assert!(!saver.pending());
    let loaded = World::load(&p)?;
    assert_eq!(loaded.get(60, 20, 60), 2);
    assert_eq!(loaded.bag.slots[0].wear, 251);
    drop(loaded);
    saver.save_sync(&mut w, &p)?;
    let loaded = World::load(&p)?;
    assert_eq!(loaded.get(60, 20, 60), 3);
    assert_eq!(loaded.bag.slots[0].wear, 250);
    drop(loaded);
    // Explicit flush serializes a pending old snapshot before the newer world state.
    let (tx, rx) = channel();
    saver.start_inner(&mut w, &p, Some(rx))?;
    w.set(60, 20, 60, 4);
    let release = thread::spawn(move || tx.send(()).unwrap());
    saver.save_sync(&mut w, &p)?;
    release.join().unwrap();
    let loaded = World::load(&p)?;
    assert_eq!(loaded.get(60, 20, 60), 4);
    drop(loaded);
    // A failed background write must surface and preserve dirty state/the existing valid world.
    let before = std::fs::read(&p)?;
    let bad = dir.join("not-a-directory");
    std::fs::write(&bad, b"guard")?;
    saver.start(&mut w, &bad.join("world.bin"))?;
    assert!(saver.finish(&mut w, &p).is_err());
    assert!(w.dirty);
    assert_eq!(std::fs::read(&p)?, before);
    drop(w);
    // Real released17 fixture migration still makes an exact backup and commits18.
    let p = dir.join("actual-v17.bin");
    let bytes = std::fs::read(&p)?;
    let mut w = World::load(&p)?;
    assert_eq!(w.loaded_version, 17);
    saver.start(&mut w, &p)?;
    saver.finish(&mut w, &p)?;
    assert_eq!(w.loaded_version, SAVE_VERSION);
    assert_eq!(std::fs::read(p.with_extension("v17-backup.bin"))?, bytes);
    drop(w);
    let next = World::load(&p)?;
    assert_eq!(next.loaded_version, SAVE_VERSION);
    drop(next);
    // Drop drains its sole worker: there can be no unfinished writer after application exit.
    let mut w = crate::v010::arena();
    w.enable_life();
    let p = dir.join("drain-world.bin");
    saver.start(&mut w, &p)?;
    drop(saver);
    let n = World::load(&p)?;
    assert_eq!(n.seed, w.seed);
    println!("V024_ASYNC_SAVE_BOUND1_NONBLOCKING_POLL_SNAPSHOT_DIRTY_EDIT_ORDER_ERROR_ACTUAL17_BACKUP19_EXIT_DRAIN_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, s: &mut crate::settings::Settings) {
    *w = crate::v010::arena();
    w.enable_life();
    w.creative = false;
    w.actors.clear();
    w.player = [60.5, 10., 65.5, 0., -0.1];
    w.bag.slots.fill(crate::bag::Stack::default());
    w.bag.slots[0] = crate::bag::Stack {
        id: 110,
        count: 1,
        wear: 251,
    };
    w.set(60, 20, 60, 2);
    w.set(62, 10, 65, 9);
    w.grid.cells.fill(crate::bag::Stack::default());
    for i in [0, 1, 2] {
        w.grid.cells[i] = crate::bag::Stack {
            id: 37,
            count: 2,
            wear: 0,
        };
    }
    for i in [4, 7] {
        w.grid.cells[i] = crate::bag::Stack {
            id: 15,
            count: 2,
            wear: 0,
        };
    }
    w.sync_bag();
    s.rain = false;
    s.third_person = false;
    s.front_camera = false;
}
