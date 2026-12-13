from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
ELF_SHA=file_hash(R/'build/brickrust')
A=Path('E:/casino-99/analysis');O=R/'reports/v019-objects';O.mkdir(exist_ok=True);old=R/'reports/r01-before-camera-fix/arm64/first-world.bin';assert old.exists()
old2=R/'reports/v020-before-v03/arm64/first-world.bin';assert struct.unpack_from('<I',old2.read_bytes(),8)[0]==2

# A real v3 save with wounded survival player and six leaves. Runtime must consume just three.
heal_source=bytearray((R/'reports/v040-before-v05/arm64/first-world.bin').read_bytes());hb=53+96*48*96
assert struct.unpack_from('<I',heal_source,8)[0]==3
heal_source[hb+8]=0;heal_source[hb+9]=8;struct.pack_into('<H',heal_source,hb+10+6*2,6)
h=0xcbf29ce484222325
for v in heal_source[:-8]:h=((h^v)*0x100000001b3)&0xffffffffffffffff
struct.pack_into('<Q',heal_source,len(heal_source)-8,h)


source=bytearray((R/'reports/v050-before-v06/arm64/first-world.bin').read_bytes());base=53+192*48*192
assert struct.unpack_from('<3I',source,20)==(192,48,192)
def update(data):
 h=0xcbf29ce484222325
 for v in data[:-8]:h=((h^v)*0x100000001b3)&0xffffffffffffffff
 struct.pack_into('<Q',data,len(data)-8,h);return data
sand=bytearray(source);sand[52]=4;sand[base+8]=0;struct.pack_into('<H',sand,base+18,16);update(sand)
tools=bytearray(sand);struct.pack_into('<16H',tools,base+10,*([0]*16));struct.pack_into('<H',tools,base+20,4);struct.pack_into('<H',tools,base+34,6);struct.pack_into('<3H',tools,base+42,0,0,0)
px,py,pz=struct.unpack_from('<3f',tools,32);bench=(int(py)*192+int(pz))*192+int(px)+2;tools[53+bench]=9;update(tools)
defeat=bytearray(source);defeat[base+8]=1;update(defeat)

legacy3=(R/'reports/v060-before-v07/arm64/first-world.bin').read_bytes();assert struct.unpack_from('<I',legacy3,8)[0]==3
trade_source=bytearray(legacy3);trade_source[base+8]=0;struct.pack_into('<16H',trade_source,base+10,*([0]*16));struct.pack_into('<H',trade_source,base+14,8);update(trade_source)
script='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/objects.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-object gallery --no-help --data-dir /tmp/gallery --capture /tmp/gallery.ppm\necho GALLERY_EXIT=$?\necho FRAME_BEGIN_gallery; /bin/busybox gzip -c /tmp/gallery.ppm | /bin/busybox base64; echo FRAME_END_gallery\nLD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=chest /runner --kernel49 180 /guard /brickrust --windowed --fixture-small --frames 14 --fixture-object chest --no-help --data-dir /tmp/chest --capture /tmp/chest.ppm\necho CHEST_EXIT=$?\necho FRAME_BEGIN_chest; /bin/busybox gzip -c /tmp/chest.ppm | /bin/busybox base64; echo FRAME_END_chest\necho CHEST_SAVE_BEGIN; /bin/busybox gzip -c /tmp/chest/world.bin | /bin/busybox base64; echo CHEST_SAVE_END\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 1 --fixture-menu chest --data-dir /tmp/chest\necho CHEST_RELOAD_EXIT=$?\necho CHEST_RELOAD_BEGIN; /bin/busybox gzip -c /tmp/chest/world.bin | /bin/busybox base64; echo CHEST_RELOAD_END\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 4 --fixture-object furnace --no-help --data-dir /tmp/furnace\necho SMELT_EXIT=$?\nLD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=furnace /runner --kernel49 80 /guard /brickrust --windowed --frames 5 --fixture-menu furnace --data-dir /tmp/furnace --capture /tmp/furnace.ppm\necho FURNACE_EXIT=$?\necho FRAME_BEGIN_furnace; /bin/busybox gzip -c /tmp/furnace.ppm | /bin/busybox base64; echo FRAME_END_furnace\necho FURNACE_SAVE_BEGIN; /bin/busybox gzip -c /tmp/furnace/world.bin | /bin/busybox base64; echo FURNACE_SAVE_END\nLD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=use /runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 2 --fixture-object door --no-help --data-dir /tmp/door --capture /tmp/door.ppm\necho DOOR_EXIT=$?\necho FRAME_BEGIN_door; /bin/busybox gzip -c /tmp/door.ppm | /bin/busybox base64; echo FRAME_END_door\necho DOOR_SAVE_BEGIN; /bin/busybox gzip -c /tmp/door/world.bin | /bin/busybox base64; echo DOOR_SAVE_END\n/runner --kernel49 120 /guard /brickrust --windowed --fixture-small --frames 12 --fixture-v010 --fixture-v012-scene sleepcycle --fixture-v012-sleep-cycle --no-help --data-dir /tmp/bed --capture /tmp/bed.ppm\necho BED_EXIT=$?\necho FRAME_BEGIN_bed; /bin/busybox gzip -c /tmp/bed.ppm | /bin/busybox base64; echo FRAME_END_bed\necho BED_SAVE_BEGIN; /bin/busybox gzip -c /tmp/bed/world.bin | /bin/busybox base64; echo BED_SAVE_END\nLD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=hat /runner --kernel49 80 /guard /brickrust --windowed --frames 5 --no-help --data-dir /tmp/hat --capture /tmp/hat.ppm\necho HAT_EXIT=$?\necho FRAME_BEGIN_hat; /bin/busybox gzip -c /tmp/hat.ppm | /bin/busybox base64; echo FRAME_END_hat\necho HAT_SAVE_BEGIN; /bin/busybox gzip -c /tmp/hat/world.bin | /bin/busybox base64; echo HAT_SAVE_END\nLD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=analog /runner --kernel49 80 /guard /brickrust --windowed --fixture-small --frames 5 --no-help --data-dir /tmp/analog\necho ANALOG_EXIT=$?\necho ANALOG_SAVE_BEGIN; /bin/busybox gzip -c /tmp/analog/world.bin | /bin/busybox base64; echo ANALOG_SAVE_END\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 1 --fixture-menu inventory --data-dir /tmp/legacy4\necho MIGRATE4_EXIT=$?\necho V4_BACKUP_BEGIN; /bin/busybox gzip -c /tmp/legacy4/world.v4-backup.bin | /bin/busybox base64; echo V4_BACKUP_END\necho V5_SAVE_BEGIN; /bin/busybox gzip -c /tmp/legacy4/world.bin | /bin/busybox base64; echo V5_SAVE_END\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-menu chest --data-dir /tmp/chest --capture /tmp/chest-full.ppm\necho CHEST_FULL_EXIT=$?\necho FRAME_BEGIN_chest-full; /bin/busybox gzip -c /tmp/chest-full.ppm | /bin/busybox base64; echo FRAME_END_chest-full\n/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v019-objects-test.cpio.gz'
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys','tmp/legacy','tmp/legacy2','tmp/heal','tmp/far']:c.put(n,DIR)
 c.put('tmp/sand',DIR);c.put('tmp/tools',DIR);c.put('tmp/defeat',DIR);c.put('tmp/sand/world.bin',FILE,sand);c.put('tmp/tools/world.bin',FILE,tools);c.put('tmp/defeat/world.bin',FILE,defeat)
 c.put('tmp/trade',DIR);c.put('tmp/legacy3',DIR);c.put('tmp/trade/world.bin',FILE,trade_source);c.put('tmp/legacy3/world.bin',FILE,legacy3);c.put('tmp/skin',DIR);c.put('tmp/skin/skins',DIR);c.put('tmp/skin/skins/bad.brskin',FILE,b'invalidskin');
 c.put('tmp/custom',DIR);c.put('tmp/custom/skins',DIR);c.put('tmp/custom/skin.txt',FILE,b'UserTest\n');c.add('tmp/custom/skins/UserTest.brskin',R/'research/appearance/test-host-01/slim.brskin')
 c.add('object-keys.so',R/'build/object_keys.so')
 c.put('tmp/legacy4',DIR);c.add('tmp/legacy4/world.bin',R/'reports/v070-before-v08/arm64/first-world.bin')
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust');c.add('fixture-keys.so',R/'build/fixture-keys.so');c.add('tmp/legacy/world.bin',old);c.add('tmp/legacy2/world.bin',old2);c.put('tmp/heal/world.bin',FILE,heal_source);c.put('tmp/far/settings.cfg',FILE,b'view=8\nvolume=50\nambience=1\nmusic=1\nrain=1\n');c.add('app-input.cfg',R/'package/Apps/BrickRust/input.cfg')
 c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
 for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
 c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
with (O/'serial.log').open('wb') as log:
 try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=600);rc=p.returncode
 except subprocess.TimeoutExpired:rc=124
s=(O/'serial.log').read_text(errors='replace')
def data(a,b):
 m=re.search(re.escape(a)+r'\r?\n([\s\S]*?)'+re.escape(b),s);return gzip.decompress(base64.b64decode(m[1]))if m else None
frames=['gallery','chest','furnace','door','bed','hat','chest-full']
for n in frames:
 d=data('FRAME_BEGIN_'+n,'FRAME_END_'+n)
 if d:
  from PIL import Image
  (O/(n+'.ppm')).write_bytes(d);Image.open(O/(n+'.ppm')).save(O/(n+'.png'))
def save(n):return data(n+'_SAVE_BEGIN',n+'_SAVE_END')
def obj(d):
 b=53+192*48*192;off=b+64+481+32;count=struct.unpack_from('<H',d,off)[0];return [d[off+2+i*96:off+2+(i+1)*96]for i in range(count)]
b=53+192*48*192;c=save('CHEST');cr=data('CHEST_RELOAD_BEGIN','CHEST_RELOAD_END');f=save('FURNACE');door=save('DOOR');bed=save('BED');hat=save('HAT');analog=save('ANALOG')
chestok=c is not None and cr is not None and struct.unpack_from('<H',c,b+18)[0]==15 and struct.unpack_from('<H',obj(c)[0],40)[0]==1 and c[b:-8]==cr[b:-8]
furnaceok=f is not None and struct.unpack_from('<H',f,b+32)[0]==1 and struct.unpack_from('<H',obj(f)[0],18)[0]==0
pos=lambda x,y,z:53+(y*192+z)*192+x
doorok=door is not None and door[pos(48,15,59)]==25 and door[pos(48,16,59)]==28 and obj(door)[0][7]==1
bedok=bed is not None and struct.unpack_from('<f',bed,b+48)[0]<100 and struct.unpack_from('<3f',bed,b+52)!=struct.unpack_from('<3f',c,b+52) and 'SLEEP_FINISHED'in s
hatok=hat is not None and 'EMOTE_STARTED 2' in s and abs(struct.unpack_from('<f',hat,32)[0]-48.5)<0.001 and abs(struct.unpack_from('<f',hat,40)[0]-60.5)<0.001 and abs(struct.unpack_from('<f',hat,48)[0]+0.15)<0.001
analogok=analog is not None and struct.unpack_from('<f',analog,32)[0]>48.6
oom=re.findall(r'oom_kill (\d+)',s);exits=['GALLERY','CHEST','CHEST_RELOAD','SMELT','FURNACE','DOOR','BED','HAT','ANALOG','MIGRATE4','CHEST_FULL'];old4=(R/'reports/v070-before-v08/arm64/first-world.bin').read_bytes();backup4=data('V4_BACKUP_BEGIN','V4_BACKUP_END');v5=data('V5_SAVE_BEGIN','V5_SAVE_END');migok=backup4==old4 and v5 is not None and struct.unpack_from('<I',v5,8)[0]==15 and v5[12:b+64+481]==old4[12:b+64+481] and v5[b+64+481:b+64+481+34]==bytes(34) and v5[-553:-545]==b'BRKAIR01'
passed=migok and rc==0 and all(n+'_EXIT=0'in s for n in exits) and chestok and furnaceok and doorok and bedok and hatok and analogok and oom==['0','0']
j={'pass':bool(passed),'native_elf_sha256':ELF_SHA,'actual_v4_to_v11_bytebackup_state_preserved':migok,'actual_chest_sand_put_take_save_reload':chestok,'actual_furnace_smelting_collect':furnaceok,'actual_door_twohalves_open':doorok,'actual_bed_sleep_spawn':bedok,'actual_virtual_Dpad_emote_no_move':hatok,'actual_leftanalog_move':analogok,'frames':frames,'oom_kill_samples':oom,'qemu_exit':rc,'physical_TG4040':'NOT TESTED'};assert file_hash(R/'build/brickrust')==ELF_SHA,'ELF changed during fixture; result refused'
(O/'result.json').write_text(json.dumps(j,indent=2));print(json.dumps(j,indent=2));print('\n'.join(l for l in s.splitlines()if l.startswith(('ERROR','EMOTE_','JOYSTICK_'))and len(l)<300));assert passed
