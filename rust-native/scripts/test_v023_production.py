from pathlib import Path as _StopPath
assert not (_StopPath(__file__).resolve().parents[1]/'work/v023-validation-stop.request').exists(), 'Safe stop requested; do not launch VM'
# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v023/production-arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v012/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
snapshots=[0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,32]
runs={n:'--fixture-v022-production '+n+' --fixture-v015-freeze-actors --fixture-small --frames '+('21'if n in ['charcoal','cook','coalblock']else'52'if n in ['eatraw','eatcooked']else'2')+(' --fixture-v016-fast-furnace'if n in ['charcoal','cook','coalblock','fuelquick','cookreload']else'') for n in ['charcoal','cook','coalblock','fuelquick','eatraw','eatcooked','lootsheep','lootchicken','craftarrows','crafttorch','catalog','cookreload','eatreload']}
for n in ['craftarrows','crafttorch']:runs[n]+=' --fixture-menu grid'
runs['catalog']+=' --fixture-menu catalog --fixture-cursor 80'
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
archive=R/'build/v023-production.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v023/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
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
from v023_save import parse
state={n:parse(section(n+'_SAVE'))for n in runs}
def furnace(name):
 b=section(name+'_SAVE');end=len(b)-8-16-24-62-377;end-=4+struct.unpack_from('<I',b,end-4)[0];size=struct.unpack_from('<I',b,end-4)[0];raw=b[end-4-size:end-4];assert raw[:8]==b'BRKSTO01'and raw[27]==17;f=raw[32:];return {'input':struct.unpack_from('<3H',f,8),'fuel':struct.unpack_from('<3H',f,14),'output':struct.unpack_from('<3H',f,20),'burn':struct.unpack_from('<H',f,26)[0]}
fs={n:furnace(n)for n in ['charcoal','cook','coalblock','fuelquick','cookreload']}
checks={'core':'CORE_EXIT=0'in s,'newcore_contract':'V022_GRID7_RECIPES_ATOMIC_FULLBAG_LOOTCAP_RNG_FOODEFFECT_CANCEL_COALBLOCK_SAVE17_ACTUAL16_BYTEBACKUP_PASS'in s,'pack':'PACK_EXIT=0'in s,'all_exit0':all('RUN_'+n+'_EXIT=0'in s for n in runs),'noOOM':re.findall(r'^oom_kill ([0-9]+)',s,re.M)==['0','0'],'no_orphan':'NO_ORPHAN_PASS'in s and'ORPHAN_FAIL'not in s,'sameELF':file_hash(R/'build/brickrust')==elf,'charcoal_distinct_from_coal':fs['charcoal']['output']==(92,1,0),'rawchicken_to_cooked':fs['cook']['output']==(94,1,0)and fs['cook']['input'][1]==3,'coalblock_burn_exceeds1600':fs['coalblock']['burn']>15000 and fs['coalblock']['output']==(96,1,0),'actual_R_quickmove_planksfuel':fs['fuelquick']['fuel'][0]==8 and fs['fuelquick']['fuel'][1]==9 and fs['fuelquick']['burn']>0,'furnace_reopen_preserved':fs['cook']['input']==fs['cookreload']['input']and fs['cook']['output']==fs['cookreload']['output']and 0<fs['cookreload']['burn']<fs['cook']['burn'],'rawchicken_eaten_one_effect30':state['eatraw']['totals'].get(93)==2 and state['eatraw']['food']==12 and 29<state['eatraw']['hunger_effect']<=30,'cookedchicken_food6_noeffect':state['eatcooked']['totals'].get(94)==2 and state['eatcooked']['food']==16 and state['eatcooked']['hunger_effect']==0,'effect_reopen_rng_bag':state['eatreload']['rng']==state['eatraw']['rng']and state['eatreload']['bag_sha256']==state['eatraw']['bag_sha256']and 0<state['eatreload']['hunger_effect']<state['eatraw']['hunger_effect'],'sheep_species_loot':any(d['stack'][0]==95 for d in state['lootsheep']['drops'])and any(d['stack'][0]==29 for d in state['lootsheep']['drops'])and all(d['stack'][0]!=30 for d in state['lootsheep']['drops']),'chicken_species_loot':any(d['stack'][0]==93 for d in state['lootchicken']['drops'])and all(d['stack'][0]!=30 for d in state['lootchicken']['drops']),'actual_R_grid_arrows':state['craftarrows']['totals'].get(36)==4,'actual_R_grid_charcoal_torch':state['crafttorch']['totals'].get(20)==4,'actual_A_catalog_newcharcoal':state['catalog']['totals'].get(92)==64,'no_runtime_error':'panicked'not in s and'BRICKRUST_ERROR'not in s}
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'states':state,'furnaces':fs,'native_elf_sha256':elf,'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill ([0-9]+)',s,re.M),'run':run,'vm_mib':768,'graphics':'Mesa softpipeGLES2 fixture,not StockPowerVR','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(O/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items()if k not in ['states']},indent=2));assert result['pass']
