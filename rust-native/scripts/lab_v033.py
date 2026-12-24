from pathlib import Path
import sys,json,subprocess,os,hashlib,gzip,re,stat
R=Path(__file__).resolve().parents[1];os.chdir(R)
REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis')
build=json.loads(Path('reports/build.json').read_bytes())
assert file_hash(Path('build/brickrust'))==build['elf_sha256']
source=Path('work/v033-size-lab');source.mkdir(exist_ok=True)
env=os.environ.copy();env['TMP']=env['TEMP']=str(R/'build');env['CARGO_HOME']=str(R/'tools/cargo-home')
probe=r"""
if args.iter().any(|a|a=="--map-size-lab"){
 let path=Path::new("/tmp/expedition.bin");
 let mut w=crate::realms::generate(24);
 let size=crate::world::X;
 w.set(size-2,40,size-2,3);w.save(path)?;
 let mut saver=crate::background_save::Saver::default();
 w.set(size-2,40,size-2,8);
 saver.start(&mut w,path)?;saver.finish(&mut w,path)?;
 let disk=std::fs::metadata(path)?.len();
 let journal=std::fs::metadata(path.with_extension("pages")).map(|m|m.len()).unwrap_or(0);
 let v=World::load(path)?;
 assert_eq!(v.blocks,w.blocks);assert_eq!(v.get(size-2,40,size-2),8);assert_eq!(v.actors,w.actors);
 println!("EXPEDITION_REOPEN size={} bytes={} journal={} entities={}",size,disk,journal,v.actors.len());
 return Ok(());
}
"""
results={}
for n in (384,512,768):
 if Path('work/v033-validation-stop.request').exists():break
 for p in Path('src').glob('*.rs'):
  s=p.read_text(encoding='utf8').replace('"../package-v033/', '"../../package-v033/')
  if p.name=='world.rs':s=s.replace('i32 = 384;',f'i32 = {n};')
  if p.name=='main.rs':
   k='let args: Vec<String> = std::env::args().collect();';assert s.count(k)==1;s=s.replace(k,k+probe)
  (source/p.name).write_bytes(s.encode())
 exe=R/'build'/f'v033-lab-{n}'
 cmd=build['command'].copy();cmd[cmd.index(str(R/'src/main.rs'))]=str(R/source/'main.rs');cmd[-1]=str(exe)
 with (source/f'build-{n}.log').open('wb')as log:subprocess.run(cmd,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=100,check=True)
 script="""#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox grep oom_kill /proc/vmstat
export PATH=/bin LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib HOME=/tmp SDL_AUDIODRIVER=dummy
/runner --kernel49 95 /brickrust --map-size-lab
echo PROBE_EXIT=$?
/bin/busybox grep oom_kill /proc/vmstat
poweroff -f
"""
 archive=R/'build'/f'v033-lab-{n}.cpio.gz'
 with gzip.open(archive,'wb',compresslevel=1) as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for k in ['sh','poweroff']:c.put('bin/'+k,LINK,b'busybox')
  for k,p in STOCK_LIBS.items():c.add(k,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for k in ['dev','proc','tmp','sys']:c.put(k,DIR)
  c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('brickrust',exe);c.put('TRAILER!!!',0)
 with (source/f'run-{n}.log').open('wb')as log:
  p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','384','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=120)
 s=(source/f'run-{n}.log').read_text(errors='replace')
 match=re.search(r'EXPEDITION_REOPEN size=(\d+) bytes=(\d+) journal=(\d+) entities=(\d+)',s)
 ok=p.returncode==0 and 'PROBE_EXIT=0' in s and re.findall(r'oom_kill (\d+)',s)==['0','0'] and bool(match)
 results[n]=dict(passed=ok,probe_elf=file_hash(exe),hwm_kib=re.findall(r'GAME_FIXTURE_EXIT=0 HWM_KIB=(\d+)',s),sizes=match.groups() if match else None)
 print(n,results[n],flush=True)
 Path('reports/v033-size-lab.json').write_text(json.dumps(dict(results=results,host=__import__('platform').platform(),runtime='QEMU ARM64 Cortex-A53 x2, 384 MiB, glibc 2.33, headless generation, one write, async edit, simultaneous reopened world',target='Trimui Brick Pro TG4040 Stock OS /mnt/SDCARD/Apps/BrickRust/launch.sh',device='NOT TESTED',is_shipping_elf=False,graphics='NOT TESTED'),indent=2))
