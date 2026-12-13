# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v011/arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v011/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
runs={
'inventory':'--fixture-v010-scene inventory --fixture-menu inventory --frames 1',
'catalog':'--fixture-v010-scene ui --fixture-menu catalog --frames 1',
'pigfront':'--fixture-v011-animal 5 --frames 1',
'pigside':'--fixture-v011-animal 5 --fixture-v011-side --frames 1',
'sheepfront':'--fixture-v011-animal 4 --frames 1',
'sheepside':'--fixture-v011-animal 4 --fixture-v011-side --frames 1',
'stevesit':'--fixture-v010-scene ui --fixture-v011-sit --frames 1',
'alexsit':'--fixture-v010-scene ui --fixture-v011-sit --frames 1',
'stevehand':'--fixture-v011-empty --frames 1',
'alexhand':'--fixture-v011-empty --frames 1',
'ui':'--fixture-v010-scene ui --fixture-v010-ui --fixture-small --frames 11',
'play':'--fixture-v010-scene play --fixture-scenario --fixture-small --frames 60',
'reload':'--fixture-small --frames 2',
'migrate':'--fixture-small --fixture-menu inventory --frames 1'}
shell='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C BRICKRUST_LOCK=/tmp/test.lock
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib SDL_AUDIODRIVER=dummy
/bin/busybox grep oom_kill /proc/vmstat
/runner --kernel49 90 /guard /brickrust --self-test /tmp/contracts
echo CORE_EXIT=$?
echo BEGIN_CORE_V6_BACKUP; /bin/busybox gzip -c /tmp/contracts/actual-v6.v6-backup.bin | /bin/busybox base64; echo END_CORE_V6_BACKUP
/bin/busybox df -k / /tmp
/bin/busybox rm -rf /tmp/contracts
/runner --kernel49 20 /guard /brickrust --input-self-test
echo INPUT_EXIT=$?
/runner --kernel49 20 /guard /brickrust --audio-self-test
echo AUDIO_EXIT=$?
/guard /bin/sh -c '/bin/busybox sleep 60 & echo $! >/tmp/child.pid; wait' &
pid=$!
/bin/busybox sleep 1
/guard /bin/sh -c 'exit 0'
echo DUPLICATE_EXIT=$?
/bin/busybox kill -TERM "$pid"
wait "$pid"
echo TERM_EXIT=$?
if /bin/busybox kill -0 "$(/bin/busybox cat /tmp/child.pid)" 2>/dev/null; then echo ORPHAN_FAIL; else echo NO_ORPHAN_PASS; fi
export LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1
/runner --kernel49 30 /guard /brickrust --pack-self-test /tmp/pack.brpack
code=$?; echo PACK_EXIT=$code
if [ "$code" -ne 0 ]; then /bin/busybox grep oom_kill /proc/vmstat; poweroff -f; exit 1; fi
'''
for n,args in runs.items():
 data='play'if n=='reload'else n
 shell+=f'/runner --kernel49 {360 if n=="play"else 120} /guard /brickrust --windowed --no-help --fixture-v010 {args} --data-dir /tmp/{data} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 for label,path in [(n+'_FRAME','/tmp/'+n+'.ppm'),(n+'_SAVE','/tmp/'+data+'/world.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
 shell+=f'/bin/busybox rm -f /tmp/{n}.ppm\n'
 if n not in ['play','migrate']:shell+=f'/bin/busybox rm -f /tmp/{data}/world.bin /tmp/{data}/world.tmp\n'
 shell+='/bin/busybox df -k / /tmp\n'
for label,path in [('MIGRATION_BACKUP','/tmp/migrate/world.v6-backup.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v011-integration.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('tmp/contracts/actual-v6.bin',old);c.add('tmp/pack.brpack',pack)
  for n in runs:
   if n=='reload':continue
   c.put('tmp/'+n,DIR);c.put('tmp/'+n+'/skins',DIR);c.add('tmp/'+n+'/bedrock.brpack',pack)
   skin='Steve'if n.startswith('steve')else'Alex';c.add('tmp/'+n+'/skins/Bedrock'+skin+'.brskin',R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'));c.put('tmp/'+n+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode())
  c.add('tmp/migrate/world.bin',old);c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'];start=time.time()
 with (O/'serial.log').open('wb')as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=900);rc=p.returncode
  except subprocess.TimeoutExpired:rc=124
 (O/'run.json').write_text(json.dumps({'command':list(map(str,cmd)),'qemu_exit':rc,'wall_seconds':round(time.time()-start,2),'native_elf_sha256':elf},indent=2),encoding='utf-8')
run=json.loads((O/'run.json').read_text());assert run['native_elf_sha256']==elf
s=(O/'serial.log').read_text(errors='replace')
def section(label):
 m=re.search(r'^BEGIN_'+label+r'\r?\n([\s\S]*?)^END_'+label,s,re.M)
 if not m:raise ValueError('missing '+label)
 return gzip.decompress(base64.b64decode(re.sub(r'\s','',m[1]),validate=True))
def checksum(b):
 h=0xcbf29ce484222325
 for v in b:h=((h^v)*0x100000001b3)&0xffffffffffffffff
 return h
AI_BYTES=12+12*8+16*28;BAG_BYTES=362
saves={};images={}
for n in runs:
 frame=section(n+'_FRAME');assert frame.startswith(b'P6\n');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==((256,192)if n in ['ui','play','reload','migrate']else (512,384));im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'))
 b=section(n+'_SAVE');(O/(n+'-world.bin')).write_bytes(b);assert b[:8]==b'BRKRST01'and struct.unpack_from('<I',b,8)[0]==7 and checksum(b[:-8])==struct.unpack_from('<Q',b,len(b)-8)[0]
 base=53+192*48*192;end=len(b)-8;bag=end-20-AI_BYTES-BAG_BYTES;assert b[bag:bag+8]==b'BRKSLOT1'and b[bag+8]==1
 stacks=[struct.unpack_from('<3H',b,bag+12+i*6)for i in range(37)];totals={}
 for ident,count,wear in stacks:
  if count:totals[ident]=totals.get(ident,0)+count
 saves[n]={'bytes':len(b),'file_sha256':hashlib.sha256(b).hexdigest(),'blocks_sha256':hashlib.sha256(b[53:base]).hexdigest(),'bag_sha256':hashlib.sha256(b[bag:bag+BAG_BYTES]).hexdigest(),'totals':totals,'stacks':stacks,'health':b[base+9],'player':struct.unpack_from('<5f',b,32),'hotbar':b[bag+9]}
a=saves['play'];b=saves['reload'];u=saves['ui'];m=saves['migrate'];base=53+192*48*192
checks={
'all_processes_exit_zero':all('RUN_'+n+'_EXIT=0'in s for n in runs)and all(x in s for x in ['CORE_EXIT=0','INPUT_EXIT=0','AUDIO_EXIT=0','PACK_EXIT=0']),
'no_oom':re.findall(r'^oom_kill (\d+)',s,re.M)==['0','0'],
'new_contracts':all(x in s for x in ['V011_CREATIVE_OWNED_TOTAL_SLOTS_CURSOR_OVERFLOW_EMPTY_CATALOG_PASS','V011_PIG_ROTATED_CUBES_SHEEP_INHERITED_LEGS_FLOOR_HEIGHT_SIT_POSE_PASS','V010_MULTI_STACK_OVER999_PICKUP_SAVE_FLOW10_RAY_SHAPE_PASS','V010_ATLAS_ITEM_REGIONS_EXACT_PLAYER_REGION_UNTOUCHED_PASS','V010_SLOTS36_HOTBAR9_SPLIT_MERGE_CURSOR_TOOL_FULLBAG_ROLLBACK_WATER_BUCKET_WETSLAB_QUEUE_REOPEN_PASS','V010_IRON_SMELT_3INGOTS_CRAFT_BUCKET_SAVE_REOPEN_PASS','V010_CREEPER_FUSE_CANCEL_LOS_EXPLODE_SKELETON_ARROWS_WALL_BLOCK_TIMER_PROJECTILE_REOPEN_CORRUPT_REJECT_PASS','V010_ACTUAL_V6_BYTE_IDENTICAL_BACKUP_ALL_BLOCKS_ITEM_TOTALS_V7_REOPEN_PASS']),
'actual_inventory_input':s.count('V010_UI_ACTION')>=4 and u['stacks'][0]==(4,16,0)and u['stacks'][36]==(0,0,0),
'actual_play_mine_place_move':((a['player'][0]-60.5)**2+(a['player'][2]-65.5)**2)>0.01 and any(int(ed)>=2 and float(mv)>0.1 for ed,mv in re.findall(r'WORLD_SAVED[^\n]*edits=(\d+) movement=([\d.]+)',s)),
'play_save_reopen':a['bag_sha256']==b['bag_sha256']and a['blocks_sha256']==b['blocks_sha256']and a['health']==b['health']and max(abs(x-y)for x,y in zip(a['player'],b['player']))<0.15,
'actual_v6_backup_exact':section('MIGRATION_BACKUP')==old_bytes and section('CORE_V6_BACKUP')==old_bytes,
'migration_blocks_unchanged':m['blocks_sha256']==hashlib.sha256(old_bytes[53:base]).hexdigest(),
'supervisor_no_orphan':all(x in s for x in ['DUPLICATE_EXIT=73','TERM_EXIT=143','NO_ORPHAN_PASS'])and 'ORPHAN_FAIL'not in s,
'all_captures':list(images)==list(runs)}
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'native_elf_sha256':elf,'private_pack_sha256':file_hash(pack),'run':run,'vm_mib':768,'cpu':'QEMU TCG CortexA53x2','logic':'StockSDL2 2.30.8/glibc2.33 plus >=291 ENOSYS filter','graphics':'fixture upstreamSDL2/Mesa softpipe GLES2','kernel':'Debian6.1; Stock4.9 NOT TESTED','run_hwm_kib_and_ms':re.findall(r'GAME_FIXTURE_EXIT=(\d+) HWM_KIB=(\d+) WALL_MS=(\d+)',s),'oom_kill_samples':re.findall(r'^oom_kill (\d+)',s,re.M),'frames_sha256':images,'saves':saves,'physical_TG4040':'NOT TESTED','actual_Bedrock_runtime_parity':'NOT TESTED'}
(O/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps({k:v for k,v in result.items()if k!='saves'},indent=2));assert result['pass']