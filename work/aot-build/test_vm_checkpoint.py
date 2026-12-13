"""Prove save/restore before committing another full Minecraft compilation."""
from pathlib import Path
import gzip,json,re,stat,subprocess,sys,time,traceback
from durable_vm import HERE,QEMU_IMG,launch,qmp,checkpoint,atomic_json
from build_guest import REFERENCE,ANALYSIS
from arm_fixture import Cpio,STOCK_LIBS,STOCK,FILE,DIR,LINK


def main():
    directory=HERE/'checkpoint-fixture';directory.mkdir(exist_ok=True)
    disk=directory/'test.qcow2'
    if disk.exists():raise ValueError('Refusing to overwrite checkpoint test')
    subprocess.run([QEMU_IMG,'create','-f','qcow2',disk,'32M'],check=True,stdout=sys.stdout,stderr=sys.stderr)
    archive=directory/'test.cpio.gz'
    init=b'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
export PATH=/bin LD_LIBRARY_PATH=/usr/lib:/lib
echo CHECKPOINT_GUEST_BOOT
counter=0
while :; do echo CHECKPOINT_TICK=$counter; counter=$((counter+1)); sleep 1; done
'''
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','sleep']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init);c.put('TRAILER!!!',0)
    prefix=directory/'probe'
    process,state=launch(prefix,archive,disk,memory=512,cores=2)
    log=Path(state['serial']);deadline=time.monotonic()+60
    while time.monotonic()<deadline:
        text=log.read_text(errors='replace') if log.exists() else ''
        if 'CHECKPOINT_TICK=3' in text:break
        if process.poll() is not None:raise RuntimeError('Probe VM exited early')
        time.sleep(.5)
    else:raise TimeoutError('Probe VM did not boot')
    saved=checkpoint(state,'probe-saved');print('CHECKPOINT_SAVED',saved,flush=True)
    time.sleep(2)
    before=log.read_text(errors='replace')
    ticks_before=re.findall(r'CHECKPOINT_TICK=(\d+)',before)
    qmp(state['qmp_port'],'quit');process.wait(timeout=20)
    offset=log.stat().st_size
    restored,new_state=launch(prefix,archive,disk,memory=512,cores=2,restore='probe-saved')
    deadline=time.monotonic()+45
    while time.monotonic()<deadline:
        after=log.read_bytes()[offset:].decode(errors='replace')
        ticks_after=re.findall(r'CHECKPOINT_TICK=(\d+)',after)
        if len(ticks_after)>=3:break
        if restored.poll() is not None:raise RuntimeError('Restored VM exited early')
        time.sleep(.5)
    else:raise TimeoutError('Restored VM did not resume')
    qmp(new_state['qmp_port'],'quit');restored.wait(timeout=20)
    text=log.read_text(errors='replace')
    assert text.count('CHECKPOINT_GUEST_BOOT')==1
    assert int(ticks_after[0])<=int(ticks_before[-1]),(ticks_before,ticks_after)
    result={'status':'PASS','environment':'QEMU Cortex-A53 x2, 512 MiB, qcow2, USB storage',
        'boot_count':1,'ticks_before':ticks_before,'ticks_after':ticks_after,'snapshot':saved}
    atomic_json(directory/'result.json',result)
    print('VM_STATE_RESTORE_PASS',flush=True)


if __name__=='__main__':
    try:main()
    except Exception:
        (HERE/'checkpoint-fixture').mkdir(exist_ok=True)
        (HERE/'checkpoint-fixture/failure.txt').write_text(traceback.format_exc())
        raise
