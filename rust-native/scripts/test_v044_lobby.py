from pathlib import Path as _StopPath
assert not (_StopPath(__file__).resolve().parents[1]/'work/v044-validation-stop.request').exists(), 'Safe stop requested; do not launch VM'
# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v044/lobby-arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v012/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
snapshots=[0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,32]
runs={n:f'--fixture-lobby {n} --frames {steps}' for n,steps in [('home',1),('skins',8),('setup',8),('start',16),('library',6),('continue',3)]}
shell='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C BRICKRUST_LOCK=/tmp/test.lock
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib SDL_AUDIODRIVER=dummy
/bin/busybox mount -t tmpfs -o size=198m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
/bin/busybox grep oom_kill /proc/vmstat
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
 d='start' if n in ('continue','library')else n
 shell+=f'/runner --kernel49 130 /guard /brickrust --windowed --input-config /tmp/default.cfg {args} --data-dir /tmp/{d} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 shell+=f'echo BEGIN_{n}_FRAME; /bin/busybox gzip -c /tmp/{n}.ppm | /bin/busybox base64; echo END_{n}_FRAME\n'
 if n in ['home','setup','skins']:shell+=f'if [ ! -e /tmp/{d}/world.bin ] && [ ! -e /tmp/{d}/world-1-crossroads.bin ]; then echo NO_IMPLICIT_{n}; fi\n'
 if n in ['start','library','continue']:shell+=f'echo HASH_{n} $(/bin/busybox md5sum /tmp/start/world-1-crossroads.bin)\n'
shell+='/bin/busybox cp -r /tmp/start/skins /tmp/contracts/ || { poweroff -f; exit 1; }\n/runner --kernel49 250 /brickrust --test-lobby /tmp/contracts\necho CORE_EXIT=$?\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v044-lobby.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v024/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
  c.put('tmp/mods',DIR);c.add('tmp/mods/Trail.brmod',R/'package-v044/Apps/BrickRust/mods/Trail.brmod')
  for n in runs:
   if n in ['reload','smeltreload']:continue
   c.put('tmp/'+n,DIR);c.put('tmp/'+n+'/skins',DIR)
   if n in ['stag','coast']:
    c.put('tmp/'+n+'/mods',DIR)
    mod=(R/'package-v044/Apps/BrickRust/mods/Trail.brmod').read_bytes().replace(b'COPPER STAG',b'SNOW STAG').replace(b'A85F32',b'CADFF0')
    c.put('tmp/'+n+'/mods/active.brmod',FILE,mod if n=='stag' else b'BRMOD1 invalid')
   if n in ['start','skins']:
    base='tmp/'+n+'/'
    if n=='market':
     base+='resources/'
     c.put(base.rstrip('/'),DIR);c.put(base+'skins',DIR)
    old_data=R/'private/ready-to-copy-v024/Apps/BrickRust/data'
    for file in ['bedrock.brpack','expansion.brtex','skins/BedrockAlex.brskin','skins/BedrockSteve.brskin']:
     c.add(base+file,old_data/file)
  c.add('tmp/default.cfg',R/'package-v044/Apps/BrickRust/input.default.cfg')
  c.add('seed/actual-v15.bin',R/'private/bedrock-v019/life-arm64/gallery-world.bin');c.add('seed/actual-v16.bin',R/'private/bedrock-v021/mainloop-arm64/reload-world.bin');c.add('tmp/migrate/world.bin',old);c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'];start=time.time()
 with (O/'serial.log').open('wb')as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=760);rc=p.returncode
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
images={}
for n in runs:
 frame=section(n+'_FRAME');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==(512,384);im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'))

hashes=dict(re.findall(r'HASH_(\w+) ([0-9a-f]{32})',s))
checks={'two_skins':s.count('BRICKRUST_ART profile=local skins=2 expansion=true')==4 and 'LOBBY_SKIN_APPLIED 1' in s,'start':s.count('LOBBY_PLAY slot=24 creative=true seed=8004040')==2,'seven_styles':'V037_LOBBY_SEVEN_SAVE_REOPEN_SKIN_AND_OVERWRITE_GUARD_PASS'in s and s.count('LOBBY_TEMPLATE_OK ')==7,'capture':len(set(images.values()))>=5,'no_implicit':s.count('NO_IMPLICIT_')==3 and len(hashes)==3 and hashes['start']==hashes['library'],'core':'CORE_EXIT=0'in s,'no_orphan':'NO_ORPHAN_PASS'in s and 'ORPHAN_FAIL'not in s,'noOOM':re.findall(r'^oom_kill ([0-9]+)',s,re.M)==['0','0'],'exits':all('RUN_'+n+'_EXIT=0'in s for n in runs),'no_error':not any(t in s for t in ['BRICKRUST_ERROR','panicked','Out of memory:','No space left']),'same':file_hash(R/'build/brickrust')==elf}
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'states':hashes,'native_elf_sha256':elf,'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill ([0-9]+)',s,re.M),'run':run,'vm_mib':768,'graphics':'Mesa softpipeGLES2 fixture,notStockPowerVR','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items()if k!='states'},indent=2));assert result['pass']
