from pathlib import Path as _StopPath
assert not (_StopPath(__file__).resolve().parents[1]/'work/v044-validation-stop.request').exists(), 'Safe stop requested; do not launch VM'
from pathlib import Path
import gzip,json,stat,subprocess,sys,re
R=Path(__file__).resolve().parents[1];REF=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work');sys.path.insert(0,str(REF/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK,KERNEL,QEMU,file_hash
A=Path('E:/casino-99/analysis');app=R/'package-v044/Apps/BrickRust';cpio=R/'build/v044-launcher-test.cpio.gz'
script='''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox grep oom_kill /proc/vmstat
for n in dirname mkdir mv date uname tr cp chmod; do /bin/busybox ln -s /bin/busybox /bin/$n; done
export PATH=/bin LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib
/bin/sh -n /mnt/SDCARD/Apps/BrickRust/launch.sh
echo LAUNCHER_SYNTAX_EXIT=$?
/runner --kernel49 15 /bin/sh /mnt/SDCARD/Apps/BrickRust/launch.sh --check
echo LAUNCHER_RUN_EXIT=$?
/bin/busybox cat /mnt/SDCARD/Apps/BrickRust/logs/runtime.log
/bin/busybox grep oom_kill /proc/vmstat
poweroff -f
'''
with gzip.open(cpio,'wb',compresslevel=1) as stream:
 c=Cpio(stream);c.add('bin/busybox',A/'tg4040-stock/rootfs/bin/busybox')
 for n in ['sh','poweroff']:c.put('bin/'+n,LINK,b'busybox')
 for n,p in STOCK_LIBS.items():c.add(n,STOCK/p)
 c.add('lib/libcrypt.so.1',A/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
 for n in ['dev','proc','tmp','sys','mnt/SDCARD/Apps/BrickRust/data','mnt/SDCARD/Apps/BrickRust/logs']:c.put(n,DIR)
 c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1));c.add('init',REF/'fixture-init');c.put('test-init',FILE,script.encode());c.add('runner',R/'tools/fixture/fixture-run');c.put('mnt/SDCARD/Apps/BrickRust/launch.sh',FILE,(app/'launch.sh').read_text(encoding='utf-8').replace('0.10.0','0.44.0').encode())
 c.add('mnt/SDCARD/Apps/BrickRust/input.default.cfg',app/'input.default.cfg');c.add('mnt/SDCARD/Apps/BrickRust/bin/brickrust',R/'build/brickrust');c.add('mnt/SDCARD/Apps/BrickRust/bin/brickrust-supervisor',R/'build/brickrust-supervisor');c.put('TRAILER!!!',0)
cmd=[QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','256','-smp','2','-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',cpio,'-append','console=ttyAMA0 panic=1 rdinit=/init quiet']
with (R/'reports/v044-launcher-arm64.log').open('wb') as log:p=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,timeout=45)
text=(R/'reports/v044-launcher-arm64.log').read_text(errors='replace');oom=re.findall(r'oom_kill (\d+)',text);passed=oom==['0','0'] and p.returncode==0 and all(s in text for s in ['LAUNCHER_SYNTAX_EXIT=0','LAUNCHER_RUN_EXIT=0','BRICKRUST_DEPENDENCY_CHECK_EXIT=0'])
(R/'reports/v044-launcher-arm64.json').write_text(json.dumps({'pass':passed,'oom_kill_samples':oom,'native_elf_sha256':file_hash(R/'build/brickrust'),'path':'/mnt/SDCARD/Apps/BrickRust/launch.sh --check','vm_mib':256,'stock_shell_sdl_libc':True,'launch_graphics':'NOT TESTED by this check; separate software GLES fixture','physical_TG4040':'NOT TESTED'},indent=2));print(text[-2000:]);assert passed
