"""Private installed skins in unchanged BrickRust0.8 ARM64; not a fidelity PASS."""
from pathlib import Path
import base64,gzip,json,re,stat,subprocess,sys
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-fidelity-2026-12-05/arm64-held-light-v09';O.mkdir(exist_ok=True)
# Refuse changing tested public release or importing any user save/account.
release=json.loads((R/'reports/package.json').read_text());elfsha=file_hash(R/'build/brickrust')
frames=['empty','block','torch','tools','third','dark','torchlight','lamplight','furnacelight','place-torch','place-lamp','remove-torch','woodpick','stonepick','axe']
shell='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/bedrockskin.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\n/runner --kernel49 30 /brickrust --pack-self-test /tmp/alex/bedrock.brpack\necho PACK_TEST_EXIT=$?\n'
for n in frames:
 prefix='LD_PRELOAD=/fixture-keys.so BRICKRUST_FIXTURE_KEYS=attack ' if n=='tools' or n=='remove-torch' else 'LD_PRELOAD=/object-keys.so BRICK_OBJECT_KEYS=use ' if n.startswith('place-') else ''
 count=6 if n=='remove-torch' else 1
 limit=120 if n=='remove-torch' else 60
 shell+=f'{prefix}/runner --kernel49 {limit} /guard /brickrust --windowed --frames {count} --no-help --fixture-held-v09 {n} --data-dir /tmp/alex --capture /tmp/{n}.ppm\necho EXIT_{n}=$?\necho FRAME_BEGIN_{n}; /bin/busybox gzip -c /tmp/{n}.ppm | /bin/busybox base64; echo FRAME_END_{n}\n'
shell+='/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --fixture-menu inventory --data-dir /tmp/migrate5\necho MIGRATE5_EXIT=$?\necho OLD5_BEGIN; /bin/busybox gzip -c /tmp/migrate5/world.v5-backup.bin | /bin/busybox base64; echo OLD5_END\necho NEW6_BEGIN; /bin/busybox gzip -c /tmp/migrate5/world.bin | /bin/busybox base64; echo NEW6_END\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/private-v09-held-light-test.cpio.gz'
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys']:c.put(n,DIR)
 for skin in ['Alex','Steve']:
  base='tmp/'+skin.lower();c.put(base,DIR);c.put(base+'/skins',DIR);c.put(base+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode());c.add(base+'/skins/Bedrock'+skin+'.brskin',O.parent/'compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'));c.add(base+'/bedrock.brpack',O.parent/'pack/bedrock.brpack')
 c.put('tmp/migrate5',DIR);c.add('tmp/migrate5/world.bin',O.parent/'reference-v5.bin')
 c.add('fixture-keys.so',R/'build/fixture-keys.so');c.add('object-keys.so',R/'build/object_keys.so')
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
 c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
 for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
 c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
with (O/'serial.log').open('wb') as log:
 try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=600);rc=p.returncode
 except subprocess.TimeoutExpired:rc=124
s=(O/'serial.log').read_text(errors='replace');decoded=[]
for n in frames:
 m=re.search('FRAME_BEGIN_'+n+r'\r?\n([\s\S]*?)FRAME_END_'+n,s)
 if not m:continue
 data=gzip.decompress(base64.b64decode(m[1]));(O/(n+'.ppm')).write_bytes(data);Image.open(O/(n+'.ppm')).save(O/(n+'.png'));decoded.append(n)
def savepart(n):
 m=re.search(n+r'_BEGIN\r?\n([\s\S]*?)'+n+'_END',s);return gzip.decompress(base64.b64decode(m[1]))if m else None
old5=savepart('OLD5');new6=savepart('NEW6');source5=(O.parent/'reference-v5.bin').read_bytes();migrateok=old5==source5 and new6 is not None and new6[12:-28]==source5[12:-8] and new6[8:12]==bytes([6,0,0,0]) and new6[-28:-20]==b'BRKAIR01'
oom=re.findall(r'oom_kill (\d+)',s);ok=rc==0 and oom==['0','0'] and decoded==frames and all('EXIT_'+n+'=0' in s for n in frames) and 'SKIN_CURRENT BedrockAlex' in s
from PIL import ImageStat
lightmean={n:ImageStat.Stat(Image.open(O/(n+'.png')).convert('L').crop((100,220,390,330))).mean[0] for n in ['dark','torchlight','lamplight','furnacelight','remove-torch']}
lightingok=all(lightmean[n]>lightmean['dark']*1.10 for n in ['torchlight','lamplight','furnacelight']) and lightmean['remove-torch']<lightmean['torchlight']*0.9
placeok='id=20 remaining=' in s and 'id=10 remaining=' in s
removeok='id=0 collected=20' in s
j={'private_pack_sha256':file_hash(R/'private/bedrock-fidelity-2026-12-05/pack/bedrock.brpack'),'light_patch_luminance':lightmean,'placed_torch_lamp_furnace_brighter':lightingok,'actual_B_place_torch_lamp':placeok,'actual_X_remove_torch':removeok,'actual_v5_backup_to_v6_exact_state':migrateok,'loader_render_smoke_pass':migrateok and ok and 'PACK_TEST_EXIT=0' in s,'native_elf_sha256':elfsha,'original_asset_outputs':'PRIVATE, excluded from release','pixel_exact_conversion':'See audit.json; rendering equivalence NOT TESTED','unchanged_release_binary':False,'frames':decoded,'qemu_exit':rc,'oom_kill_samples':oom,'geometry_animation_water_Bedrock_parity':'Imported geometry; native animation subset; full Bedrock parity NOT TESTED','physical_TG4040':'NOT TESTED'};(O/'result.json').write_text(json.dumps(j,indent=2),encoding='utf-8');print(json.dumps(j,indent=2));assert lightingok and placeok and removeok and migrateok and ok and 'PACK_TEST_EXIT=0' in s
