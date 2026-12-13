from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'reports/pose-v08';O.mkdir(exist_ok=True);old=R/'reports/r01-before-camera-fix/arm64/first-world.bin';assert old.exists()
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
script='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/pose.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --no-help --data-dir /tmp/hand --capture /tmp/hand.ppm\necho HAND_EXIT=$?\necho FRAME_BEGIN_hand; /bin/busybox gzip -c /tmp/hand.ppm | /bin/busybox base64; echo FRAME_END_hand\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-menu emotes --data-dir /tmp/emote --capture /tmp/emote.ppm\necho EMOTE_EXIT=$?\necho FRAME_BEGIN_emote; /bin/busybox gzip -c /tmp/emote.ppm | /bin/busybox base64; echo FRAME_END_emote\n/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/pose-v08-test.cpio.gz'
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys','tmp/legacy','tmp/legacy2','tmp/heal','tmp/far']:c.put(n,DIR)
 c.put('tmp/sand',DIR);c.put('tmp/tools',DIR);c.put('tmp/defeat',DIR);c.put('tmp/sand/world.bin',FILE,sand);c.put('tmp/tools/world.bin',FILE,tools);c.put('tmp/defeat/world.bin',FILE,defeat)
 c.put('tmp/trade',DIR);c.put('tmp/legacy3',DIR);c.put('tmp/trade/world.bin',FILE,trade_source);c.put('tmp/legacy3/world.bin',FILE,legacy3);c.put('tmp/skin',DIR);c.put('tmp/skin/skins',DIR);c.put('tmp/skin/skins/bad.brskin',FILE,b'invalidskin');
 c.put('tmp/custom',DIR);c.put('tmp/custom/skins',DIR);c.put('tmp/custom/skin.txt',FILE,b'UserTest\n');c.add('tmp/custom/skins/UserTest.brskin',R/'research/appearance/test-host-01/slim.brskin')
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust');c.add('fixture-keys.so',R/'build/fixture-keys.so');c.add('tmp/legacy/world.bin',old);c.add('tmp/legacy2/world.bin',old2);c.put('tmp/heal/world.bin',FILE,heal_source);c.put('tmp/far/settings.cfg',FILE,b'view=8\nvolume=50\nambience=1\nmusic=1\nrain=1\n');c.add('app-input.cfg',R/'package/Apps/BrickRust/input.cfg')
 c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
 for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
 c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
with (O/'serial.log').open('wb') as log:
 try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=420);rc=p.returncode
 except subprocess.TimeoutExpired:rc=124
s=(O/'serial.log').read_text(errors='replace')
for n in ['hand','emote']:
 m=re.search('FRAME_BEGIN_'+n+r'\r?\n([\s\S]*?)FRAME_END_'+n,s);assert m,n
 d=gzip.decompress(base64.b64decode(m[1]));from PIL import Image
 (O/(n+'.ppm')).write_bytes(d);Image.open(O/(n+'.ppm')).save(O/(n+'.png'))
oom=re.findall(r'oom_kill (\d+)',s);passed=rc==0 and oom==['0','0'] and 'HAND_EXIT=0' in s and 'EMOTE_EXIT=0' in s
j={'pass':passed,'native_elf_sha256':file_hash(R/'build/brickrust'),'qemu_exit':rc,'frames':['hand','emote'],'oom_kill_samples':oom,'scope':'render2scenes only; notfullreleaseQA','physical':'NOT TESTED'};(O/'result.json').write_text(json.dumps(j,indent=2));print(json.dumps(j,indent=2));assert passed
