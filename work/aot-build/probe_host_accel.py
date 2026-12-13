"""Bounded read-only WHPX availability probe. No OS installation or configuration.

The paused x86 VM uses a zero-filled test ROM, no disks or network. It is not a
Trimui runtime test and is never shipped in the SD package.
"""
from pathlib import Path
import hashlib,json,os,socket,subprocess,time
from durable_vm import qmp,free_port

HERE=Path(__file__).resolve().parent/'host-accel-probe'


def main():
    HERE.mkdir(exist_ok=True)
    rom=HERE/'empty-test-rom.bin';rom.write_bytes(bytes(65536))
    executable=HERE/'qemu-system-x86_64.exe'
    env=dict(os.environ);env['PATH']='E:/casino-99/analysis/tools/qemu-win;'+env.get('PATH','')
    port=free_port();log=HERE/'whpx.log'
    command=[str(executable),'-machine','q35','-accel','whpx','-m','128','-smp','1','-S',
        '-bios',str(rom),'-nodefaults','-display','none','-monitor','none','-serial','none','-nic','none',
        '-qmp',f'tcp:127.0.0.1:{port},server=on,wait=off']
    status=None
    with log.open('wb') as output:
        process=subprocess.Popen(command,stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,
            env=env,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
        try:
            for _ in range(30):
                if process.poll() is not None:break
                try:status=qmp(port,'query-status',timeout=.2)
                except (OSError,ValueError,RuntimeError):time.sleep(.1)
                else:qmp(port,'quit');break
            try:process.wait(timeout=5)
            except subprocess.TimeoutExpired:process.kill();process.wait()
        finally:
            if process.poll() is None:process.kill();process.wait()
    record={'whpx_available':status is not None,'status':status,'exit':process.returncode,'command':command,
        'binary_sha256':hashlib.sha256(executable.read_bytes()).hexdigest(),
        'origin':'QEMU10.2.0 Stefan Weil 20251224; pinned installer SHA512 f37d9ee8...f01ec16c',
        'system_configuration_changed':False,'target_device_test':False,'log':log.read_text(errors='replace')}
    (HERE/'result.json').write_text(json.dumps(record,indent=2))
    print(json.dumps({'whpx_available':record['whpx_available'],'exit':record['exit'],'log':record['log'][:1500]}))


if __name__=='__main__':main()
