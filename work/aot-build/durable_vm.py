"""Independent VM control, direct serial files, and restorable qcow2 checkpoints."""
from pathlib import Path
import json,os,socket,subprocess,time

HERE=Path(__file__).resolve().parent
QEMU=Path('E:/casino-99/analysis/tools/qemu-win/qemu-system-aarch64.exe')
QEMU_IMG=QEMU.with_name('qemu-img.exe')
KERNEL=Path('E:/casino-99/analysis/trimui-arm-smoke/debian-arm64-linux')


def atomic_json(path,value):
    path=Path(path);temporary=path.with_suffix(path.suffix+'.tmp')
    temporary.write_text(json.dumps(value,indent=2),encoding='utf-8')
    os.replace(temporary,path)


def qmp(port,command,arguments=None,timeout=15):
    with socket.create_connection(('127.0.0.1',port),timeout=timeout) as connection:
        stream=connection.makefile('rwb',buffering=0);json.loads(stream.readline())
        requests=[{'execute':'qmp_capabilities'},{'execute':command}]
        if arguments is not None:requests[-1]['arguments']=arguments
        for request in requests:
            stream.write((json.dumps(request)+'\r\n').encode())
            while True:
                reply=json.loads(stream.readline())
                if 'error' in reply:raise RuntimeError(reply['error'])
                if 'return' in reply:break
        return reply['return']


def free_port():
    with socket.socket() as listener:
        listener.bind(('127.0.0.1',0));return listener.getsockname()[1]


def launch(prefix,archive,disk,memory=12288,cores=4,restore=None):
    prefix=Path(prefix);port=free_port()
    serial=prefix.with_suffix('.serial.log');diagnostic=prefix.with_suffix('.qemu.log')
    command=[str(QEMU),'-machine','virt,accel=tcg','-cpu','cortex-a53','-m',str(memory),'-smp',str(cores),
        '-nodefaults','-display','none','-monitor','none','-qmp',f'tcp:127.0.0.1:{port},server=on,wait=off',
        '-chardev',f'file,id=console,path={serial.as_posix()},append=on','-serial','chardev:console',
        '-nic','none','-no-reboot','-kernel',str(KERNEL),'-initrd',str(archive),
        '-drive',f'file={Path(disk).as_posix()},format=qcow2,if=none,id=sd',
        '-device','qemu-xhci','-device','usb-storage,drive=sd',
        '-append','console=ttyAMA0 panic=1 rdinit=/init quiet']
    if restore:command+=['-loadvm',restore]
    with diagnostic.open('ab',buffering=0) as output:
        process=subprocess.Popen(command,stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,
            creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
    state={'pid':process.pid,'qmp_port':port,'serial':str(serial),'diagnostic':str(diagnostic),
        'disk':str(disk),'archive':str(archive),'memory_mib':memory,'cores':cores,
        'command':command,'restored_from':restore}
    atomic_json(prefix.with_suffix('.vm.json'),state)
    return process,state


def checkpoint(state,name):
    response=qmp(state['qmp_port'],'human-monitor-command',{'command-line':'savevm '+name},timeout=600)
    snapshots=qmp(state['qmp_port'],'human-monitor-command',{'command-line':'info snapshots'},timeout=30)
    if name not in snapshots:raise RuntimeError('Checkpoint failed: '+str(response)+' '+snapshots)
    status=qmp(state['qmp_port'],'query-status')
    if status['status']=='paused':qmp(state['qmp_port'],'cont')
    return {'name':name,'saved_at_epoch':time.time(),'snapshot_listing':snapshots}


def delete_checkpoint(state,name):
    return qmp(state['qmp_port'],'human-monitor-command',{'command-line':'delvm '+name},timeout=300)
