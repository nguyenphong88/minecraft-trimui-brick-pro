from pathlib import Path as _StopPath
assert not (_StopPath(__file__).resolve().parents[1]/'work/v044-validation-stop.request').exists(), 'Safe stop requested; do not launch VM'
from pathlib import Path
import gzip,json,stat,subprocess,sys,re
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');archive=R/'build/v044-gates-test.cpio.gz'
script="""#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox grep oom_kill /proc/vmstat
/bin/busybox mount -t tmpfs -o size=270m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
export PATH=/bin LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib HOME=/tmp SDL_AUDIODRIVER=dummy
/runner --kernel49 175 /brickrust --test-gates /tmp/contracts
echo GATE_EXIT=$?
/bin/busybox grep oom_kill /proc/vmstat
poweroff -f
"""
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys']:c.put(n,DIR)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('brickrust',R/'build/brickrust');c.put('tmp/contracts',DIR);c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v6.bin',R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin');c.add('seed/actual-v11.bin',R/'private/bedrock-v016/containers-arm64/furnace-world.bin');c.add('seed/actual-v12.bin',R/'private/bedrock-v017/economy-arm64/sell-world.bin');c.add('seed/actual-v14.bin',R/'private/bedrock-v018/wide-arm64/play-world.bin');c.add('seed/actual-v15.bin',R/'private/bedrock-v019/life-arm64/gallery-world.bin');c.add('seed/actual-v16.bin',R/'private/bedrock-v021/mainloop-arm64/reload-world.bin');c.add('seed/actual-v17.bin',R/'private/bedrock-v022/production-arm64/eatraw-world.bin');c.add('seed/actual-v18.bin',R/'private/bedrock-v023/mainloop-arm64/reload-world.bin');c.add('seed/actual-v19.bin',R/'private/bedrock-v024/mainloop-arm64/reload-world.bin');c.add('seed/actual-v20.bin',R/'private/bedrock-v025/session-arm64/fresh-world.bin');c.add('seed/actual-v21.bin',R/'private/bedrock-v026/session-arm64/fresh-world.bin');c.add('seed/actual-v22.bin',R/'private/bedrock-v027/session-arm64/fresh-world.bin');c.add('seed/actual-v23.bin',R/'private/bedrock-v028/districts-arm64/travel-world.bin');c.add('seed/actual-v24.bin',R/'private/bedrock-v030/upgrade-arm64/reopen-world.bin');c.add('seed/actual-v25.bin',R/'private/bedrock-v031/meadow-arm64/reopen-world.bin');c.add('seed/actual-v26.bin',R/'private/bedrock-v032/roads-arm64/reopen-world.bin');c.add('seed/actual-v27.bin',R/'private/bedrock-v033/roads-arm64/reopen-world.bin');c.put('TRAILER!!!',0)
with (R/'reports/v044-gates-arm64.log').open('wb') as log:
 p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','640','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=310)
s=(R/'reports/v044-gates-arm64.log').read_text(errors='replace');oom=re.findall(r'oom_kill (\d+)',s)
checks={'nether':'V044_NETHERITE_SMITHING_ANCHOR_CAMPFIRE_CROSSBOW_TRIDENT_MACE_TOTEM_LOOTING_SILK_FORTUNE_SAVE38_PASS' in s,'transport':'V043_GRAVITY_FIRE_RAILS_POWERED_DETECTOR_MINECART_BOAT_FISHING_SAVE37_PASS' in s,'automation':'V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS' in s,'art_pack':'V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS' in s,'redstone':'V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS' in s,'alchemy':'V040_BREWING_STAND_4POTIONS_SPEED_REGEN_FIRERES_STRENGTH_SAVE34_PASS' in s,'enchant':'V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS' in s,'forge':'V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS' in s,'pets':'V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS' in s,'greenway':'V037_GREENWAY_FOUR_STARTS_202_TOGGLES_NO_SYNC_GATED_REOPEN_PASS' in s,'layout':'V037_NAV_46_51_HOTBAR_CHEST_PASS' in s,'pair':'V036_PAIR_8X_NEGATIVE_ROUNDTRIP_COLLISION_RELOAD_NO_OVERWRITE_PASS'in s,'battle':'V036_ARROW_CREST_MELEE_2_PHASES_DODGE_SAVE_DEFEAT_ONCE_PASS'in s,'gates':'V035_FOUR_GRIDS_INVENTORY_REOPEN_ISOLATION_PASS'in s,'ready':'GATES_FRAMES_BOTH_AXES_TIMING_OBSTRUCTION_12_EYES_CHIMES_PASS'in s,'reopen':s.count('GATES_SAVE_REOPEN_RETURN ')==3,'exit':'GATE_EXIT=0'in s,'oom':oom==['0','0'],'clean':not any(t in s for t in ['panicked','No space','BRICKRUST_ERROR','LOW_MEMORY_STOP'])}
out={'pass':p.returncode==0 and all(checks.values()),'checks':checks,'oom_kill_samples':oom,'native_elf_sha256':file_hash(R/'build/brickrust'),'vm_mib':640,'runtime':'CortexA53 ARM64,Stockglibc2.33,kernel49syscallfilter; synthetic worlds only','storage':'Fixture tmpfs; actual SD latency NOT TESTED','physical_TG4040':'NOT TESTED'};(R/'reports/v044-gates-arm64.json').write_text(json.dumps(out,indent=2));print(s[-2600:]);print(json.dumps(out));assert out['pass']
