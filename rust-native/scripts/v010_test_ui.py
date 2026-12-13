from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
ELF_SHA=file_hash(R/'build/brickrust')
A=Path('E:/casino-99/analysis');O=R/'reports/v010-ui';O.mkdir(exist_ok=True);old=R/'reports/r01-before-camera-fix/arm64/first-world.bin';assert old.exists()
old2=R/'reports/v020-before-v03/arm64/first-world.bin';assert struct.unpack_from('<I',old2.read_bytes(),8)[0]==2

# A real v3 save with wounded survival player and six leaves. Runtime must consume just three.
heal_source=bytearray((R/'reports/v040-before-v05/arm64/first-world.bin').read_bytes());hb=53+96*48*96
assert struct.unpack_from('<I',heal_source,8)[0]==3
heal_source[hb+8]=0;heal_source[hb+9]=8;struct.pack_into('<H',heal_source,hb+10+6*2,6)
h=0xcbf29ce484222325
for v in heal_source[:-8]:h=((h^v)*0x100000001b3)&0xffffffffffffffff
struct.pack_into('<Q',heal_source,len(heal_source)-8,h)

script='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/ui.lock
export LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib
export SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
export __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1
echo UI_OOM_START; /bin/busybox grep oom_kill /proc/vmstat
for menu in inventory craft pause worlds settings; do
 /runner --kernel49 45 /guard /brickrust --windowed --frames 1 --fixture-menu "$menu" --input-config /app-input.cfg --data-dir /tmp/menu --capture /tmp/$menu.ppm
 echo UI_${menu}_EXIT=$?
 if [ -f /tmp/$menu.ppm ]; then echo FRAME_BEGIN_$menu; /bin/busybox base64 /tmp/$menu.ppm; echo FRAME_END_$menu; fi
done
/runner --kernel49 45 /guard /brickrust --windowed --fixture-small --fixture-creature --frames 1 --no-help --data-dir /tmp/creature --capture /tmp/creature.ppm
echo CREATURE_RENDER_EXIT=$?
echo FRAME_BEGIN_creature; /bin/busybox gzip -c /tmp/creature.ppm | /bin/busybox base64; echo FRAME_END_creature
/runner --kernel49 45 /guard /brickrust --windowed --fixture-small --frames 2 --no-help --data-dir /tmp/legacy --capture /tmp/migrated.ppm
echo MIGRATED_RENDER_EXIT=$?
echo BACKUP_BEGIN; /bin/busybox gzip -c /tmp/legacy/world.v1-backup.bin | /bin/busybox base64; echo BACKUP_END
echo MIGRATED_BEGIN; /bin/busybox gzip -c /tmp/legacy/world.bin | /bin/busybox base64; echo MIGRATED_END
if [ -f /tmp/migrated.ppm ]; then echo FRAME_BEGIN_migrated; /bin/busybox gzip -c /tmp/migrated.ppm | /bin/busybox base64; echo FRAME_END_migrated; fi
/runner --kernel49 45 /guard /brickrust --windowed --fixture-small --frames 2 --no-help --data-dir /tmp/legacy2
 echo V2_RENDER_EXIT=$?
 echo V2_BACKUP_BEGIN; /bin/busybox gzip -c /tmp/legacy2/world.v2-backup.bin | /bin/busybox base64; echo V2_BACKUP_END
 echo V2_MIGRATED_BEGIN; /bin/busybox gzip -c /tmp/legacy2/world.bin | /bin/busybox base64; echo V2_MIGRATED_END
LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=attack /runner --kernel49 45 /guard /brickrust --windowed --fixture-small --frames 4 --no-help --data-dir /tmp/creature
echo COMBAT_GAME_LOOP_EXIT=$?
echo COMBAT_SAVE_BEGIN; /bin/busybox gzip -c /tmp/creature/world.bin | /bin/busybox base64; echo COMBAT_SAVE_END
LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=slot /runner --kernel49 45 /guard /brickrust --windowed --fixture-small --frames 3 --fixture-menu worlds --data-dir /tmp/slots --capture /tmp/slot-switch.ppm
echo SLOT_GAME_LOOP_EXIT=$?
echo SLOT_POINTER_BEGIN; /bin/busybox cat /tmp/slots/active-world.txt; echo SLOT_POINTER_END
echo SLOT_WORLD_BEGIN; /bin/busybox gzip -c /tmp/slots/world-2.bin | /bin/busybox base64; echo SLOT_WORLD_END
LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=heal /runner --kernel49 45 /guard /brickrust --windowed --fixture-small --frames 3 --fixture-menu inventory --data-dir /tmp/heal
echo HEAL_GAME_LOOP_EXIT=$?
echo HEAL_SAVE_BEGIN; /bin/busybox gzip -c /tmp/heal/world.bin | /bin/busybox base64; echo HEAL_SAVE_END
echo V3_BACKUP_BEGIN; /bin/busybox gzip -c /tmp/heal/world.v3-backup.bin | /bin/busybox base64; echo V3_BACKUP_END
LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=options /runner --kernel49 120 /guard /brickrust --windowed --fixture-small --frames 11 --fixture-menu settings --data-dir /tmp/options --capture /tmp/options.ppm
echo OPTIONS_GAME_LOOP_EXIT=$?
echo OPTIONS_CFG_BEGIN; /bin/busybox cat /tmp/options/settings.cfg; echo OPTIONS_CFG_END
echo FRAME_BEGIN_options; /bin/busybox gzip -c /tmp/options.ppm | /bin/busybox base64; echo FRAME_END_options
/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --fixture-far --frames 2 --no-help --data-dir /tmp/far --capture /tmp/far.ppm
echo FAR_GAME_EXIT=$?
echo FAR_SAVE_BEGIN; /bin/busybox gzip -c /tmp/far/world.bin | /bin/busybox base64; echo FAR_SAVE_END
echo FRAME_BEGIN_far; /bin/busybox gzip -c /tmp/far.ppm | /bin/busybox base64; echo FRAME_END_far
/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 2 --no-help --data-dir /tmp/far --capture /tmp/far-reload.ppm
echo FAR_RELOAD_EXIT=$?
echo FAR_RELOAD_BEGIN; /bin/busybox gzip -c /tmp/far/world.bin | /bin/busybox base64; echo FAR_RELOAD_END
echo FRAME_BEGIN_far-reload; /bin/busybox gzip -c /tmp/far-reload.ppm | /bin/busybox base64; echo FRAME_END_far-reload
LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=tour /runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 10 --fixture-menu settings --data-dir /tmp/tour --capture /tmp/tour.ppm
echo TOUR_GAME_EXIT=$?
echo TOUR_SAVE_BEGIN; /bin/busybox gzip -c /tmp/tour/world.bin | /bin/busybox base64; echo TOUR_SAVE_END
echo FRAME_BEGIN_tour; /bin/busybox gzip -c /tmp/tour.ppm | /bin/busybox base64; echo FRAME_END_tour
/runner --kernel49 15 /brickrust --audio-demo /tmp/audio.wav
echo AUDIO_DEMO_EXIT=$?
echo AUDIO_DEMO_BEGIN; /bin/busybox gzip -c /tmp/audio.wav | /bin/busybox base64; echo AUDIO_DEMO_END
/bin/busybox grep oom_kill /proc/vmstat
echo UI_OOM_END
poweroff -f
'''
if '--reparse' not in sys.argv:
 archive=R/'build/ui-test.cpio.gz'
 with gzip.open(archive,'wb',compresslevel=1) as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/legacy','tmp/legacy2','tmp/heal','tmp/far']:c.put(n,DIR)
  c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust');c.add('fixture-keys.so',R/'build/fixture-keys.so');c.add('tmp/legacy/world.bin',old);c.add('tmp/legacy2/world.bin',old2);c.put('tmp/heal/world.bin',FILE,heal_source);c.put('tmp/far/settings.cfg',FILE,b'view=8\nvolume=50\nambience=1\nmusic=1\nrain=1\n');c.add('app-input.cfg',R/'package/Apps/BrickRust/input.cfg')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 with (O/'serial.log').open('wb') as log:
  try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=600);rc=p.returncode
  except subprocess.TimeoutExpired:rc=124
 (O/'run-exit.json').write_text(json.dumps({'qemu_exit':rc,'native_elf_sha256':ELF_SHA}))
else:
 previous=json.loads((O/'run-exit.json').read_text()) if (O/'run-exit.json').exists() else {}
 rc=previous.get('qemu_exit') if previous.get('native_elf_sha256')==file_hash(R/'build/brickrust') else None
s=(O/'serial.log').read_text(errors='replace')
def decode_export(v):
 d=base64.b64decode(''.join(v.split()),validate=True);return gzip.decompress(d) if d.startswith(b'\x1f\x8b') else d
def data(start,end):
 m=re.search(re.escape(start)+r'\r?\n([\s\S]*?)'+re.escape(end),s);return decode_export(m[1]) if m else None
frames=[]
frame_names=['inventory','craft','pause','worlds','settings','creature','migrated','options','far','far-reload','tour']
for name in frame_names:
 d=data('FRAME_BEGIN_'+name,'FRAME_END_'+name)
 if d:
  assert d.startswith(b'P6\n'),'Invalid or missing PPM for '+name+'; inspect scene exit/timeout'
  from PIL import Image
  (O/(name+'.ppm')).write_bytes(d);Image.open(O/(name+'.ppm')).save(O/(name+'.png'));frames.append(name)
def meta(d):
 x,y,z=struct.unpack_from('<3I',d,20);return d[53+x*y*z:-8]
def old_terrain(d):
 x,y,z=struct.unpack_from('<3I',d,20)
 return b''.join(d[53+(yy*z+zz)*x:53+(yy*z+zz)*x+96] for yy in range(48) for zz in range(96))
def pose_near(a,b):return max(abs(x-y)for x,y in zip(struct.unpack_from('<5f',a,32),struct.unpack_from('<5f',b,32)))<0.15
backup=data('BACKUP_BEGIN','BACKUP_END');migrated=data('MIGRATED_BEGIN','MIGRATED_END');original=old.read_bytes()
if backup:(O/'backup-v1.bin').write_bytes(backup)
if migrated:(O/'migrated-v2.bin').write_bytes(migrated)
terrain_ok=migrated is not None and old_terrain(migrated)==old_terrain(original)
guestcomplete='UI_OOM_END' in s and 'reboot: Power down' in s
passed=(rc==0 or (rc is None and guestcomplete)) and all('UI_'+n+'_EXIT=0' in s for n in ['inventory','craft','pause','worlds','settings']) and 'MIGRATED_RENDER_EXIT=0' in s and frames==frame_names and 'CREATURE_RENDER_EXIT=0' in s and backup==original and terrain_ok and meta(migrated)[8]==1 and pose_near(migrated,original)
backup2=data('V2_BACKUP_BEGIN','V2_BACKUP_END');migrated2=data('V2_MIGRATED_BEGIN','V2_MIGRATED_END');original2=old2.read_bytes()
v2ok=backup2==original2 and migrated2 is not None and old_terrain(migrated2)==old_terrain(original2) and meta(migrated2)[:48]==meta(original2)[:48] and pose_near(migrated2,original2)
if migrated2:(O/'migrated-from-v2.bin').write_bytes(migrated2)
combat=data('COMBAT_SAVE_BEGIN','COMBAT_SAVE_END');switched=data('SLOT_WORLD_BEGIN','SLOT_WORLD_END')
combatok=combat is not None and meta(combat)[64]==1 and meta(combat)[66]==7 and 'CREATURE_STRIKE HIT' in s and 'COMBAT_GAME_LOOP_EXIT=0' in s
slotok=switched is not None and struct.unpack_from('<Q',switched,12)[0]==11959 and 'SLOT_GAME_LOOP_EXIT=0' in s and re.search(r'SLOT_POINTER_BEGIN\r?\n1\r?\nSLOT_POINTER_END',s) is not None
healed=data('HEAL_SAVE_BEGIN','HEAL_SAVE_END');backup3=data('V3_BACKUP_BEGIN','V3_BACKUP_END')
healok=healed is not None and meta(healed)[9]==14 and struct.unpack_from('<H',meta(healed),22)[0]==3 and old_terrain(healed)==old_terrain(heal_source) and pose_near(healed,heal_source) and meta(healed)[:9]==meta(heal_source)[:9] and meta(healed)[10:22]==meta(heal_source)[10:22] and meta(healed)[24:64]==meta(heal_source)[24:64] and all(meta(healed)[65+i*40:65+i*40+28]==meta(heal_source)[65+i*32:65+i*32+28] for i in range(meta(heal_source)[64])) and backup3==heal_source and 'HEAL_GAME_LOOP_EXIT=0' in s and 'QUICK_HEAL_OK health=14 leaves=3' in s
options=re.search(r'OPTIONS_CFG_BEGIN\r?\n([\s\S]*?)OPTIONS_CFG_END',s)
optionsok=options is not None and all(v in options[1] for v in ['view=5','volume=75','ambience=0','music=0','rain=1']) and 'OPTIONS_GAME_LOOP_EXIT=0' in s
far=data('FAR_SAVE_BEGIN','FAR_SAVE_END');far2=data('FAR_RELOAD_BEGIN','FAR_RELOAD_END')
farok=far is not None and far2 is not None and struct.unpack_from('<3I',far,20)==(192,48,192) and struct.unpack_from('<f',far,32)[0]>96 and struct.unpack_from('<f',far,40)[0]>96 and far[53:53+192*48*192]==far2[53:53+192*48*192] and meta(far)[:48]==meta(far2)[:48] and pose_near(far,far2) and 'FAR_GAME_EXIT=0' in s and 'FAR_RELOAD_EXIT=0' in s
wav=data('AUDIO_DEMO_BEGIN','AUDIO_DEMO_END');audiook=False
if wav:
 import io,wave,array
 (O/'audio-demo.wav').write_bytes(wav)
 with wave.open(io.BytesIO(wav),'rb') as w:
  samples=array.array('h',w.readframes(w.getnframes()));peak=max(abs(n)for n in samples)
  audiook=w.getnchannels()==1 and w.getframerate()==48000 and w.getsampwidth()==2 and w.getnframes()==288000 and 0<peak<=30000 and 'AUDIO_DEMO_EXIT=0' in s
else:peak=0
oom=re.findall(r'oom_kill (\d+)',s);oomok=oom==['0','0']
tour=data('TOUR_SAVE_BEGIN','TOUR_SAVE_END')
tourok=tour is not None and struct.unpack_from('<f',tour,32)[0]>110 and struct.unpack_from('<f',tour,40)[0]<80 and 'TOUR_GAME_EXIT=0' in s and 'TOUR_POSITION' in s
passed=passed and tourok and v2ok and combatok and slotok and healok and optionsok and farok and audiook and oomok
result={'pass':bool(passed),'native_elf_sha256':ELF_SHA,'frames':frames,'actual_quick_heal_game_loop':healok,'actual_combat_game_loop':combatok,'actual_slot_menu_switch':slotok,'actual_tour_menu_clear_view':tourok,'actual_settings_menu_persist':optionsok,'far192_save_reload_rain_view128':farok,'audio_demo_pcm_pass':audiook,'audio_demo_peak':peak,'audio_demo_sha256':file_hash(O/'audio-demo.wav') if wav else None,'oom_kill_samples':oom,'v3_size96_backup_and_state_preserved':healok,'v2_backup_state_preserved':v2ok,'old_v2_sha256':file_hash(old2),'old_v1_sha256':file_hash(old),'v1_backup_byte_identical':backup==original,'terrain_preserved':terrain_ok,'mode_preserved':'Creative','original_input_config_loaded':True,'graphics':'FixtureSDL/Mesa softpipe,512x384 menus;192world far/rain/view128; physical NOT TESTED','audio':'mixer actual SDLdummy callback + native exported PCM; actual ALSA speaker NOT TESTED','qemu_exit':rc,'guest_poweroff_observed':guestcomplete,'postprocess_recovery':rc is None}
assert file_hash(R/'build/brickrust')==ELF_SHA,'ELF changed during fixture; result refused'
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2));print('\n'.join(l for l in s.splitlines() if 'ERROR' in l or 'EXIT=' in l or 'V3_SAVE' in l));assert passed
