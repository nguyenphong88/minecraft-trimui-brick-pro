"""Stage pinned ICU data using ICU's existing external-data path, no game patch."""
from pathlib import Path
import gzip,hashlib,json,shutil,stat,subprocess,zipfile
from prepare_sd_fixture import HERE,REFERENCE,ANALYSIS,pinned_modules,MODULES
from arm_fixture import Cpio,STOCK_LIBS,STOCK,QEMU,KERNEL,FILE,DIR,LINK,file_hash


def main():
    records=json.loads((HERE/'minecraft-input-r4/manifest.json').read_text())
    record=next(r for r in records if r['name']=='icu4j-66.1.jar')
    source=HERE/'minecraft-input-r4/jars'/record['name'];assert file_hash(source)==record['sha256']
    destination=HERE/'icu-data';destination.mkdir(exist_ok=True)
    prefix='com/ibm/icu/impl/data/icudt66b/'
    files={}
    with zipfile.ZipFile(source) as jar:
        for entry in jar.infolist():
            if not entry.filename.startswith(prefix) or entry.is_dir():continue
            relative=entry.filename[len(prefix):]
            assert '..' not in Path(relative).parts and not relative.startswith('/')
            data=jar.read(entry);path=destination/relative;path.parent.mkdir(parents=True,exist_ok=True)
            if path.exists():assert path.read_bytes()==data
            else:path.write_bytes(data)
            files[relative]=hashlib.sha256(data).hexdigest()
    assert 'ubidi.icu' in files and 'uprops.icu' in files
    (HERE/'icu-data-provenance.json').write_text(json.dumps({'jar':record,'property':'com.ibm.icu.impl.ICUBinary.dataPath',
        'source_prefix':prefix,'files':files,'purpose':'Unmodified ICU66.1 binary Unicode data; no authentication or gameplay change'},indent=2))
    old=json.loads((HERE/'sd-fixture/native-manifest-r4.json').read_text())
    original=HERE/'sd-fixture'/old['disk'];assert file_hash(original)==old['sha256']
    disk=original.with_name(original.stem+'-icu1.raw')
    if disk.exists():raise RuntimeError('Refusing to overwrite fixture')
    shutil.copyfile(original,disk)
    from prepare_sd_fixture import INIT
    init=INIT.replace('dd if=/dev/sda1 of=/first-sector bs=512 count=1 2>/dev/null\ncmp /first-sector /expected-boot || { echo UNEXPECTED_PARTITION; poweroff -f; }','')
    init=init.replace('/asset-source /mnt/SDCARD/minecraft/assets','/icu-source /mnt/SDCARD/minecraft/icu-data')
    init=init.replace('/asset-checks.sha256','/icu-checks.sha256')
    checks=''.join(sha+'  /mnt/SDCARD/minecraft/icu-data/'+name+'\n' for name,sha in sorted(files.items()))
    archive=HERE/'sd-fixture/populate-icu.cpio.gz'
    with gzip.open(archive,'wb',compresslevel=1) as out:
        c=Cpio(out);c.add('bin/busybox',ANALYSIS/'tg4040-stock/rootfs/bin/busybox')
        for name in ['sh','poweroff','mkdir','mount','umount','sleep','cp','sync','sha256sum']:c.put('bin/'+name,LINK,b'busybox')
        for name,path in STOCK_LIBS.items():c.add(name,STOCK/path)
        c.add('lib/libcrypt.so.1',ANALYSIS/'scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so')
        for name in ['dev','proc','sys','tmp','mnt/SDCARD']:c.put(name,DIR)
        c.put('dev/console',stat.S_IFCHR|0o600,dev=(5,1))
        c.add('init',REFERENCE/'fixture-init');c.put('test-init',FILE,init.encode())
        c.add('load-module',HERE/'load-module')
        for name,data in pinned_modules().items():c.put('modules/'+name,FILE,data)
        for name in files:c.add('icu-source/'+name,destination/name)
        c.put('icu-checks.sha256',FILE,checks.encode());c.put('TRAILER!!!',0)
    log=HERE/'sd-fixture/populate-icu.log'
    with log.open('wb') as out:
        run=subprocess.run([QEMU,'-machine','virt,accel=tcg','-cpu','cortex-a53','-m','1536','-smp','4',
            '-nodefaults','-display','none','-serial','stdio','-nic','none','-no-reboot','-kernel',KERNEL,'-initrd',archive,
            '-drive',f'file={disk},format=raw,if=none,id=sd','-device','qemu-xhci','-device','usb-storage,drive=sd',
            '-append','console=ttyAMA0 panic=1 rdinit=/init quiet'],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,timeout=180)
    text=log.read_text(errors='replace');print(text)
    assert run.returncode==0 and 'ASSET_DISK_VERIFY_EXIT=0' in text and 'ASSET_DISK_PREPARED' in text
    assert file_hash(original)==old['sha256']
    old.update(disk=disk.name,sha256=file_hash(disk),icu_data='/mnt/SDCARD/minecraft/icu-data',icu_files=len(files))
    (HERE/'sd-fixture/native-manifest-r4-icu.json').write_text(json.dumps(old,indent=2))
    print('ICU_EXTERNAL_SD_DATA_SHA256_PASS',len(files))


if __name__=='__main__':main()
