"""Stage the private AOT client on a new virtual SD so code pages can be reclaimed.

The assets base disk remains unchanged. This is not a distributable game image.
"""
from pathlib import Path
import argparse,gzip,json,shutil,stat,subprocess
from prepare_sd_fixture import HERE,ROOT,REFERENCE,ANALYSIS,pinned_modules,MODULES
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash

INIT=r'''#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
export PATH=/bin HOME=/tmp LC_ALL=C LD_LIBRARY_PATH=/usr/lib:/lib
for module in MODULE_LIST; do /load-module /modules/$module || { echo SD_MODULE_ERROR; poweroff -f; }; done
attempt=0
while [ ! -b /dev/sda1 ]; do
    attempt=$((attempt+1)); [ "$attempt" -lt 50 ] || { echo SD_DEVICE_MISSING; poweroff -f; }; sleep .1
done
mount -t vfat -o nodev,nosuid,codepage=437,iocharset=utf8 /dev/sda1 /mnt/SDCARD || { echo SD_MOUNT_FAILED; poweroff -f; }
mkdir -p /mnt/SDCARD/minecraft/bin /mnt/SDCARD/minecraft/aot-natives
for file in /source/*; do
    destination=/mnt/SDCARD/minecraft/bin
    case "$file" in *.so) destination=SIDECAR_DESTINATION ;; esac
    cp "$file" "$destination/" || { echo SD_COPY_FAILED; poweroff -f; }
done
if [ -d /icu-source ]; then cp -R /icu-source /mnt/SDCARD/minecraft/icu-data || { echo ICU_COPY_FAILED; poweroff -f; }; fi
sync
sha256sum -c /native-checks.sha
echo NATIVE_DISK_VERIFY_EXIT=$?
umount /mnt/SDCARD
echo NATIVE_DISK_PREPARED
poweroff -f
'''


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--revision',choices=['r2','r3','r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28'],default='r2')
    args=parser.parse_args()
    artifact_dir=HERE/('artifacts-'+args.revision)
    source=artifact_dir/'minecraft-native'
    if not source.exists():raise SystemExit('Full AOT executable not built yet')
    data=source.read_bytes()
    assert data[:6]==b'\x7fELF\x02\x01' and data[18:20]==b'\xb7\x00'
    expected=file_hash(source)
    sources=[source]
    if (artifact_dir/'manifest.json').exists():
        records=json.loads((artifact_dir/'manifest.json').read_text())
        for record in records:
            if record['name']=='minecraft-native':continue
            if record['name']=='libawt_xawt.so':continue # headless build; Stock has no X11
            path=artifact_dir/record['name']
            if not path.name.endswith('.so'):continue
            assert file_hash(path)==record['sha256']
            sources.append(path)
    sidecar_directory='/mnt/SDCARD/minecraft/'+('bin' if args.revision=='r2' else 'aot-natives')
    checks=''.join(file_hash(path)+'  '+('/mnt/SDCARD/minecraft/bin' if path==source else sidecar_directory)+'/'+path.name+'\n' for path in sources)
    icu=json.loads((HERE/'icu-data-provenance.json').read_text()) if args.revision in ['r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28'] else None
    if icu:
        for name,sha in icu['files'].items():
            assert file_hash(HERE/'icu-data'/name)==sha
            checks+=sha+'  /mnt/SDCARD/minecraft/icu-data/'+name+'\n'
    base=json.loads((HERE/'sd-fixture/manifest.json').read_text())
    original=HERE/'sd-fixture'/base['disk']
    assert file_hash(original)==base['sha256']
    disk=HERE/'sd-fixture'/('minecraft-native-'+expected[:12]+'.raw')
    if disk.exists():raise SystemExit('Refusing to overwrite an existing virtual SD: '+disk.name)
    shutil.copyfile(original,disk)
    archive=HERE/('sd-fixture/native-populate-'+args.revision+'.cpio.gz')
    init=INIT.replace('MODULE_LIST',' '.join(MODULES)).replace('SIDECAR_DESTINATION',sidecar_directory)
    with gzip.open(archive,'wb',compresslevel=1) as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','poweroff','mkdir','mount','umount','sleep','cp','sync','sha256sum']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode())
        c.add('load-module',HERE/'load-module')
        for name,value in pinned_modules().items():c.put('modules/'+name,FILE,value)
        for path in sources:c.add('source/'+path.name,path)
        if icu:
            for name in icu['files']:c.add('icu-source/'+name,HERE/'icu-data'/name)
        c.put('native-checks.sha',FILE,checks.encode());c.put('TRAILER!!!',0)
    log=HERE/('sd-fixture/native-populate-'+args.revision+'.log')
    with log.open('wb') as out:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1536','-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd',
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=180)
    text=log.read_text(errors='replace');print(text)
    assert result.returncode==0 and 'NATIVE_DISK_VERIFY_EXIT=0' in text and 'NATIVE_DISK_PREPARED' in text
    assert file_hash(original)==base['sha256']
    manifest={'disk':disk.name,'bytes':disk.stat().st_size,'sha256':file_hash(disk),
        'client_sha256':expected,'sidecars':[{'name':p.name,'sha256':file_hash(p)} for p in sources[1:]],'artifact_source':str(artifact_dir),'client_path':'/mnt/SDCARD/minecraft/bin/minecraft-native',
        'native_library_dir':sidecar_directory,'base_assets_manifest':base,'source':'Local private AOT build; no account or world; not for redistribution'}
    if icu:manifest.update(icu_data='/mnt/SDCARD/minecraft/icu-data',icu_files=len(icu['files']))
    (HERE/('sd-fixture/native-manifest'+('' if args.revision=='r2' else '-'+args.revision)+'.json')).write_text(json.dumps(manifest,indent=2))
    print('FILE_BACKED_NATIVE_SD_PASS')


if __name__=='__main__':main()
