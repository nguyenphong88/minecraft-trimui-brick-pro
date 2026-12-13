# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v019/migration13-arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v012/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
runs={'migrate13':'--fixture-menu inventory --frames 1'}
shell='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp TMPDIR=/tmp LC_ALL=C BRICKRUST_LOCK=/tmp/test.lock
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib SDL_AUDIODRIVER=dummy
/bin/busybox mount -t tmpfs -o size=128m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
/bin/busybox cp /seed/actual-v6.bin /seed/actual-v7.bin /seed/actual-v8.bin /seed/actual-v9.bin /seed/actual-v10.bin /tmp/contracts/
/bin/busybox grep oom_kill /proc/vmstat
/runner --kernel49 90 /guard /brickrust --self-test /tmp/contracts --self-test-phase expansion
code=$?; echo EXPANSION_EXIT=$code
if [ "$code" -ne 0 ]; then /bin/busybox grep oom_kill /proc/vmstat; poweroff -f; exit 1; fi
for item in /tmp/contracts/*; do /bin/busybox rm -rf "$item"; done
/bin/busybox cp /seed/actual-v6.bin /seed/actual-v7.bin /seed/actual-v8.bin /seed/actual-v9.bin /seed/actual-v10.bin /tmp/contracts/
/runner --kernel49 90 /guard /brickrust --self-test /tmp/contracts --self-test-phase legacy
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
shell+='/runner --kernel49 120 /guard /old13 --windowed --no-help --fixture-v010 --fixture-v018-review doorclosed0 --fixture-v015-freeze-actors --frames 1 --data-dir /tmp/migrate13\necho OLD13_EXIT=$?\necho BEGIN_OLD13; /bin/busybox gzip -c /tmp/migrate13/world.bin | /bin/busybox base64; echo END_OLD13\n'
for n,args in runs.items():
 data=n
 shell+=f'/runner --kernel49 {360 if n=="aiwall"else 120} /guard /brickrust --windowed --no-help --fixture-v010 {args} --data-dir /tmp/{data} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 for label,path in [(n+'_FRAME','/tmp/'+n+'.ppm'),(n+'_SAVE','/tmp/'+data+'/world.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
 if n=='cameracycle':shell+='echo BEGIN_CAMERA_SETTINGS; /bin/busybox gzip -c /tmp/cameracycle/settings.cfg | /bin/busybox base64; echo END_CAMERA_SETTINGS\n'
 shell+=f'/bin/busybox rm -f /tmp/{n}.ppm\n'
 if n not in ['sell']:shell+=f'/bin/busybox rm -f /tmp/{data}/world.bin /tmp/{data}/world.tmp\n'
 shell+='/bin/busybox df -k / /tmp\n'
for label,path in [('MIGRATION_BACKUP','/tmp/migrate13/world.v13-backup.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v019-migration13-integration.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v019/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
  for n in runs:
   if n in ['reload']:continue
   c.put('tmp/'+n,DIR);c.put('tmp/'+n+'/skins',DIR);c.put('tmp/'+n+'/bedrock.brpack',LINK,b'/tmp/pack.brpack');c.put('tmp/'+n+'/expansion.brtex',LINK,b'/tmp/expansion.brtex')
   skin='Steve'if n.startswith('steve')else'Alex';c.add('tmp/'+n+'/skins/Bedrock'+skin+'.brskin',R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'));c.put('tmp/'+n+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode())
  c.add('tmp/migrate/world.bin',old);c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust');c.add('old13',R/'work/v018-door-villager-review-verified/build/brickrust')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'];start=time.time()
 with (O/'serial.log').open('wb')as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=1200);rc=p.returncode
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
AI_BYTES=12+12*8+16*28;BAG_BYTES=362
saves={};images={}
for n in runs:
 frame=section(n+'_FRAME');assert frame.startswith(b'P6\n');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==((256,192)if False else (512,384));im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'))
 b=section(n+'_SAVE');(O/(n+'-world.bin')).write_bytes(b);assert b[:8]==b'BRKRST01'and struct.unpack_from('<I',b,8)[0]==15 and checksum(b[:-8])==struct.unpack_from('<Q',b,len(b)-8)[0]
 base=53+192*48*192;end=len(b)-8;life_end=end-24-62-377;life_len=struct.unpack_from('<I',b,life_end-4)[0];store_end=life_end-4-life_len;store_len=struct.unpack_from('<I',b,store_end-4)[0];bag=store_end-4-store_len-20-AI_BYTES-BAG_BYTES;assert b[bag:bag+8]==b'BRKSLOT1'and b[bag+8]==1
 stacks=[struct.unpack_from('<3H',b,bag+12+i*6)for i in range(37)];totals={}
 for ident,count,wear in stacks:
  if count:totals[ident]=totals.get(ident,0)+count
 saves[n]={'bytes':len(b),'file_sha256':hashlib.sha256(b).hexdigest(),'blocks_sha256':hashlib.sha256(b[53:base]).hexdigest(),'bag_sha256':hashlib.sha256(b[bag:bag+BAG_BYTES]).hexdigest(),'totals':totals,'stacks':[list(x) for x in stacks],'health':b[base+9],'player':struct.unpack_from('<5f',b,32),'grid':[list(struct.unpack_from('<3H',b,end-24-62+8+i*6))for i in range(9)],'hotbar':b[bag+9],'food':struct.unpack_from('<I',b,end-24+8)[0],'saturation':struct.unpack_from('<f',b,end-24+12)[0]}



old13=section('OLD13');new=section('migrate13_SAVE');assert struct.unpack_from('<I',old13,8)[0]==13
# Only the economy codec grew268 bytes; all preceding state and following grid/hunger remain byteexact.
oldstart=len(old13)-8-24-62-109;newstart=len(new)-8-24-62-377
checks={'old13_exit0':'OLD13_EXIT=0'in s,'new_exit0':'RUN_migrate13_EXIT=0'in s,'v13_bytebackup':section('MIGRATION_BACKUP')==old13,'all_pre_economy_bytes_preserved':new[12:newstart-4-struct.unpack_from('<I',new,newstart-4)[0]]==old13[12:oldstart],'grid_hunger_preserved':new[-8-24-62:-8]==old13[-8-24-62:-8],'new_codec':new[newstart:newstart+8]==b'BRKTRD02','sameELF':file_hash(R/'build/brickrust')==elf,'noOOM':re.findall(r'^oom_kill (\d+)',s,re.M)==['0','0'],'no_orphan':'NO_ORPHAN_PASS'in s and 'ORPHAN_FAIL'not in s}
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'native_elf_sha256':elf,'actual_v13_elf_sha256':file_hash(R/'work/v018-door-villager-review-verified/build/brickrust'),'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill (\d+)',s,re.M),'run':run,'physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(O/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2));assert result['pass']
