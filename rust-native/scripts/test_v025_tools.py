from pathlib import Path as _StopPath
assert not (_StopPath(__file__).resolve().parents[1]/'work/v025-validation-stop.request').exists(), 'Safe stop requested; do not launch VM'
# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v025/tools-arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v012/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
snapshots=[0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,32]
runs={'tool104-first': '--fixture-v023-tools tool104-first --fixture-small --frames 2', 'tool105-first': '--fixture-v023-tools tool105-first --fixture-small --frames 2', 'tool106-first': '--fixture-v023-tools tool106-first --fixture-small --frames 2', 'tool107-first': '--fixture-v023-tools tool107-first --fixture-small --frames 2', 'tool109-first': '--fixture-v023-tools tool109-first --fixture-small --frames 2', 'tool110-first': '--fixture-v023-tools tool110-first --fixture-small --frames 2', 'tool111-first': '--fixture-v023-tools tool111-first --fixture-small --frames 2', 'tool112-first': '--fixture-v023-tools tool112-first --fixture-small --frames 2', 'tool113-first': '--fixture-v023-tools tool113-first --fixture-small --frames 2', 'tool114-first': '--fixture-v023-tools tool114-first --fixture-small --frames 2', 'tool115-first': '--fixture-v023-tools tool115-first --fixture-small --frames 2', 'tool117-first': '--fixture-v023-tools tool117-first --fixture-small --frames 2', 'tool120-first': '--fixture-v023-tools tool120-first --fixture-small --frames 2', 'tool121-first': '--fixture-v023-tools tool121-first --fixture-small --frames 2', 'tool122-first': '--fixture-v023-tools tool122-first --fixture-small --frames 2', 'tool123-first': '--fixture-v023-tools tool123-first --fixture-small --frames 2', 'tool124-first': '--fixture-v023-tools tool124-first --fixture-small --frames 2', 'tool110-front': '--fixture-v023-tools tool110-front --fixture-small --frames 2', 'tool112-rear': '--fixture-v023-tools tool112-rear --fixture-small --frames 2', 'tool121-front': '--fixture-v023-tools tool121-front --fixture-small --frames 2', 'craftiron': '--fixture-v023-tools craftiron --fixture-small --frames 2 --fixture-menu grid --fixture-cursor 9', 'craftgold': '--fixture-v023-tools craftgold --fixture-small --frames 2 --fixture-menu grid --fixture-cursor 9', 'craftdiamond': '--fixture-v023-tools craftdiamond --fixture-small --frames 2 --fixture-menu grid --fixture-cursor 9', 'craftsword': '--fixture-v023-tools craftsword --fixture-small --frames 2 --fixture-menu grid --fixture-cursor 9', 'minepick': '--fixture-v023-tools minepick --fixture-small --frames 22', 'mineaxe': '--fixture-v023-tools mineaxe --fixture-small --frames 22', 'mineshovel': '--fixture-v023-tools mineshovel --fixture-small --frames 22', 'attack': '--fixture-v023-tools attack --fixture-small --frames 22', 'till': '--fixture-v023-tools till --fixture-small --frames 2'}
shell='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C BRICKRUST_LOCK=/tmp/test.lock
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib SDL_AUDIODRIVER=dummy
/bin/busybox mount -t tmpfs -o size=128m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
/bin/busybox cp /seed/actual-v6.bin /seed/actual-v7.bin /seed/actual-v8.bin /seed/actual-v9.bin /seed/actual-v10.bin /tmp/contracts/
/bin/busybox grep oom_kill /proc/vmstat
/bin/busybox cp /seed/actual-v15.bin /seed/actual-v16.bin /tmp/contracts/
/runner --kernel49 100 /guard /brickrust --self-test /tmp/contracts --self-test-phase v022
code=$?; echo CORE_EXIT=$code
if [ "$code" -ne 0 ]; then /bin/busybox df -k / /tmp/contracts; /bin/busybox grep oom_kill /proc/vmstat; poweroff -f; exit 1; fi
echo BEGIN_CORE_V6_BACKUP; /bin/busybox gzip -c /tmp/contracts/actual-v6.v6-backup.bin | /bin/busybox base64; echo END_CORE_V6_BACKUP
echo BEGIN_CORE_V7_BACKUP; /bin/busybox gzip -c /tmp/contracts/actual-v7.v7-backup.bin | /bin/busybox base64; echo END_CORE_V7_BACKUP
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
 data='cook'if n=='cookreload'else'eatraw'if n=='eatreload'else n
 shell+=f'/runner --kernel49 {240} /guard /brickrust --windowed --no-help --fixture-v010 {args} --data-dir /tmp/{data} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 for f in []:shell+=f'echo BEGIN_{n}_f{f}; /bin/busybox gzip -c /tmp/{n}/sequence/f{f}.ppm | /bin/busybox base64; echo END_{n}_f{f}\n'
 for label,path in [(n+'_FRAME','/tmp/'+n+'.ppm'),(n+'_SAVE','/tmp/'+data+('/world-2.bin'if n=='switch'else '/world.bin'))]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
 if n=='cameracycle':shell+='echo BEGIN_CAMERA_SETTINGS; /bin/busybox gzip -c /tmp/cameracycle/settings.cfg | /bin/busybox base64; echo END_CAMERA_SETTINGS\n'
 shell+=f'/bin/busybox rm -f /tmp/{n}.ppm\n'
 if n not in ['trade1','smelt1','travel','cook','eatraw']:shell+=f'/bin/busybox rm -f /tmp/{data}/world.bin /tmp/{data}/world.tmp\n'
 shell+='/bin/busybox df -k / /tmp\n'
for label,path in [('MIGRATION_BACKUP','/tmp/migrate/world.v6-backup.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v025-tools.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v024/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
  for n in runs:
   if n in ['reload','smeltreload']:continue
   c.put('tmp/'+n,DIR);c.put('tmp/'+n+'/skins',DIR);c.put('tmp/'+n+'/bedrock.brpack',LINK,b'/tmp/pack.brpack');c.put('tmp/'+n+'/expansion.brtex',LINK,b'/tmp/expansion.brtex')
   skin='Steve'if n.startswith('steve')else'Alex';c.add('tmp/'+n+'/skins/Bedrock'+skin+'.brskin',R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'));c.put('tmp/'+n+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode())
  c.add('seed/actual-v15.bin',R/'private/bedrock-v019/life-arm64/gallery-world.bin');c.add('seed/actual-v16.bin',R/'private/bedrock-v021/mainloop-arm64/reload-world.bin');c.add('tmp/migrate/world.bin',old);c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'];start=time.time()
 with (O/'serial.log').open('wb')as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=1800);rc=p.returncode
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
 frame=section(n+'_FRAME');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==(256,192);im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'));(O/(n+'-world.bin')).write_bytes(section(n+'_SAVE'))
from v025_save import parse
state={n:parse(section(n+'_SAVE'))for n in runs}
def furnace(name):
 b=section(name+'_SAVE');end=len(b)-8-16-24-62-377;end-=4+struct.unpack_from('<I',b,end-4)[0];size=struct.unpack_from('<I',b,end-4)[0];raw=b[end-4-size:end-4];assert raw[:8]==b'BRKSTO01'and raw[27]==17;f=raw[32:];return {'input':struct.unpack_from('<3H',f,8),'fuel':struct.unpack_from('<3H',f,14),'output':struct.unpack_from('<3H',f,20),'burn':struct.unpack_from('<H',f,26)[0]}
checks={'core':'CORE_EXIT=0'in s,'all_exit0':all('RUN_'+n+'_EXIT=0'in s for n in runs),'noOOM':re.findall(r'^oom_kill ([0-9]+)',s,re.M)==['0','0'],'no_orphan':'NO_ORPHAN_PASS'in s and 'ORPHAN_FAIL'not in s,'sameELF':file_hash(R/'build/brickrust')==elf,'no_runtime_error':'panicked'not in s and 'BRICKRUST_ERROR'not in s}
for n,id in [('craftiron',110),('craftgold',115),('craftdiamond',120),('craftsword',112)]:checks[n+'_actual_R_output']=state[n]['totals'].get(id)==1
for n in ['minepick','mineaxe','mineshovel','attack']:checks[n+'_wear_consumed']=state[n]['stacks'][0][2]<({'minepick':251,'mineaxe':251,'mineshovel':251,'attack':251}[n])
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'states':state,'native_elf_sha256':elf,'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill ([0-9]+)',s,re.M),'run':run,'vm_mib':768,'graphics':'Mesa softpipeGLES2 fixture,not StockPowerVR','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items()if k!='states'},indent=2));assert result['pass']
