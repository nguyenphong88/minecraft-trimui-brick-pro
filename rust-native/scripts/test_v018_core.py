from pathlib import Path
import gzip,json,stat,subprocess,sys,re
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');archive=R/'build/v018-core-test.cpio.gz'
script='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox grep oom_kill /proc/vmstat
/bin/busybox mount -t tmpfs -o size=128m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
/bin/busybox cp /seed/actual-v6.bin /seed/actual-v7.bin /seed/actual-v8.bin /seed/actual-v9.bin /seed/actual-v10.bin /seed/actual-v11.bin /seed/actual-v12.bin /tmp/contracts/
export PATH=/bin LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib HOME=/tmp SDL_AUDIODRIVER=dummy
/runner --kernel49 60 /brickrust --self-test /tmp/contracts --self-test-phase expansion
echo EXPANSION_EXIT=$?
for item in /tmp/contracts/*; do /bin/busybox rm -rf "$item"; done
/bin/busybox cp /seed/actual-v6.bin /seed/actual-v7.bin /seed/actual-v8.bin /seed/actual-v9.bin /seed/actual-v10.bin /seed/actual-v11.bin /seed/actual-v12.bin /tmp/contracts/
/runner --kernel49 60 /brickrust --self-test /tmp/contracts --self-test-phase legacy
echo CORE_EXIT=$?
/runner --kernel49 15 /brickrust --input-self-test
echo INPUT_EXIT=$?
/runner --kernel49 15 /brickrust --audio-self-test
echo AUDIO_EXIT=$?
/bin/busybox grep oom_kill /proc/vmstat
poweroff -f
'''
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys']:c.put(n,DIR)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('brickrust',R/'build/brickrust');c.put('tmp/contracts',DIR);c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v6.bin',R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin');c.add('seed/actual-v11.bin',R/'private/bedrock-v016/containers-arm64/furnace-world.bin');c.add('seed/actual-v12.bin',R/'private/bedrock-v017/economy-arm64/sell-world.bin');c.put('TRAILER!!!',0)
with (R/'reports/v018-core-arm64.log').open('wb') as log:
 p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','256','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=105)
s=(R/'reports/v018-core-arm64.log').read_text(errors='replace');oom=re.findall(r'oom_kill (\d+)',s);passed=oom==['0','0'] and p.returncode==0 and all(v in s for v in ['V018_PLACE13_BAG_COST_JOBINDEX_PASS','V018_FURNACE3_CONTAINER_UI_QUICKMOVE_COOK_SAVE_REOPEN_COLLECT_PASS','V018_FURNACE_GLASS_BRICK_COOKED_PORK200TICKS_PASS','V018_PARTIAL_WORK_COOLDOWN_REOPEN_DUPLICATE_CLAIM_REJECT_DAY_RESET_PASS','EXPANSION_EXIT=0','V018_REAL_VILLAGER_WALK_TO_OWN_JOB_EXCLUSIVE_CLAIM_RAIN_NO_REMOTE_RESTOCK_PASS','V018_JOB_LIMIT_PLACEMENT_ROLLBACK_FOOD7_PROFILES_PASS','V018_EXPANSION13BLOCK24ITEM_TYPED_STACK_SAVE_REOPEN_PASS','V018_WORLD_DOOR_PAIR4FACING_HINGE_TOGGLE_SAVE13_REOPEN_V12BACKUP_PASS','V018_DOOR_FOUNDATION32STATES_4FACING_OUTERHINGES_ORDER_INDEPENDENT_OPEN_GAP_CODEC_PASS','V017_REAL_MOB_TICK_CHASE_FACING_PEER_COLLISION_PASS','V017_ACTUAL_V11_BYTEBACKUP_CHEST_FURNACE_BAG_ACTORS_PRESERVED_PASS','V017_BOUNDED_NAV96_WALL_DETOUR_CLOSED_WALL_NO_TELEPORT_PASS','V018_PROFESSIONS3_JOB_CLAIM_BED_REQUIRED_WORK_RESUPPLY_COOLDOWN_TWICE_LOCK_LOSS_CODEC_TRADE_ROLLBACK_SAVE_REOPEN_PASS','V016_WORLD_POSITION_CHEST27_LEGACY_OVERFLOW_FURNACE_BURN_SAVE_REOPEN_OUTPUT_TRANSACTION_V10BACKUP_V11_PASS','V016_FOUNDATION_CHEST27_LEGACY_OVERFLOW_12000_TRANSFER_WEAR_CODEC_FURNACE200_1600_BLOCKED_FUEL_REOPEN_PASS','V015_GRID13_PATTERNS_TRANSLATION_MIRROR_CURSOR_SPLIT_CRAFT_FULL_ROLLBACK_V9BACKUP_V10_REOPEN_PASS','V015_WATER_WASH_TORCH_PLANTS_NOITEMLOSS_OPEN_DOOR_PANEL_COLLISION_LEAF_OCCLUSION_HEAD_WRAP_SAVE_PASS','V014_CRAFT_LOG_PLANK_BENCH_PICK_COST_READY_DOOR_TWO_HALVES_REOPEN_BED_BLOCK_CANCEL_MORNING_PASS','V014_EAT_HOLD_CANCEL_SWITCH_FULL_NO_DIRECT_HEAL_EXHAUST_REGEN_STARVE_CODEC_V8BACKUP_V9_REOPEN_PASS','V013_QUICKMOVE_PARTIAL_FULL_CURSOR_COLLECT_WEAR_8192_CONSERVATION_SAVE_REOPEN_CATALOG_ALL37_PASS','BRICKRUST_TYPED_REGISTRY_ALL_IDS_NAMESPACE_STACK_INVALID_WEAR_SAVE_REOPEN_PASS','BRICKRUST_HELD_SELECTED_ITEM_EMPTY_HAND_CONTEXT_TOOL_NO_AUTO_AXE_PASS','BRICKRUST_WATER_SOURCE_LEVEL_FALL_RETRACT_REGENERATE_SAVE_REOPEN_PASS','BRICKRUST_OXYGEN_DROWN_RECOVER_TIMER_SAVE_REOPEN_PASS','BRICKRUST_V09_WOOL_BED3PLANKS_DOOR3_ANIMAL_LOOT_SAVE_PASS','CORE_EXIT=0','BRICKRUST_DPAD_CARDINAL_EMOTE_MAPPING_PASS','BRICKRUST_OBJECTS_FULLBAG_LINKED_ROLLBACK_INVALID_PRESERVED_V4_BACKUP_PASS','BRICKRUST_OBJECTS_CHEST_FURNACE_TIMED_RELOAD_DOOR_BED_GROWTH_PASS','BRICKRUST_SKIN_RGBA_SLIM_CRC_FALLBACK_ATOMIC_SELECTION_PASS','BRICKRUST_SPECIES7_CODEC_VILLAGER_PROTECTION_TRADE_TRANSACTION_PASS','BRICKRUST_TOUR_CLEAR_VIEW_SAFE_PEAK_PASS','BRICKRUST_SETTINGS_ATOMIC_ROUNDTRIP_INVALID_PRESERVED_PASS','BRICKRUST_COLORED_FACE_ATLAS_128K_CUTOUT_PASS','BRICKRUST_WORLD192_LEGACY96_BACKUP_ALL_VOXELS_FAR_EDIT_REOPEN_PASS','BRICKRUST_PLAYER_ACTOR_COLLISION_ESCAPE_NIGHT_CHASE_PASS','BRICKRUST_ACTOR_TEN_MINUTE_SIMULATION_BOUNDARY_SAVE_PASS','BRICKRUST_ACTOR_LIMIT_RAY_OCCLUSION_COMBAT_LOOT_CODEC_PASS','BRICKRUST_WORLD_SLOTS_SAVE_SWITCH_RESTORE_INVALID_POINTER_PASS','BRICKRUST_HERBAL_HEAL_NO_WASTED_MATERIALS_PASS','BRICKRUST_V2_BACKUP_V3_ACTOR_PERSISTENCE_PASS','INPUT_EXIT=0','AUDIO_EXIT=0','BRICKRUST_COLLECT_CRAFT_BENCH_TOOLS_DURABILITY_PLACE_TRANSACTION_HEALTH_PASS','BRICKRUST_V1_BACKUP_MIGRATION_V2_METADATA_PASS','BRICKRUST_AUDIO_MIX8_SATURATION_MUTE_CALLBACK_SHUTDOWN_PASS'])
(R/'reports/v018-core-arm64.json').write_text(json.dumps({'pass':passed,'oom_kill_samples':oom,'native_elf_sha256':file_hash(R/'build/brickrust'),'vm_mib':256,'runtime':'StockSDL/glibc2.33 pluskernel49syscallfilter','audio':'dummy only; actual ALSA speaker NOT TESTED','physical_TG4040':'NOT TESTED'},indent=2));print(s[-3500:]);assert passed
