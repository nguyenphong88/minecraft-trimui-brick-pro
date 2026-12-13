from pathlib import Path
import shutil,json
r=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');b=r/'work/v024-before-async-save';assert not b.exists();b.mkdir();shutil.copytree(r/'src',b/'src');shutil.copy2(r/'build/brickrust',b/'brickrust');shutil.copy2(r/'reports/build.json',b/'build.json')
(r/'src/background_save.rs').write_text('''//! One bounded snapshot, one writer. Explicit save/switch/exit joins before any next disk write.
use crate::world::{World,SAVE_VERSION};
use std::{io,path::{Path,PathBuf},thread::{self,JoinHandle},time::Instant};
struct Done{path:PathBuf,seed:u64,old_version:u32}
#[derive(Default)]pub struct Saver{job:Option<JoinHandle<io::Result<Done>>>}
impl Saver{
 pub fn pending(&self)->bool{self.job.is_some()}
 pub fn start(&mut self,w:&mut World,path:&Path)->io::Result<bool>{self.start_inner(w,path,None)}
 fn start_inner(&mut self,w:&mut World,path:&Path,gate:Option<std::sync::mpsc::Receiver<()>>)->io::Result<bool>{
  if self.pending(){return Ok(false)}
  let at=Instant::now();let mut snapshot=w.clone();let snapshot_us=at.elapsed().as_micros();let path=path.to_path_buf();let seed=w.seed;let old_version=w.loaded_version;
  let job=thread::Builder::new().name("brickrust-save".into()).stack_size(256*1024).spawn(move||{
   if let Some(gate)=gate{gate.recv_timeout(std::time::Duration::from_secs(10)).map_err(|_|io::Error::other("save fixture gate timeout"))?;}
   let at=Instant::now();snapshot.save(&path)?;println!("AUTOSAVE_COMPLETE seed={} total_us={}",seed,at.elapsed().as_micros());Ok(Done{path,seed,old_version})
  })?;
  self.job=Some(job);w.dirty=false;println!("AUTOSAVE_QUEUED seed={} snapshot_us={} pending_limit=1",seed,snapshot_us);Ok(true)
 }
 pub fn poll(&mut self,w:&mut World,path:&Path)->io::Result<bool>{if self.job.as_ref().is_some_and(|h|h.is_finished()){self.finish(w,path)?;Ok(true)}else{Ok(false)}}
 pub fn finish(&mut self,w:&mut World,path:&Path)->io::Result<()>{
  let Some(job)=self.job.take()else{return Ok(())};
  let result=job.join().map_err(|_|io::Error::other("background save panicked")).and_then(|r|r);
  match result{
   Ok(done)=>{if done.path==path&&done.seed==w.seed&&w.loaded_version==done.old_version{w.loaded_version=SAVE_VERSION;w.migrated_v1=false;w.expanded_legacy=false;}Ok(())},
   Err(e)=>{w.dirty=true;Err(e)}
  }
 }
 pub fn save_sync(&mut self,w:&mut World,path:&Path)->io::Result<()>{self.finish(w,path)?;w.save(path)}
}
impl Drop for Saver{fn drop(&mut self){if let Some(job)=self.job.take(){match job.join(){Ok(Ok(_))=>{},Ok(Err(e))=>eprintln!("BACKGROUND_SAVE_EXIT_ERROR {e}"),Err(_)=>eprintln!("BACKGROUND_SAVE_EXIT_PANIC")}}}}
pub fn self_test(dir:&Path)->io::Result<()>{
 use crate::bag::Stack;use std::sync::mpsc::channel;
 std::fs::create_dir_all(dir)?;let mut w=crate::v010::arena();w.enable_life();w.bag.slots[0]=Stack{id:110,count:1,wear:251};w.sync_bag();w.set(60,20,60,2);
 let p=dir.join("async-world.bin");let (tx,rx)=channel();let mut saver=Saver::default();assert!(saver.start_inner(&mut w,&p,Some(rx))?);assert!(saver.pending());assert!(!w.dirty);assert!(!saver.poll(&mut w,&p)?);assert!(!saver.start(&mut w,&p)?);
 w.set(60,20,60,3);w.bag.slots[0].wear=250;w.dirty=true;assert!(w.dirty);tx.send(()).unwrap();saver.finish(&mut w,&p)?;assert!(w.dirty);assert!(!saver.pending());let loaded=World::load(&p)?;assert_eq!(loaded.get(60,20,60),2);assert_eq!(loaded.bag.slots[0].wear,251);drop(loaded);
 saver.save_sync(&mut w,&p)?;let loaded=World::load(&p)?;assert_eq!(loaded.get(60,20,60),3);assert_eq!(loaded.bag.slots[0].wear,250);drop(loaded);
 // Explicit flush serializes a pending old snapshot before the newer world state.
 let(tx,rx)=channel();saver.start_inner(&mut w,&p,Some(rx))?;w.set(60,20,60,4);let release=thread::spawn(move||{tx.send(()).unwrap()});saver.save_sync(&mut w,&p)?;release.join().unwrap();let loaded=World::load(&p)?;assert_eq!(loaded.get(60,20,60),4);drop(loaded);
 // A failed background write must surface and preserve dirty state/the existing valid world.
 let before=std::fs::read(&p)?;let bad=dir.join("not-a-directory");std::fs::write(&bad,b"guard")?;saver.start(&mut w,&bad.join("world.bin"))?;assert!(saver.finish(&mut w,&p).is_err());assert!(w.dirty);assert_eq!(std::fs::read(&p)?,before);
 drop(w);
 // Real released17 fixture migration still makes an exact backup and commits18.
 let p=dir.join("actual-v17.bin");let bytes=std::fs::read(&p)?;let mut w=World::load(&p)?;assert_eq!(w.loaded_version,17);saver.start(&mut w,&p)?;saver.finish(&mut w,&p)?;assert_eq!(w.loaded_version,SAVE_VERSION);assert_eq!(std::fs::read(p.with_extension("v17-backup.bin"))?,bytes);drop(w);let next=World::load(&p)?;assert_eq!(next.loaded_version,SAVE_VERSION);drop(next);
 // Drop drains its sole worker: there can be no unfinished writer after application exit.
 let mut w=crate::v010::arena();w.enable_life();let p=dir.join("drain-world.bin");saver.start(&mut w,&p)?;drop(saver);let n=World::load(&p)?;assert_eq!(n.seed,w.seed);
 println!("V024_ASYNC_SAVE_BOUND1_NONBLOCKING_POLL_SNAPSHOT_DIRTY_EDIT_ORDER_ERROR_ACTUAL17_BACKUP18_EXIT_DRAIN_PASS");Ok(())
}
''')
p=r/'src/main.rs';s=p.read_text();s=s.replace('mod actors;','mod actors;\nmod background_save;',1);needle='    let args: Vec<String> = std::env::args().collect();';s=s.replace(needle,needle+'\n    if value(&args,"--self-test-phase").as_deref()==Some("v024-io"){let d=PathBuf::from(value(&args,"--self-test").unwrap_or_else(||"/tmp/contracts".into()));background_save::self_test(&d)?;return Ok(())}',1)
s=s.replace('        let mut last_save = Instant::now();','        let mut saver=background_save::Saver::default();\n        let mut last_save = Instant::now();',1)
# All explicit sync saves join any earlier background snapshot before writing the same temporary file.
s=s.replace('w.save(&save)','saver.save_sync(&mut w,&save)')
needle='                                match storage::switch(&data, slot, &mut w, target) {';assert needle in s;s=s.replace(needle,'                                saver.finish(&mut w,&save)?;\n'+needle,1)
needle='            let frame_at = Instant::now();';assert needle in s;s=s.replace(needle,needle+'\n            saver.poll(&mut w,&save)?;',1)
old='''            if last_save.elapsed() >= Duration::from_secs(45) && w.dirty {
                saver.save_sync(&mut w,&save)?;
                last_save = Instant::now();
                println!("AUTOSAVE_OK pos={:?}", w.player)
            }''';assert old in s
s=s.replace(old,'''            if last_save.elapsed() >= Duration::from_secs(45) && w.dirty && !saver.pending(){
                if saver.start(&mut w,&save)?{last_save=Instant::now();}
            }''',1)
needle='                timings.report();';s=s.replace(needle,needle+'\n                println!("PERFORMANCE_CONTEXT menu={:?} save_pending={} slot={} frame={}",menu,saver.pending(),slot,frame);',1)
old='''            if frames.is_none() {
                let used = frame_at.elapsed();
                let target = Duration::from_micros(33333);
                if used < target {
                    std::thread::sleep(target - used)
                }
            }''';assert old in s
s=s.replace(old,'''            let before_sleep=frame_at.elapsed();let sleep_at=Instant::now();
            if frames.is_none(){let target=Duration::from_micros(33333);if before_sleep<target{std::thread::sleep(target-before_sleep);}}
            let wall_us=frame_at.elapsed().as_micros();
            if wall_us>=50000{println!("FRAME_STALL frame={} menu={:?} wall_us={} work_us={} sleep_us={} save_pending={}",frame,menu,wall_us,before_sleep.as_micros(),sleep_at.elapsed().as_micros(),saver.pending());}
''',1);p.write_text(s)
p=r/'src/game.rs';s=p.read_text().replace('#[derive(Clone, Copy, PartialEq, Eq)]','#[derive(Clone, Copy, Debug, PartialEq, Eq)]',1);p.write_text(s)
# Separate encode/checksum/write/fsync time, which older frame profiling omitted for periodic saves.
p=r/'src/world.rs';s=p.read_text();needle='    pub fn save(&mut self, path: &Path) -> io::Result<()> {';s=s.replace(needle,needle+'\n        let save_at=std::time::Instant::now();',1);s=s.replace('        let sum = checksum(&data);','        let encode_us=save_at.elapsed().as_micros();let hash_at=std::time::Instant::now();\n        let sum = checksum(&data);\n        let hash_us=hash_at.elapsed().as_micros();let backup_at=std::time::Instant::now();',1)
needle='        let tmp = path.with_extension("tmp");';s=s.replace(needle,'        let backup_us=backup_at.elapsed().as_micros();let write_at=std::time::Instant::now();\n'+needle,1)
needle='        f.write_all(&data)?;\n        f.sync_all()?;\n        drop(f);\n        fs::rename(&tmp, path)?;';assert needle in s;s=s.replace(needle,'        f.write_all(&data)?;\n        let write_us=write_at.elapsed().as_micros();let sync_at=std::time::Instant::now();\n        f.sync_all()?;\n        let fsync_us=sync_at.elapsed().as_micros();let commit_at=std::time::Instant::now();\n        drop(f);\n        fs::rename(&tmp, path)?;',1)
needle='        self.dirty = false;\n        self.migrated_v1 = false;';assert needle in s;s=s.replace(needle,'        println!("SAVE_PROFILE thread={} bytes={} encode_us={} hash_us={} backup_us={} write_us={} fsync_us={} commit_us={} total_us={}",std::thread::current().name().unwrap_or("unnamed"),data.len(),encode_us,hash_us,backup_us,write_us,fsync_us,commit_at.elapsed().as_micros(),save_at.elapsed().as_micros());\n'+needle,1);p.write_text(s)
print('ASYNC_SAVE_BOUNDED_WORKER_AND_STAGE_TELEMETRY_INTEGRATED')
