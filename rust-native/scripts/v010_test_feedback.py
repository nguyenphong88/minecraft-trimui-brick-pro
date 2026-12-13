from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
ELF_SHA=file_hash(R/'build/brickrust')
A=Path('E:/casino-99/analysis');O=R/'reports/v010-feedback';O.mkdir(exist_ok=True);old=R/'reports/r01-before-camera-fix/arm64/first-world.bin';assert old.exists()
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
script='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/feedback.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-menu inventory --data-dir /tmp/sand --capture /tmp/sandbag.ppm\necho SAND_BAG_EXIT=$?\necho FRAME_BEGIN_sandbag; /bin/busybox gzip -c /tmp/sandbag.ppm | /bin/busybox base64; echo FRAME_END_sandbag\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --no-help --data-dir /tmp/sand --capture /tmp/sandbar.ppm\necho SAND_BAR_EXIT=$?\necho FRAME_BEGIN_sandbar; /bin/busybox gzip -c /tmp/sandbar.ppm | /bin/busybox base64; echo FRAME_END_sandbar\necho SAND_SAVE_BEGIN; /bin/busybox gzip -c /tmp/sand/world.bin | /bin/busybox base64; echo SAND_SAVE_END\nLD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=tools /runner --kernel49 240 /guard /brickrust --windowed --fixture-small --frames 26 --fixture-menu craft --data-dir /tmp/tools --capture /tmp/tools.ppm\necho TOOLS_EXIT=$?\necho FRAME_BEGIN_tools; /bin/busybox gzip -c /tmp/tools.ppm | /bin/busybox base64; echo FRAME_END_tools\necho TOOLS_SAVE_BEGIN; /bin/busybox gzip -c /tmp/tools/world.bin | /bin/busybox base64; echo TOOLS_SAVE_END\nLD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=attack /runner --kernel49 60 /guard /brickrust --windowed --fixture-small --fixture-creature --frames 2 --no-help --data-dir /tmp/hit --capture /tmp/hit.ppm\necho HIT_EXIT=$?\necho FRAME_BEGIN_hit; /bin/busybox gzip -c /tmp/hit.ppm | /bin/busybox base64; echo FRAME_END_hit\necho HIT_SAVE_BEGIN; /bin/busybox gzip -c /tmp/hit/world.bin | /bin/busybox base64; echo HIT_SAVE_END\nLD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=attack /runner --kernel49 60 /guard /brickrust --windowed --fixture-small --fixture-creature --frames 2 --no-help --data-dir /tmp/defeat --capture /tmp/defeat.ppm\necho DEFEAT_EXIT=$?\necho FRAME_BEGIN_defeat; /bin/busybox gzip -c /tmp/defeat.ppm | /bin/busybox base64; echo FRAME_END_defeat\necho DEFEAT_SAVE_BEGIN; /bin/busybox gzip -c /tmp/defeat/world.bin | /bin/busybox base64; echo DEFEAT_SAVE_END\n/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/feedback-test.cpio.gz'
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys','tmp/legacy','tmp/legacy2','tmp/heal','tmp/far']:c.put(n,DIR)
 c.put('tmp/sand',DIR);c.put('tmp/tools',DIR);c.put('tmp/defeat',DIR);c.put('tmp/sand/world.bin',FILE,sand);c.put('tmp/tools/world.bin',FILE,tools);c.put('tmp/defeat/world.bin',FILE,defeat)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust');c.add('fixture-keys.so',R/'build/fixture-keys.so');c.add('tmp/legacy/world.bin',old);c.add('tmp/legacy2/world.bin',old2);c.put('tmp/heal/world.bin',FILE,heal_source);c.put('tmp/far/settings.cfg',FILE,b'view=8\nvolume=50\nambience=1\nmusic=1\nrain=1\n');c.add('app-input.cfg',R/'package/Apps/BrickRust/input.cfg')
 c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
 for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
 c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
with (O/'serial.log').open('wb') as log:
 try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=420);rc=p.returncode
 except subprocess.TimeoutExpired:rc=124
s=(O/'serial.log').read_text(errors='replace')
def decode_export(v):
 d=base64.b64decode(''.join(v.split()),validate=True);return gzip.decompress(d) if d.startswith(b'\x1f\x8b') else d
def data(a,b):
 m=re.search(re.escape(a)+r'\r?\n([\s\S]*?)'+re.escape(b),s);return decode_export(m[1]) if m else None
frames=['sandbag','sandbar','tools','hit','defeat']
for n in frames:
 d=data('FRAME_BEGIN_'+n,'FRAME_END_'+n);assert d,n
 from PIL import Image
 (O/(n+'.ppm')).write_bytes(d);Image.open(O/(n+'.ppm')).save(O/(n+'.png'))
saved=data('SAND_SAVE_BEGIN','SAND_SAVE_END');ts=data('TOOLS_SAVE_BEGIN','TOOLS_SAVE_END');hit=data('HIT_SAVE_BEGIN','HIT_SAVE_END');dead=data('DEFEAT_SAVE_BEGIN','DEFEAT_SAVE_END')
sandok=saved is not None and saved[52]==4 and struct.unpack_from('<H',saved,base+18)[0]==16
toolsok=ts is not None and struct.unpack_from('<3H',ts,base+42)==(60,140,100) and struct.unpack_from('<H',ts,base+20)[0]==0 and struct.unpack_from('<H',ts,base+34)[0]==0 and struct.unpack_from('<H',ts,base+40)[0]==2 and all('CRAFT_OK recipe='+str(n) in s for n in [0,1,3,4,5])
hitok=hit is not None and hit[base+66]==7 and 'CREATURE_STRIKE HIT' in s
deadok=dead is not None and dead[base+66]==0 and 'CREATURE_STRIKE CREATURE DEFEATED' in s
oom=re.findall(r'oom_kill (\d+)',s)
passed=rc==0 and sandok and toolsok and hitok and deadok and oom==['0','0'] and all(n+'_EXIT=0' in s for n in ['SAND_BAG','SAND_BAR','TOOLS','HIT','DEFEAT'])
result={'pass':passed,'native_elf_sha256':ELF_SHA,'sand16_inventory_hotbar_state':sandok,'actual_menu_wood_sticks_three_tools':toolsok,'actual_survival_hit_hp8_to7':hitok,'actual_creative_defeat':deadok,'frames':frames,'oom_kill_samples':oom,'tools':list(struct.unpack_from('<3H',ts,base+42)) if ts else None,'physical_TG4040':'NOT TESTED','visual_review':'pending final images inspection'}
assert file_hash(R/'build/brickrust')==ELF_SHA,'ELF changed during fixture; result refused'
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2));assert passed
