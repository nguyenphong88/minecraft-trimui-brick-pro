from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
ELF_SHA=file_hash(R/'build/brickrust')
A=Path('E:/casino-99/analysis');O=R/'reports/v010-appearance';O.mkdir(exist_ok=True);old=R/'reports/r01-before-camera-fix/arm64/first-world.bin';assert old.exists()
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
script='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/appearance.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\nLD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=skin /runner --kernel49 60 /guard /brickrust --windowed --frames 2 --fixture-menu skins --data-dir /tmp/skin --capture /tmp/skin.ppm\necho SKIN_SELECT_EXIT=$?\necho SKIN_SETTING_BEGIN; /bin/busybox cat /tmp/skin/skin.txt; echo SKIN_SETTING_END\necho FRAME_BEGIN_skin; /bin/busybox gzip -c /tmp/skin.ppm | /bin/busybox base64; echo FRAME_END_skin\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 1 --no-help --data-dir /tmp/skin --capture /tmp/skin-reload.ppm\necho SKIN_RELOAD_EXIT=$?\necho FRAME_BEGIN_skin-reload; /bin/busybox gzip -c /tmp/skin-reload.ppm | /bin/busybox base64; echo FRAME_END_skin-reload\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-gallery --frames 2 --no-help --data-dir /tmp/gallery --capture /tmp/gallery.ppm\necho GALLERY_EXIT=$?\necho FRAME_BEGIN_gallery; /bin/busybox gzip -c /tmp/gallery.ppm | /bin/busybox base64; echo FRAME_END_gallery\necho GALLERY_SAVE_BEGIN; /bin/busybox gzip -c /tmp/gallery/world.bin | /bin/busybox base64; echo GALLERY_SAVE_END\nLD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=trade /runner --kernel49 80 /guard /brickrust --windowed --fixture-small --fixture-trader --frames 3 --no-help --data-dir /tmp/trade --capture /tmp/trade.ppm\necho TRADE_EXIT=$?\necho FRAME_BEGIN_trade; /bin/busybox gzip -c /tmp/trade.ppm | /bin/busybox base64; echo FRAME_END_trade\necho TRADE_SAVE_BEGIN; /bin/busybox gzip -c /tmp/trade/world.bin | /bin/busybox base64; echo TRADE_SAVE_END\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 1 --no-help --data-dir /tmp/trade\necho TRADE_RELOAD_EXIT=$?\necho TRADE_RELOAD_BEGIN; /bin/busybox gzip -c /tmp/trade/world.bin | /bin/busybox base64; echo TRADE_RELOAD_END\n/runner --kernel49 60 /guard /brickrust --windowed --fixture-small --frames 1 --fixture-menu skins --data-dir /tmp/legacy3\necho V3_MIGRATION_EXIT=$?\necho V3_BACKUP_BEGIN; /bin/busybox gzip -c /tmp/legacy3/world.v3-backup.bin | /bin/busybox base64; echo V3_BACKUP_END\necho V4_SAVE_BEGIN; /bin/busybox gzip -c /tmp/legacy3/world.bin | /bin/busybox base64; echo V4_SAVE_END\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-menu trade --data-dir /tmp/trade --capture /tmp/trade-screen.ppm\necho TRADE_SCREEN_EXIT=$?\necho FRAME_BEGIN_trade-screen; /bin/busybox gzip -c /tmp/trade-screen.ppm | /bin/busybox base64; echo FRAME_END_trade-screen\n/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --no-help --data-dir /tmp/custom --capture /tmp/custom.ppm\necho CUSTOM_SKIN_EXIT=$?\necho FRAME_BEGIN_custom; /bin/busybox gzip -c /tmp/custom.ppm | /bin/busybox base64; echo FRAME_END_custom\n/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/appearance-test.cpio.gz'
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
def data(a,b):
 m=re.search(re.escape(a)+r'\r?\n([\s\S]*?)'+re.escape(b),s);return gzip.decompress(base64.b64decode(m[1]))if m else None
frames=['skin','skin-reload','gallery','trade','trade-screen','custom']
for n in frames:
 d=data('FRAME_BEGIN_'+n,'FRAME_END_'+n);assert d,n
 from PIL import Image
 (O/(n+'.ppm')).write_bytes(d);Image.open(O/(n+'.ppm')).save(O/(n+'.png'))
skinok='SKIN_SELECTED BlueSlim' in s and 'SKIN_CURRENT BlueSlim' in s and 'SKIN_FALLBACK bad skin size' in s and re.search(r'SKIN_SETTING_BEGIN\r?\nBlueSlim\r?\nSKIN_SETTING_END',s)is not None
saved=data('TRADE_SAVE_BEGIN','TRADE_SAVE_END');reloaded=data('TRADE_RELOAD_BEGIN','TRADE_RELOAD_END');gallery=data('GALLERY_SAVE_BEGIN','GALLERY_SAVE_END');migrated=data('V4_SAVE_BEGIN','V4_SAVE_END');backup=data('V3_BACKUP_BEGIN','V3_BACKUP_END')
tradeok=saved is not None and reloaded is not None and struct.unpack_from('<H',saved,base+14)[0]==0 and struct.unpack_from('<H',saved,base+20)[0]==1 and saved[base:base+48]==reloaded[base:base+48] and 'TRADE_SAVED row=0' in s
speciesok=gallery is not None and set(gallery[base+65+i*40]for i in range(gallery[base+64]))=={2,3,4,5,6}
migrationok=migrated is not None and backup==legacy3 and struct.unpack_from('<I',migrated,8)[0]==7 and migrated[12:base+64]==legacy3[12:base+64] and migrated[base+64]==12 and all(migrated[base+65+i*40:base+65+i*40+32]==legacy3[base+65+i*32:base+65+i*32+32]for i in range(legacy3[base+64]))
oom=re.findall(r'oom_kill (\d+)',s);customok='SKIN_CURRENT UserTest' in s and 'CUSTOM_SKIN_EXIT=0' in s
passed=rc==0 and customok and skinok and tradeok and speciesok and migrationok and oom==['0','0'] and all(n+'_EXIT=0' in s for n in ['SKIN_SELECT','SKIN_RELOAD','GALLERY','TRADE','TRADE_RELOAD','V3_MIGRATION'])
result={'pass':passed,'native_elf_sha256':ELF_SHA,'actual_custom_rgba_file_rendered':customok,'actual_skin_select_reload_badfallback':skinok,'actual_villager_trade_save_reopen_noduplicate':tradeok,'gallery_species_2to6':speciesok,'real_v3_backup_unchanged_oldstate_new12actors':migrationok,'frames':frames,'oom_kill_samples':oom,'qemu_exit':rc,'physical_TG4040':'NOT TESTED'};assert file_hash(R/'build/brickrust')==ELF_SHA,'ELF changed during fixture; result refused'
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2));print('\n'.join(l for l in s.splitlines()if l.startswith(('ERROR','SKIN_','TRADE_','V3_'))and len(l)<250));assert passed
