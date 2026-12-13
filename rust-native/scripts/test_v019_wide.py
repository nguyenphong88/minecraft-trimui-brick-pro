# Foundation regression of candidate ELF using unchanged v012 scenes. Not a new full parity release.
# Bounded same-ELF ARM64 fixture; no user world/account inputs.
from pathlib import Path
import base64,gzip,hashlib,json,re,stat,struct,subprocess,sys,time
from PIL import Image
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');O=R/'private/bedrock-v019/wide-arm64';O.mkdir(parents=True,exist_ok=True)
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
 data='play'if n=='reload'else 'eat'if n=='eatreload'else n
 shell+=f'/runner --kernel49 {360 if n in ["play","watertorch"]else 120} /guard /brickrust --windowed --no-help --fixture-v010 {args} --data-dir /tmp/{data} --capture /tmp/{n}.ppm\necho RUN_{n}_EXIT=$?\n'
 for label,path in [(n+'_FRAME','/tmp/'+n+'.ppm'),(n+'_SAVE','/tmp/'+data+'/world.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
 if n=='cameracycle':shell+='echo BEGIN_CAMERA_SETTINGS; /bin/busybox gzip -c /tmp/cameracycle/settings.cfg | /bin/busybox base64; echo END_CAMERA_SETTINGS\n'
 shell+=f'/bin/busybox rm -f /tmp/{n}.ppm\n'
 if n not in ['play','migrate','eat']:shell+=f'/bin/busybox rm -f /tmp/{data}/world.bin /tmp/{data}/world.tmp\n'
 shell+='/bin/busybox df -k / /tmp\n'
for label,path in [('MIGRATION_BACKUP','/tmp/migrate/world.v6-backup.bin')]:shell+=f'echo BEGIN_{label}; /bin/busybox gzip -c {path} | /bin/busybox base64; echo END_{label}\n'
shell+='/bin/busybox grep oom_kill /proc/vmstat\npoweroff -f\n'
archive=R/'build/v019-wide-integration.cpio.gz'
if '--reparse'not in sys.argv:
 with gzip.open(archive,'wb',compresslevel=1)as stream:
  c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
  for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
  for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
  c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
  for n in ['dev','proc','tmp','sys','tmp/contracts']:c.put(n,DIR)
  c.add('seed/actual-v6.bin',old);c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('tmp/pack.brpack',pack);c.add('tmp/expansion.brtex',R/'private/bedrock-v019/expansion/expansion.brtex');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin')
  for n in runs:
   if n in ['reload','eatreload']:continue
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
 frame=section(n+'_FRAME');assert frame.startswith(b'P6\n');p=O/(n+'.ppm');p.write_bytes(frame);im=Image.open(p);assert im.size==((256,192)if n in ['ui','play','reload','migrate']else (512,384));im.save(O/(n+'.png'));images[n]=file_hash(O/(n+'.png'))
 b=section(n+'_SAVE');(O/(n+'-world.bin')).write_bytes(b);assert b[:8]==b'BRKRST01'and struct.unpack_from('<I',b,8)[0]==15 and checksum(b[:-8])==struct.unpack_from('<Q',b,len(b)-8)[0]
 base=53+192*48*192;end=len(b)-8;life_end=end-24-62-377;life_len=struct.unpack_from('<I',b,life_end-4)[0];store_end=life_end-4-life_len;store_len=struct.unpack_from('<I',b,store_end-4)[0];bag=store_end-4-store_len-20-AI_BYTES-BAG_BYTES;assert b[bag:bag+8]==b'BRKSLOT1'and b[bag+8]==1
 stacks=[struct.unpack_from('<3H',b,bag+12+i*6)for i in range(37)];totals={}
 for ident,count,wear in stacks:
  if count:totals[ident]=totals.get(ident,0)+count
 saves[n]={'bytes':len(b),'file_sha256':hashlib.sha256(b).hexdigest(),'blocks_sha256':hashlib.sha256(b[53:base]).hexdigest(),'bag_sha256':hashlib.sha256(b[bag:bag+BAG_BYTES]).hexdigest(),'totals':totals,'stacks':[list(x) for x in stacks],'health':b[base+9],'player':struct.unpack_from('<5f',b,32),'grid':[list(struct.unpack_from('<3H',b,end-24-62+8+i*6))for i in range(9)],'hotbar':b[bag+9],'food':struct.unpack_from('<I',b,end-24+8)[0],'saturation':struct.unpack_from('<f',b,end-24+12)[0]}
a=saves['play'];b=saves['reload'];u=saves['ui'];m=saves['migrate'];base=53+192*48*192
checks={
'all_processes_exit_zero':all('RUN_'+n+'_EXIT=0'in s for n in runs)and all(x in s for x in ['CORE_EXIT=0','INPUT_EXIT=0','AUDIO_EXIT=0','PACK_EXIT=0']),
'no_oom':re.findall(r'^oom_kill (\d+)',s,re.M)==['0','0'],
'new_contracts':all(x in s for x in ['V016_WORLD_POSITION_CHEST27_LEGACY_OVERFLOW_FURNACE_BURN_SAVE_REOPEN_OUTPUT_TRANSACTION_V10BACKUP_V11_PASS','V015_GRID13_PATTERNS_TRANSLATION_MIRROR_CURSOR_SPLIT_CRAFT_FULL_ROLLBACK_V9BACKUP_V10_REOPEN_PASS','V015_WATER_WASH_TORCH_PLANTS_NOITEMLOSS_OPEN_DOOR_PANEL_COLLISION_LEAF_OCCLUSION_HEAD_WRAP_SAVE_PASS','V014_EAT_HOLD_CANCEL_SWITCH_FULL_NO_DIRECT_HEAL_EXHAUST_REGEN_STARVE_CODEC_V8BACKUP_V9_REOPEN_PASS','V014_CRAFT_LOG_PLANK_BENCH_PICK_COST_READY_DOOR_TWO_HALVES_REOPEN_BED_BLOCK_CANCEL_MORNING_PASS','V013_QUICKMOVE_PARTIAL_FULL_CURSOR_COLLECT_WEAR_8192_CONSERVATION_SAVE_REOPEN_CATALOG_ALL37_PASS','BRICKRUST_TYPED_REGISTRY_ALL_IDS_NAMESPACE_STACK_INVALID_WEAR_SAVE_REOPEN_PASS','V012_PLAYER_SLEEP_HORIZONTAL_SOURCE_POSE_PASS','V012_BED_MESH_16X32X9_LEGS4_PILLOW_OUTER_END_4FACING_CHUNK_BOUNDARY_PASS','V012_BED4_FACING_SLEEP_CANCEL_MORNING_SAFE_SAVE_REOPEN_ROOF_RAIN_GAP_SLAB_CAMERA3_WALL_PASS','V012_ACTUAL_V7_BACKUP_BYTE_EXACT_V8_ALL_ITEMS_BLOCKS_REOPEN_PASS','V012_SHELTERED_RAIN_AUDIO_ATTENUATION_PASS','V011_CREATIVE_OWNED_TOTAL_SLOTS_CURSOR_OVERFLOW_EMPTY_CATALOG_PASS','V011_PIG_ROTATED_CUBES_SHEEP_INHERITED_LEGS_FLOOR_HEIGHT_SIT_POSE_PASS','V010_MULTI_STACK_OVER999_PICKUP_SAVE_FLOW10_RAY_SHAPE_PASS','V010_ATLAS_ITEM_REGIONS_EXACT_PLAYER_REGION_UNTOUCHED_PASS','V010_SLOTS36_HOTBAR9_SPLIT_MERGE_CURSOR_TOOL_FULLBAG_ROLLBACK_WATER_BUCKET_WETSLAB_QUEUE_REOPEN_PASS','V010_IRON_SMELT_3INGOTS_CRAFT_BUCKET_SAVE_REOPEN_PASS','V010_CREEPER_FUSE_CANCEL_LOS_EXPLODE_SKELETON_ARROWS_WALL_BLOCK_TIMER_PROJECTILE_REOPEN_CORRUPT_REJECT_PASS','V010_ACTUAL_V6_BYTE_IDENTICAL_BACKUP_ALL_BLOCKS_ITEM_TOTALS_V7_REOPEN_PASS']),
'actual_inventory_input':s.count('V010_UI_ACTION')>=4 and u['stacks'][0]==[4,16,0]and u['stacks'][36]==[0,0,0],
'actual_play_mine_place_move':((a['player'][0]-60.5)**2+(a['player'][2]-65.5)**2)>0.01 and any(int(ed)>=2 and float(mv)>0.1 for ed,mv in re.findall(r'WORLD_SAVED[^\n]*edits=(\d+) movement=([\d.]+)',s)),
'play_save_reopen':a['bag_sha256']==b['bag_sha256']and a['blocks_sha256']==b['blocks_sha256']and a['health']==b['health']and max(abs(x-y)for x,y in zip(a['player'],b['player']))<0.15,
'actual_v6_backup_exact':section('MIGRATION_BACKUP')==old_bytes and section('CORE_V6_BACKUP')==old_bytes,
'migration_blocks_unchanged':m['blocks_sha256']==hashlib.sha256(old_bytes[53:base]).hexdigest(),
'supervisor_no_orphan':all(x in s for x in ['DUPLICATE_EXIT=73','TERM_EXIT=143','NO_ORPHAN_PASS'])and 'ORPHAN_FAIL'not in s,
'all_captures':list(images)==list(runs),
'actual_v7_byte_identical_backup':section('CORE_V7_BACKUP')==(R/'private/bedrock-v011/arm64/play-world.bin').read_bytes(),
'actual_B_sleep_wake_cycle':'SLEEP_STARTED'in s and 'SLEEP_FINISHED'in s and 90<=struct.unpack_from('<f',section('sleepcycle_SAVE'),base+48)[0]<91,
'actual_B_cancel_keeps_night':'SLEEP_CANCELLED'in s and struct.unpack_from('<f',section('sleepcancel_SAVE'),base+48)[0]>300,
'actual_B_day_only_sets_spawn':140<struct.unpack_from('<f',section('bedday_SAVE'),base+48)[0]<160,
'actual_camera_combo_persisted':s.count('CAMERA_MODE_CHANGED')==2 and b'front_camera=1' in section('CAMERA_SETTINGS') and b'third_person=1'in section('CAMERA_SETTINGS')}
from PIL import ImageStat
def rain_pixels(name):
 im=Image.open(O/(name+'.png')).convert('RGB');return sum(b>r*1.3 and g>r*1.05 and b>50 for r,g,b in im.crop((70,240,430,315)).get_flattened_data())
rain={name:rain_pixels(name)for name in ['rainopen','rainroof','raingap']}
checks['render_rain_covered_floor_clear_open_and_gap_wet']=rain['rainopen']>0 and rain['rainroof']==0 and rain['raingap']>0

checks['quickmove_button_save']=saves['quickmove']['totals'].get(4)==124 and saves['quickmove']['stacks'][0]==[0,0,0] and saves['quickmove']['stacks'][9]==[4,64,0] and saves['quickmove']['stacks'][10]==[4,60,0]
checks['collect_button_save']=saves['collect']['totals'].get(4)==72 and saves['collect']['stacks'][36]==[4,64,0] and saves['collect']['stacks'][9]==[4,8,0]
checks['catalog_page2_give_axe']=saves['cataloggive']['stacks'][0]==[242,1,100]
checks['damaged_tools_wear_retained']=saves['durability']['stacks'][1]==[240,1,17] and saves['durability']['stacks'][2]==[240,1,59] and saves['durability']['stacks'][3]==[241,1,1]
checks['eat_held_one_item_food_not_direct_heal']=saves['eat']['stacks'][0]==[30,2,0] and saves['eat']['food']==17 and abs(saves['eat']['saturation']-1.8)<0.00001 and saves['eat']['health']==10
checks['eat_save_reopen']=saves['eat']['bag_sha256']==saves['eatreload']['bag_sha256'] and saves['eatreload']['food']==17
checks['eat_cancel_no_consumption']=saves['eatcancel']['stacks'][0]==[30,3,0] and saves['eatcancel']['food']==14
checks['eat_full_no_consumption']=saves['eatfull']['stacks'][0]==[30,3,0] and saves['eatfull']['food']==20
checks['bench_before_food']=saves['eatbench']['stacks'][0]==[30,3,0] and 'WORKBENCH_OPENED'in s
checks['craft_chain_source_counts']=saves['craftchain']['totals'].get(5,0)==0 and saves['craftchain']['totals'].get(8)==10 and saves['craftchain']['totals'].get(15)==4
checks['craft_full_rollback']=saves['craftdenied']['stacks'][0]==[5,2,0] and saves['craftdenied']['totals'].get(8,0)==0
result={'pass':run['qemu_exit']==0 and all(checks.values()),'checks':checks,'rain_pixels':rain,'native_elf_sha256':elf,'private_pack_sha256':file_hash(pack),'run':run,'vm_mib':768,'cpu':'QEMU TCG CortexA53x2','logic':'StockSDL2 2.30.8/glibc2.33 plus >=291 ENOSYS filter','graphics':'fixture upstreamSDL2/Mesa softpipe GLES2','kernel':'Debian6.1; Stock4.9 NOT TESTED','run_hwm_kib_and_ms':re.findall(r'GAME_FIXTURE_EXIT=(\d+) HWM_KIB=(\d+) WALL_MS=(\d+)',s),'oom_kill_samples':re.findall(r'^oom_kill (\d+)',s,re.M),'frames_sha256':images,'saves':saves,'physical_TG4040':'NOT TESTED','actual_Bedrock_runtime_parity':'NOT TESTED'}
(O/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps({k:v for k,v in result.items()if k!='saves'},indent=2));assert result['pass']