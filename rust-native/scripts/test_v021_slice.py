from pathlib import Path
import gzip,json,stat,subprocess,sys,re
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');archive=R/'build/v021-core-test.cpio.gz'
script="""#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox grep oom_kill /proc/vmstat
/bin/busybox mount -t tmpfs -o size=64m tmpfs /tmp/contracts || { poweroff -f; exit 1; }
/bin/busybox cp /seed/actual-v15.bin /tmp/contracts/
export PATH=/bin LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib HOME=/tmp SDL_AUDIODRIVER=dummy
/runner --kernel49 100 /brickrust --self-test /tmp/contracts --self-test-phase v021
echo V020_EXIT=$?
/bin/busybox grep oom_kill /proc/vmstat
poweroff -f
"""
with gzip.open(archive,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys']:c.put(n,DIR)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.add('brickrust',R/'build/brickrust');c.put('tmp/contracts',DIR);c.add('seed/actual-v8.bin',R/'private/bedrock-v013/inventory-arm64/play-world.bin');c.add('seed/actual-v10.bin',R/'private/bedrock-v015/wide-arm64/play-world.bin');c.add('seed/actual-v9.bin',R/'private/bedrock-v014/logic-arm64/play-world.bin');c.add('seed/actual-v6.bin',R/'private/bedrock-fidelity-2026-12-05/arm64-play-v09/first-world.bin');c.add('seed/actual-v7.bin',R/'private/bedrock-v011/arm64/play-world.bin');c.add('seed/actual-v11.bin',R/'private/bedrock-v016/containers-arm64/furnace-world.bin');c.add('seed/actual-v12.bin',R/'private/bedrock-v017/economy-arm64/sell-world.bin');c.add('seed/actual-v14.bin',R/'private/bedrock-v018/wide-arm64/play-world.bin');c.add('seed/actual-v15.bin',R/'private/bedrock-v019/life-arm64/gallery-world.bin');c.put('TRAILER!!!',0)
with (R/'reports/v021-core-arm64.log').open('wb') as log:
 p=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','256','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=115)
s=(R/'reports/v021-core-arm64.log').read_text(errors='replace');oom=re.findall(r'oom_kill (\d+)',s);passed=oom==['0','0'] and p.returncode==0 and all(v in s for v in ['V021_FRUSTUM_CONSERVATIVE_LEAF_MODERATE_MASK_BOUNDED_PROFILE_PASS','V021_ACTUAL_PROJECTION_FRUSTUM_ROTATION_PITCH_ASPECT_EDGE_CONSERVATIVE_PASS','V020_EXIT=0','V020_WORLD384_SAVE16_ACTUAL_V15_ALL_VOXELS_BYTEBACKUP_TYPED_STATE_FAR_EDIT_FLUID_REINDEX_PASS','V020_DOUBLE_CHEST54_BOTH_HALVES_ATOMIC_TRANSFER_WEAR_LASTSLOT_FULLBAG_TRIPLE_REJECT_SAVE_REOPEN_SPLIT_PASS','V020_CREATIVE_WATER_ABOVE_FLOW_SOURCE_PERSISTS_ADJACENT_FLOW_UPDATES_REOPEN_PASS','V020_HOSTILE_DAY_LIGHT_PLAYER24_BED16_SAFE_SLEEP_NIGHT_TO_MORNING_PASS','V020_MOLANG_FIRSTPERSON_ITEM_ARM_CURVES_FINITE_BLEND_ENDPOINTS_PASS'])
(R/'reports/v021-core-arm64.json').write_text(json.dumps({'pass':passed,'oom_kill_samples':oom,'native_elf_sha256':file_hash(R/'build/brickrust'),'vm_mib':256,'runtime':'StockSDL/glibc2.33 pluskernel49syscallfilter','audio':'dummy only; actual ALSA speaker NOT TESTED','physical_TG4040':'NOT TESTED'},indent=2));print(s[-3500:]);assert passed
