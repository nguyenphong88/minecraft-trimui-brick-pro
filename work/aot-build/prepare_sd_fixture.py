"""Put legal local assets on a disposable virtual SD, avoiding RAM-backed asset inflation."""
from pathlib import Path
import gzip,hashlib,json,stat,struct,subprocess,sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
REFERENCE=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work')
sys.path.insert(0,str(REFERENCE/'src'))
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash
ANALYSIS=Path('E:/casino-99/analysis')
MODULES=('usb-common.ko','usbcore.ko','xhci-hcd.ko','xhci-pci.ko','scsi_common.ko','scsi_mod.ko',
         'crct10dif_common.ko','crc-t10dif.ko','crc64.ko','crc64-rocksoft.ko','t10-pi.ko','sd_mod.ko',
         'usb-storage.ko','nls_utf8.ko','nls_cp437.ko','fat.ko','vfat.ko')

def pinned_modules():
    archive=ANALYSIS/'scratch/hoyle-vfat-debian/initrd.gz'
    assert file_hash(archive)=='3b451f2098ae2e3ccf76b618ba742184d795393c25d6b229130ab106bc33ffa5'
    data=gzip.decompress(archive.read_bytes());offset=0;found={}
    while offset+110<=len(data):
        h=data[offset:offset+110]
        assert h[:6]==b'070701'
        size=int(h[54:62],16);length=int(h[94:102],16)
        end=offset+110+length;name=data[offset+110:end-1].decode()
        if name=='TRAILER!!!':break
        start=(end+3)&~3;offset=(start+size+3)&~3
        leaf=name.rsplit('/',1)[-1]
        if name.startswith('lib/modules/6.1.0-50-arm64/kernel/') and leaf in MODULES:found[leaf]=data[start:start+size]
    assert set(found)==set(MODULES)
    return found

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
dd if=/dev/sda1 of=/first-sector bs=512 count=1 2>/dev/null
cmp /first-sector /expected-boot || { echo UNEXPECTED_PARTITION; poweroff -f; }
mkdir -p /mnt/SDCARD
mount -t vfat -o nodev,nosuid,codepage=437,iocharset=utf8 /dev/sda1 /mnt/SDCARD || { echo SD_MOUNT_FAILED; poweroff -f; }
mkdir -p /mnt/SDCARD/minecraft
cp -R /asset-source /mnt/SDCARD/minecraft/assets || { echo SD_COPY_FAILED; poweroff -f; }
sync
sha256sum -c /asset-checks.sha256 >/asset-check.log 2>&1
code=$?
echo ASSET_DISK_VERIFY_EXIT=$code
umount /mnt/SDCARD
echo ASSET_DISK_PREPARED
poweroff -f
'''.replace('MODULE_LIST',' '.join(MODULES))

def main():
    directory=HERE/'sd-fixture';directory.mkdir(exist_ok=True)
    disk=directory/'minecraft-assets-v3.raw'
    if disk.exists():raise ValueError('Refusing to overwrite an existing virtual SD')
    sectors=2*1024*1024;first=2048
    with disk.open('xb') as output:
        output.truncate(sectors*512);output.seek(446)
        output.write(bytes.fromhex('00feffff0cfeffff')+struct.pack('<II',first,sectors-first))
        output.write(b'\0'*48+b'\x55\xaa')
        # A fresh FAT32 volume; verify it by mounting and hashing every file in Linux below.
        partition_sectors=sectors-first
        boot=bytearray(512);boot[:3]=b'\xeb\x58\x90';boot[3:11]=b'MSWIN4.1'
        struct.pack_into('<HBHBHHBHHHII',boot,11,512,8,32,2,0,0,0xf8,0,63,255,first,partition_sectors)
        struct.pack_into('<IHHIHH',boot,36,2048,0,0,2,1,6)
        boot[64]=0x80;boot[66]=0x29;struct.pack_into('<I',boot,67,0x4040a071)
        boot[71:82]=b'MINEAOT    ';boot[82:90]=b'FAT32   ';boot[510:]=b'\x55\xaa'
        info=bytearray(512);struct.pack_into('<I',info,0,0x41615252);struct.pack_into('<I',info,484,0x61417272)
        struct.pack_into('<II',info,488,0xffffffff,3);struct.pack_into('<I',info,508,0xaa550000)
        for sector,data in [(0,boot),(1,info),(6,boot),(7,info)]:
            output.seek((first+sector)*512);output.write(data)
        for sector in [32,32+2048]:
            output.seek((first+sector)*512);output.write(struct.pack('<III',0x0ffffff8,0xffffffff,0x0fffffff))
    modules=pinned_modules()
    archive=directory/'populate.cpio.gz'
    source=ROOT/'work/private/TG4040-SD/Apps/MinecraftJava/data/minecraft/assets'
    checks=[];count=0
    with gzip.open(archive,'wb',compresslevel=1) as output:
        c=Cpio(output)
        c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','head','poweroff','insmod','sleep','dd','cmp','mkfs.vfat','mkdir','mount','umount','cp','sync','sha256sum']:
            c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,INIT.encode())
        c.put('expected-boot',FILE,bytes(boot))
        c.add('load-module',HERE/'load-module')
        for name,data in modules.items():c.put('modules/'+name,FILE,data)
        for path in sorted(source.rglob('*')):
            if not path.is_file():continue
            relative=path.relative_to(source).as_posix();data=path.read_bytes()
            sha=hashlib.sha1(data).hexdigest()
            if relative.startswith('objects/'):assert path.name==sha
            c.put('asset-source/'+relative,FILE,data)
            checks.append(hashlib.sha256(data).hexdigest()+'  /mnt/SDCARD/minecraft/assets/'+relative+'\n');count+=1
        c.put('asset-checks.sha256',FILE,''.join(checks).encode())
        c.put('TRAILER!!!',0)
    log=directory/'populate.log'
    with log.open('wb') as output:
        result=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1536','-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd',
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=output,stderr=subprocess.STDOUT,timeout=240)
    text=log.read_text(errors='replace');print('\n'.join(text.splitlines()[-15:]))
    assert result.returncode==0 and 'ASSET_DISK_VERIFY_EXIT=0' in text and 'ASSET_DISK_PREPARED' in text
    (directory/'manifest.json').write_text(json.dumps({'files':count,'disk':disk.name,'bytes':disk.stat().st_size,
         'sha256':file_hash(disk),'source':'verified local Minecraft 1.16.5 assets; no account/world data'},indent=2),encoding='utf-8')
    print('VIRTUAL_SD_ASSETS_PASS',count)

if __name__=='__main__':main()
