"""Finite ARM64 fixture; QEMU killed on timeout. No physical-device acceptance."""
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');AOT=R.parent/'work/aot-build'
sys.path.insert(0,str(REF/'src'));from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash
ANALYSIS=Path('E:/casino-99/analysis');out=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09';out.mkdir(exist_ok=True)
INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C
export BRICKRUST_LOCK=/tmp/brickrust.lock
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib
/bin/busybox grep oom_kill /proc/vmstat
/fixture-run --kernel49 60 /guard /brickrust --self-test /tmp/contracts
code=$?; echo STOCK_LOGIC_EXIT=$code
/fixture-run --kernel49 30 /guard /brickrust --input-self-test
code=$?; echo STOCK_INPUT_EXIT=$code
/guard /bin/sh -c '/bin/busybox sleep 60 & echo $! >/tmp/guard-child.pid; wait' &
guardpid=$!
/bin/busybox sleep 1
/guard /bin/sh -c 'exit 0'
echo GUARD_DUPLICATE_EXIT=$?
/bin/busybox kill -TERM "$guardpid"
wait "$guardpid"
echo GUARD_TERM_EXIT=$?
childpid=$(/bin/busybox cat /tmp/guard-child.pid)
if /bin/busybox kill -0 "$childpid" 2>/dev/null; then echo GUARD_ORPHAN_FAIL; else echo GUARD_NO_ORPHAN_PASS; fi
export LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy
export EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa
export SDL_NO_SIGNAL_HANDLERS=1
/fixture-run --kernel49 360 /guard /brickrust --windowed --fixture-small --fixture-scenario --frames 60 --data-dir /tmp/play --capture /tmp/first.ppm
code=$?; echo GRAPHICS_FIRST_EXIT=$code
if [ -f /tmp/play/world.bin ]; then
 echo FIRST_SAVE_BEGIN; /bin/busybox base64 /tmp/play/world.bin; echo FIRST_SAVE_END
fi
/fixture-run --kernel49 90 /guard /brickrust --windowed --fixture-small --frames 2 --no-help --data-dir /tmp/play --capture /tmp/reload.ppm
code=$?; echo GRAPHICS_RELOAD_EXIT=$code
if [ -f /tmp/play/world.bin ]; then
 echo RELOAD_SAVE_BEGIN; /bin/busybox base64 /tmp/play/world.bin; echo RELOAD_SAVE_END
fi
for name in first reload; do
 if [ -f /tmp/$name.ppm ]; then echo FRAME_BEGIN_$name; /bin/busybox base64 /tmp/$name.ppm; echo FRAME_END_$name; fi
done
/bin/busybox grep oom_kill /proc/vmstat
echo BRICKRUST_FIXTURE_DONE
poweroff -f
'''
assert file_hash(KERNEL)=='84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef'
if '--reparse' not in sys.argv:
 archive=R/'build/private-v09-play-test.cpio.gz'
 with gzip.open(archive,'wb',compresslevel=1) as stream:
  c=Cpio(stream);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','sys','tmp','etc']:c.put(n,DIR)
  c.put('tmp/play',DIR);c.put('tmp/play/skins',DIR);c.add('tmp/play/bedrock.brpack',R/'private/bedrock-fidelity-2026-12-05/pack/bedrock.brpack');c.add('tmp/play/skins/BedrockAlex.brskin',R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins/BedrockAlex.brskin');c.put('tmp/play/skin.txt',FILE,b'BedrockAlex\n')
  c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,INIT.encode());c.add('brickrust',R/'build/brickrust');c.add('guard',R/'build/brickrust-supervisor');c.add('fixture-run',R/'tools/fixture/fixture-run')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[str(QEMU),'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',str(KERNEL),'-initrd',str(archive),'-append','console=ttyAMA0 panic=1 rdinit=/init quiet']
 start=time.time()
 with (out/'serial.log').open('wb') as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=480);code=p.returncode
  except subprocess.TimeoutExpired:code=124
else:
 previous=json.loads((out/'result.json').read_text());assert previous['native_elf_sha256']==file_hash(R/'build/brickrust');code=previous['qemu_exit'];cmd=previous['command'];start=time.time()-previous['wall_seconds']
text=(out/'serial.log').read_text(errors='replace')
def section(start,end,name):
 m=re.search(re.escape(start)+r'\r?\n([\s\S]*?)'+re.escape(end),text)
 if not m:return None
 data=base64.b64decode(m[1]);(out/name).write_bytes(data);return data
first=section('FIRST_SAVE_BEGIN','FIRST_SAVE_END','first-world.bin');reload=section('RELOAD_SAVE_BEGIN','RELOAD_SAVE_END','reload-world.bin')
for name in ['first','reload']:
 frame=section('FRAME_BEGIN_'+name,'FRAME_END_'+name,name+'.ppm')
 if frame:
  try:
   from PIL import Image
   Image.open(out/(name+'.ppm')).save(out/(name+'.png'))
  except ImportError:pass
def saved(data):
 if data is None:return None
 base=53+192*48*192;version=struct.unpack_from('<I',data,8)[0];m=data[base:-8]
 return {'save_version':version,'seed':struct.unpack_from('<Q',data,12)[0],'player':struct.unpack_from('<5f',data,32),'selected':data[52],'block_sha256':hashlib.sha256(data[53:base]).hexdigest(),'solid_sha256':hashlib.sha256(bytes(0 if v==23 or 29<=v<=43 else v for v in data[53:base])).hexdigest(),'file_bytes':len(data),'creative':bool(m[8]) if version>=2 else True,'health':m[9] if version>=2 else 20,'inventory':list(struct.unpack_from('<16H',m,10)) if version>=2 else [0]*16,'tools':list(struct.unpack_from('<3H',m,42)) if version>=2 else [0]*3,'game_time':struct.unpack_from('<f',m,48)[0] if version>=2 else 90.0,'actors':[{'kind':m[65+i*40],'health':m[66+i*40],'cooldown':struct.unpack_from('<f',m,89+i*40)[0],'position':struct.unpack_from('<3f',m,69+i*40)}for i in range(m[64])] if version>=4 else []}

a,b=saved(first),saved(reload);markers=['STOCK_LOGIC_EXIT=0','BRICKRUST_ACTOR_TEN_MINUTE_SIMULATION_BOUNDARY_SAVE_PASS','BRICKRUST_ACTOR_LIMIT_RAY_OCCLUSION_COMBAT_LOOT_CODEC_PASS','BRICKRUST_WORLD_SLOTS_SAVE_SWITCH_RESTORE_INVALID_POINTER_PASS','BRICKRUST_COLLECT_CRAFT_BENCH_TOOLS_DURABILITY_PLACE_TRANSACTION_HEALTH_PASS','BRICKRUST_V1_BACKUP_MIGRATION_V2_METADATA_PASS','STOCK_INPUT_EXIT=0','BRICKRUST_SIX_AXIS_NEUTRAL_TRIGGER_CAMERA_RELEASE_LEGACY_CONFIG_PASS','BRICKRUST_STOCK_SDL_VIRTUAL_ANALOG_BUTTON_RELEASE_HAT_COMBO_PASS','GUARD_DUPLICATE_EXIT=73','GUARD_TERM_EXIT=143','GUARD_NO_ORPHAN_PASS','GRAPHICS_FIRST_EXIT=0','GRAPHICS_RELOAD_EXIT=0','BRICKRUST_WORLD_DETERMINISM_EDIT_RAY_COLLISION_SAVE_RELOAD_CORRUPTION_PASS','BRICKRUST_FIXTURE_DONE'];oom=re.findall(r'^oom_kill (\d+)',text,re.M);runs=re.findall(r'GAME_FIXTURE_EXIT=(\d+) HWM_KIB=(\d+) WALL_MS=(\d+)',text)
world_runs=re.findall(r'WORLD_SAVED[^\n]*edits=(\d+) movement=([\d.]+)',text)
passed=code==0 and all(x in text for x in markers) and a is not None and b is not None and a['seed']==b['seed'] and a['save_version']==b['save_version']==6 and a['inventory']==b['inventory'] and a['tools']==b['tools'] and a['health']==b['health'] and a['creative']==b['creative'] and len(a['actors'])==len(b['actors'])<=12 and all(x['kind']==y['kind'] and (x['health']==y['health'] or (x['kind']==3 and not a['creative'] and (a['game_time']<300 or a['game_time']>=540) and x['health']>1 and y['health']==x['health']-1 and x['cooldown']<0.11)) and max(abs(c-d)for c,d in zip(x['position'],y['position']))<0.3 for x,y in zip(a['actors'],b['actors'])) and a['solid_sha256']==b['solid_sha256'] and max(abs(x-y) for x,y in zip(a['player'],b['player']))<0.15 and len(oom)==2 and oom[0]==oom[1] and len(runs)==4 and all(r[0]=='0' for r in runs) and world_runs and int(world_runs[0][0])>=2 and float(world_runs[0][1])>0.1
result={'private_pack_sha256':file_hash(R/'private/bedrock-fidelity-2026-12-05/pack/bedrock.brpack'),'pass':bool(passed),'qemu_exit':code,'wall_seconds':round(time.time()-start,2),'vm_mib':768,'cpu':'QEMU TCG CortexA53x2','kernel':'Debian6.1 plus>=291 syscall ENOSYS filter; actual Stock4.9 NOT TESTED','logic_sdl':'Stock TG4040 SDL2 2.30.8','graphics':'fixture-only upstream SDL2 + Mesa softpipe GLES2; PowerVR NOT TESTED','run_hwm_kib_and_ms':runs,'stock_virtual_gamepad':'PASS' if 'STOCK_INPUT_EXIT=0' in text else 'FAIL','supervisor_duplicate_term_no_orphan':'PASS' if all(x in text for x in ['GUARD_DUPLICATE_EXIT=73','GUARD_TERM_EXIT=143','GUARD_NO_ORPHAN_PASS']) else 'FAIL','oom_kill_samples':oom,'actor_daylight_tick_deltas':[x['health']-y['health']for x,y in zip(a['actors'],b['actors'])] if a and b else [],'first':a,'reload':b,'native_elf_sha256':file_hash(R/'build/brickrust'),'physical_TG4040':'NOT TESTED','physical_gamepad_audio_Home':'NOT TESTED','command':cmd}
(out/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2));print('\n'.join(line for line in text.splitlines() if 'ERROR' in line or '_EXIT=' in line or 'GAME_READY' in line or 'BLOCK_EDIT' in line or 'WORLD_SAVED' in line));assert passed
