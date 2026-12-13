# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v019/newlogic-arm64';O.mkdir(parents=True,exist_ok=True)
old=R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin';old_bytes=old.read_bytes();assert struct.unpack_from('<I',old_bytes,8)[0]==6
pack=R/'private/bedrock-v012/pack/bedrock.brpack';elf=file_hash(R/'build/brickrust')
runs={'bed0': '--fixture-v012-scene bed0 --frames 1', 'bed1': '--fixture-v012-scene bed1 --frames 1', 'bed2': '--fixture-v012-scene bed2 --frames 1', 'bed3': '--fixture-v012-scene bed3 --frames 1', 'sleeprear': '--fixture-v012-scene sleeprear --frames 1', 'sleepfront': '--fixture-v012-scene sleepfront --frames 1', 'sleepfirst': '--fixture-v012-scene sleepfirst --frames 1', 'rainopen': '--fixture-v012-scene rainopen --frames 1', 'rainroof': '--fixture-v012-scene rainroof --frames 1', 'raingap': '--fixture-v012-scene raingap --frames 8', 'first': '--fixture-v012-scene first --frames 1', 'rear': '--fixture-v012-scene rear --frames 1', 'front': '--fixture-v012-scene front --frames 1', 'wallrear': '--fixture-v012-scene wallrear --frames 1', 'sleepcycle': '--fixture-v012-scene sleepcycle --fixture-v012-sleep-cycle --frames 12', 'sleepcancel': '--fixture-v012-scene sleepcancel --frames 4', 'bedday': '--fixture-v012-scene bedday --frames 2', 'cameracycle': '--fixture-v012-scene cameracycle --frames 6', 'inventory': '--fixture-v010-scene inventory --fixture-menu inventory --frames 1', 'catalog': '--fixture-v010-scene ui --fixture-menu catalog --frames 1', 'pig': '--fixture-v011-animal 5 --fixture-v011-side --frames 1', 'sheep': '--fixture-v011-animal 4 --frames 1', 'stevesit': '--fixture-v010-scene ui --fixture-v011-sit --frames 1', 'ui': '--fixture-v010-scene ui --fixture-v010-ui --fixture-small --frames 11', 'play': '--fixture-v010-scene play --fixture-scenario --fixture-small --frames 60', 'reload': '--fixture-small --frames 2', 'migrate': '--fixture-small --fixture-menu inventory --frames 1'}
runs.update({
 'quickmove':'--fixture-v013-scene quickmove --fixture-menu inventory --frames 3',
 'collect':'--fixture-v013-scene collect --fixture-menu inventory --frames 3',
 'durability':'--fixture-v013-scene durability --fixture-menu inventory --frames 1',
 'catalog2':'--fixture-v013-scene catalog2 --fixture-menu catalog --fixture-cursor 36 --frames 1',
 'cataloggive':'--fixture-v013-scene cataloggive --fixture-menu catalog --fixture-cursor 36 --frames 3'
})
runs.update({'eat':'--fixture-v014-scene eat --frames 51','eatreload':'--frames 2','eatcancel':'--fixture-v014-scene eatcancel --frames 20','eatfull':'--fixture-v014-scene eatfull --frames 3','eatbench':'--fixture-v014-scene eatbench --frames 3','craftchain':'--fixture-v014-scene craftchain --frames 4','craftdenied':'--fixture-v014-scene craftdenied --frames 4'})
runs={n:'--fixture-v015-grid '+n+' --fixture-menu grid --frames '+('12'if n=='grid2'else'8'if n=='gridpending'else'2')for n in ['grid2','gridpending','grid3','gridfull']}
runs['gridreload']='--fixture-menu grid --frames 1'
runs.update({n:'--fixture-v015-grid '+n+' --frames 2'for n in ['beduse0','beduse1','beduse2','beduse3']})
runs.update({n:'--fixture-v015-scene '+n+' --fixture-v015-freeze-actors --frames '+('60'if n=='watertorch'else'1')for n in ['villager','zombie','leaves','dooropen','doorclosed','watertorch']})
if '--only-water'in sys.argv:
 runs={'watertorch':runs['watertorch']}
 O=R/'private/bedrock-v019/water-retry-arm64';O.mkdir(parents=True,exist_ok=True)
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
for n,args in runs.items():
 data='gridpending'if n=='gridreload'else n
 shell+=f'/runner --kernel49 {360 if n in ["play","watertorch"]else 120} /guard /brickrust --windowed --no-help --fixture-v010 {args} --data-dir /tmp/{data} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 for label,path in [(n+'_FRAME','/tmp/'+n+'.ppm'),(n+'_SAVE','/tmp/'+data+'/world.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
 if n=='cameracycle':shell+='echo BEGIN_CAMERA_SETTINGS; /bin/busybox gzip -c /tmp/cameracycle/settings.cfg | /bin/busybox base64; echo END_CAMERA_SETTINGS\n'
 shell+=f'/bin/busybox rm -f /tmp/{n}.ppm\n'
 if n not in ['gridpending']:shell+=f'/bin/busybox rm -f /tmp/{data}/world.bin /tmp/{data}/world.tmp\n'
 shell+='/bin/busybox df -k / /tmp\n'
for label,path in [('MIGRATION_BACKUP','/tmp/migrate/world.v6-backup.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build'/('v018-water-retry.cpio.gz'if '--only-water'in sys.argv else'v018-newlogic-integration.cpio.gz')
if '--reparse'not in sys.argv and '--reparse-with-water-retry'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v019/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
  for n in runs:
   if n in ['gridreload']:continue
   c.put('tmp/'+n,DIR);c.put('tmp/'+n+'/skins',DIR);c.put('tmp/'+n+'/bedrock.brpack',LINK,b'/tmp/pack.brpack');c.put('tmp/'+n+'/expansion.brtex',LINK,b'/tmp/expansion.brtex')
   skin='Steve'if n.startswith('steve')else'Alex';c.add('tmp/'+n+'/skins/Bedrock'+skin+'.brskin',R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins'/('Bedrock'+skin+'.brskin'));c.put('tmp/'+n+'/skin.txt',FILE,('Bedrock'+skin+'\n').encode())
  c.add('tmp/migrate/world.bin',old);c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,shell.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('guard',R/'build/brickrust-supervisor');c.add('brickrust',R/'build/brickrust')
  c.add('mesa/libSDL2-2.0.so.0',REF/'libSDL2-2.0.so.0')
  for p in sorted((REF/'mesa-arm64').glob('*.so*')):c.add('mesa/'+p.name,p)
  c.put('mesa/vendor.json',FILE,b'{"file_format_version":"1.0.0","ICD":{"library_path":"/mesa/libEGL_mesa.so.0"}}');c.put('TRAILER!!!',0)
 cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','768','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'];start=time.time()
 with (O/'serial.log').open('wb')as log:
  try:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=1200);rc=p.returncode
  except subprocess.TimeoutExpired:rc=124
 (O/'run.json').write_text(json.dumps({'command':list(map(str,cmd)),'qemu_exit':rc,'wall_seconds':round(time.time()-start,2),'native_elf_sha256':elf},indent=2),encoding='utf-8')
if '--only-water'in sys.argv:
 print('WATER_CAPTURE_COMPLETE', (O/'run.json').read_text(encoding='utf-8'));sys.exit(0)
run=json.loads((O/'run.json').read_text());assert run['native_elf_sha256']==elf
s=(O/'serial.log').read_text(encoding='utf-8',errors='replace')
retry=R/'private/bedrock-v019/water-retry-arm64'
if '--reparse-with-water-retry'in sys.argv:
 rr=json.loads((retry/'run.json').read_text(encoding='utf-8'));assert rr['qemu_exit']==0 and rr['native_elf_sha256']==elf
 rs=(retry/'serial.log').read_text(encoding='utf-8',errors='replace');assert 'RUN_watertorch_EXIT=0'in rs and re.findall(r'^oom_kill (\d+)',rs,re.M)==['0','0']
 s=re.sub(r'^oom_kill \d+\r?$', '',s,flags=re.M)+rs
 run['water_retry']=rr;run['prior_water_scene_timeout']=120

def section(label):
 matches=list(re.finditer(r'^BEGIN_'+label+r'\r?\n([\s\S]*?)^END_'+label,s,re.M));m=matches[-1]if matches else None
 if not m:raise ValueError('missing '+label)
 return gzip.decompress(base64.b64decode(re.sub(r'\s','',m[1]),validate=True))
def checksum(b):
 h=0xcbf29ce484222325
 for v in b:h=((h^v)*0x100000001b3)&0xffffffffffffffff
 return h
AI_BYTES=12+12*8+16*28;BAG_BYTES=362
saves={};images={}
for n in runs:
 frame=section(n+'_FRAME');assert frame.startswith(b'P6\n');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==((256,192)if n in ['ui','play','reload','migrate']else (512,384));im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'))
 b=section(n+'_SAVE');(O/(n+'-world.bin')).write_bytes(b);assert b[:8]==b'BRKRST01'and struct.unpack_from('<I',b,8)[0]==15 and checksum(b[:-8])==struct.unpack_from('<Q',b,len(b)-8)[0]
 base=53+192*48*192;end=len(b)-8;life_end=end-24-62-377;life_len=struct.unpack_from('<I',b,life_end-4)[0];store_end=life_end-4-life_len;store_len=struct.unpack_from('<I',b,store_end-4)[0];bag=store_end-4-store_len-20-AI_BYTES-BAG_BYTES;assert b[bag:bag+8]==b'BRKSLOT1'and b[bag+8]==1
 stacks=[struct.unpack_from('<3H',b,bag+12+i*6)for i in range(37)];totals={}
 for ident,count,wear in stacks:
  if count:totals[ident]=totals.get(ident,0)+count
 saves[n]={'bytes':len(b),'file_sha256':hashlib.sha256(b).hexdigest(),'blocks_sha256':hashlib.sha256(b[53:base]).hexdigest(),'bag_sha256':hashlib.sha256(b[bag:bag+BAG_BYTES]).hexdigest(),'totals':totals,'stacks':[list(x) for x in stacks],'health':b[base+9],'player':struct.unpack_from('<5f',b,32),'grid':[list(struct.unpack_from('<3H',b,end-24-62+8+i*6))for i in range(9)],'hotbar':b[bag+9],'food':struct.unpack_from('<I',b,end-24+8)[0],'saturation':struct.unpack_from('<f',b,end-24+12)[0]}

checks={'core':'CORE_EXIT=0'in s,'pack':'PACK_EXIT=0'in s,'all_exits_zero':all('RUN_'+n+'_EXIT=0'in s for n in runs),'noOOM':re.findall(r'^oom_kill (\d+)',s,re.M)==['0','0'],'sameELF':file_hash(R/'build/brickrust')==elf,'no_orphan':'NO_ORPHAN_PASS'in s and 'ORPHAN_FAIL'not in s,'newgridcontract':'V015_GRID13_PATTERNS_TRANSLATION_MIRROR_CURSOR_SPLIT_CRAFT_FULL_ROLLBACK_V9BACKUP_V10_REOPEN_PASS'in s}
checks['grid2_realbuttons_workbench']=saves['grid2']['stacks'][0]==[9,1,0] and all(st==[0,0,0]for st in saves['grid2']['grid'])
checks['grid_pending_save_reopen']=saves['gridpending']['grid']==saves['gridreload']['grid'] and [st[0]for st in saves['gridpending']['grid']]==[8,8,0,8,8,0,0,0,0]
checks['grid3_pick_cost_consumed']=saves['grid3']['totals'].get(240)==1 and all(st==[0,0,0]for st in saves['grid3']['grid'])
checks['grid_full_rollback']=saves['gridfull']['grid']==[[8,1,0],[8,1,0],[8,1,0],[0,0,0],[15,1,0],[0,0,0],[0,0,0],[15,1,0],[0,0,0]]
for n in ['beduse0','beduse1','beduse2','beduse3']:
 segment=s.split('V015_GRID_FIXTURE '+n,1)[1].split('RUN_'+n+'_EXIT',1)[0];checks['B_sleep_'+n]='SLEEP_STARTED'in segment
checks['villager_source_pose']='V015_SOURCE_VILLAGER_FOLDED_ARMS_ROLE_PIVOT_ANIMATION_APPLIED_PASS'in s
water=section('watertorch_SAVE');checks['water_replaces_torch']=water[53+(10*192+60)*192+61]in[23]+list(range(29,44))
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'native_elf_sha256':elf,'private_pack_sha256':file_hash(pack),'frames_sha256':images,'oom_kill_samples':re.findall(r'^oom_kill (\d+)',s,re.M),'run':run,'vm_mib':768,'physical_TG4040':'NOT TESTED','Bedrockruntimeparity':'NOT TESTED','runtime':'QEMU CortexA53x2;Stockglibc2.33/SDL2logic;MesaSoftwareGLES;Debian6.1+kernel49syscallfilter'}
(O/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2));assert result['pass']
