"""Private installed skins in unchanged BrickRust0.8 ARM64; not a fidelity PASS."""
from pathlib import Path
import base64,gzip,json,re,stat,subprocess,sys
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-fidelity-2026-12-05/arm64-skins';O.mkdir(exist_ok=True)
# Refuse changing tested public release or importing any user save/account.
release=json.loads((R/'reports/package.json').read_text());elfsha=file_hash(R/'build/brickrust');assert elfsha==release['native_elf_sha256']
frames=['alex-body','alex-hand','steve-body','steve-hand']
shell='#!/bin/sh\n/bin/busybox mount -t proc proc /proc\n/bin/busybox mount -t devtmpfs devtmpfs /dev\nexport PATH=/bin HOME=/tmp TMPDIR=/tmp BRICKRUST_LOCK=/tmp/bedrockskin.lock\nexport LD_LIBRARY_PATH=/mesa:/usr/trimui/lib:/usr/lib:/lib\nexport SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe\nexport __EGL_VENDOR_LIBRARY_FILENAMES=/mesa/vendor.json LIBGL_DRIVERS_PATH=/mesa SDL_NO_SIGNAL_HANDLERS=1\n/bin/busybox grep oom_kill /proc/vmstat\n'
for n in frames:
 skin=n.split('-')[0];menu='--fixture-menu emotes' if n.endswith('body') else ''
 shell+=f'/runner --kernel49 60 /guard /brickrust --windowed --frames 1 --no-help {menu} --data-dir /tmp/{skin} --capture /tmp/{n}.ppm\necho EXIT_{n}=$?\necho FRAME_BEGIN_{n}; /bin/busybox gzip -c /tmp/{n}.ppm | /bin/busybox base64; echo FRAME_END_{n}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/private-bedrock-skins-test.cpio.gz'
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys']:c.put(n,DIR)
 for skin in ['Alex','Steve']:
  base='tmp/'+skin.lower();c.put(base,DIR);c.put(base+'/skins',DIR);c.put(base+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode());c.add(base+'/skins/Bedrock'+skin+'.brskin',O.parent/'compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'))
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
 c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
 for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
 c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
with (O/'serial.log').open('wb') as log:
 try:p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=300);rc=p.returncode
 except subprocess.TimeoutExpired:rc=124
s=(O/'serial.log').read_text(errors='replace');decoded=[]
for n in frames:
 m=re.search('FRAME_BEGIN_'+n+r'\r?\n([\s\S]*?)FRAME_END_'+n,s)
 if not m:continue
 data=gzip.decompress(base64.b64decode(m[1]));(O/(n+'.ppm')).write_bytes(data);Image.open(O/(n+'.ppm')).save(O/(n+'.png'));decoded.append(n)
oom=re.findall(r'oom_kill (\d+)',s);ok=rc==0 and oom==['0','0'] and decoded==frames and all('EXIT_'+n+'=0' in s for n in frames) and all('SKIN_CURRENT Bedrock'+n in s for n in ['Steve','Alex'])
j={'loader_render_smoke_pass':ok,'native_elf_sha256':elfsha,'original_asset_outputs':'PRIVATE, excluded from release','pixel_exact_conversion':'See audit.json; rendering equivalence NOT TESTED','unchanged_release_binary':True,'frames':decoded,'qemu_exit':rc,'oom_kill_samples':oom,'geometry_animation_water_Bedrock_parity':'NOT TESTED; current rig known not equivalent','physical_TG4040':'NOT TESTED'};(O/'result.json').write_text(json.dumps(j,indent=2),encoding='utf-8');print(json.dumps(j,indent=2));assert ok
