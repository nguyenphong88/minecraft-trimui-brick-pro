"""Dependency-only experiment. Does not select it for any game/native package."""
from pathlib import Path
import hashlib,json,subprocess,tempfile,zipfile

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
JAVA=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'
OUT=HERE/'dfu-lazy-experiment'
CLASSES=HERE/'dfu-tool-classes'


def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    original=HERE/'minecraft-input/jars/datafixerupper-4.0.26.jar'
    expected='58fcc65cf4bde25a70073e574a15cff790df176920dd219291d5649f24417316'
    assert sha(original)==expected
    asm=ROOT/'work/hmc.jar'
    CLASSES.mkdir(exist_ok=True);OUT.mkdir(exist_ok=True)
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',asm,'-d',CLASSES,HERE/'src/DfuLazyPatch.java'],check=True)
    common=[JAVA/'java.exe','-cp',str(CLASSES)+';'+str(asm),'brick.tools.DfuLazyPatch']
    with tempfile.TemporaryDirectory(prefix='dfu-contract-',dir=OUT) as temporary:
        temp=Path(temporary);patched=temp/'datafixerupper-4.0.26-lazy.jar'
        subprocess.run([*common,original,patched],check=True)
        with zipfile.ZipFile(original) as a,zipfile.ZipFile(patched) as b:
            assert a.namelist()==b.namelist()
            changed=[name for name in a.namelist() if a.read(name)!=b.read(name)]
            assert changed==['com/mojang/datafixers/DataFixerBuilder.class']
            entries=[{'name':name,'sha256':hashlib.sha256(b.read(name)).hexdigest()} for name in b.namelist()]
        bad=temp/'wrong-input.jar';bad.write_bytes(original.read_bytes()+b'not-the-pinned-input')
        refused=subprocess.run([*common,bad,temp/'refused.jar'],capture_output=True,text=True)
        assert refused.returncode!=0 and not (temp/'refused.jar').exists()
        assert 'Only the verified Mojang' in refused.stderr
        cpbase=str(CLASSES)+';{dfu};'+str(ROOT/'work/aot-study/log4j2261/*')+';'+str(HERE/'minecraft-input/jars/*')
        subprocess.run([JAVA/'javac.exe','--release','17','-cp',cpbase.format(dfu=patched),'-d',CLASSES,
            HERE/'src/DfuMigrationContractTest.java',HERE/'src/MinecraftDfuContractTest.java'],check=True)
        results=[]
        for mode,dfu in [('original',original),('lazy',patched)]:
            with (OUT/(mode+'-contract.log')).open('wb') as log:
                subprocess.run([JAVA/'java.exe','-Xmx768m','-XX:ActiveProcessorCount=2','-Djava.awt.headless=true',
                    '-Dlog4j2.disableJmx=true','-cp',cpbase.format(dfu=dfu),'brick.tools.DfuMigrationContractTest',mode],
                    check=True,stdout=log,stderr=subprocess.STDOUT,timeout=120)
            results.append({'test':'synthetic migration','mode':mode,'result':'PASS'})
            with (OUT/('minecraft-'+mode+'-contract.log')).open('wb') as log:
                subprocess.run([JAVA/'java.exe','-Xmx768m','-XX:ActiveProcessorCount=2','-Djava.awt.headless=true',
                    '-Dlog4j2.disableJmx=true','-cp',cpbase.format(dfu=dfu),'brick.tools.MinecraftDfuContractTest',mode],
                    check=True,stdout=log,stderr=subprocess.STDOUT,timeout=120)
            results.append({'test':'actual Minecraft 1.16.5 schemas, synthetic legacy item/entity/block to data version 2586',
                'mode':mode,'result':'PASS'})
        final=OUT/'datafixerupper-4.0.26-lazy.jar'
        if final.exists():
            with zipfile.ZipFile(final) as a,zipfile.ZipFile(patched) as b:
                assert a.namelist()==b.namelist() and all(a.read(n)==b.read(n) for n in a.namelist())
        else:final.write_bytes(patched.read_bytes())
    assert sha(original)==expected
    report={'experiment':'defer speculative DFU rule precache, preserve all schemas/fixers and update/getRule',
        'source_url':'https://libraries.minecraft.net/com/mojang/datafixerupper/4.0.26/datafixerupper-4.0.26.jar',
        'license':'MIT; retain bundled license in derivative jar',
        'original_sha256':expected,'output_sha256':sha(final),'changed_entries':changed,'output_entries':entries,
        'transform_source':'src/DfuLazyPatch.java','transform_source_sha256':sha(HERE/'src/DfuLazyPatch.java'),
        'asm_provider':'ASM from project HeadlessMc dependency work/hmc.jar','asm_provider_sha256':sha(asm),
        'tests':results,'wrong_input_refused':True,'original_unchanged':True,
        'baseline_r2_uses_this':False,'full_native_client':'NOT TESTED','TG4040_performance':'NOT TESTED',
        'existing_user_worlds_tested':False,'all_migration_paths_verified':False}
    (OUT/'provenance-and-contracts.json').write_text(json.dumps(report,indent=2))
    print('DFU_PIN_AND_ENTRY_AUDIT_PASS; no baseline/package modified')


if __name__=='__main__':main()
