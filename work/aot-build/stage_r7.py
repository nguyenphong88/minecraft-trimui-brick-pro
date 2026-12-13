"""R7: audit and mark only the official mapped datafix namespace for image init."""
import hashlib,json,re,subprocess,zipfile
from stage_r5 import main,HERE,ROOT,REFERENCE,JAVA

mapping=REFERENCE/'client-1.16.5-mappings.txt'
official=json.loads((REFERENCE/'mojang-1.16.5.json').read_text())['downloads']['client_mappings']
assert hashlib.sha1(mapping.read_bytes()).hexdigest()==official['sha1']
records=[{'official':a,'obfuscated':b} for a,b in re.findall(r'^(net\.minecraft\.util\.datafix\.\S+) -> (\S+):$',mapping.read_text(),re.M)]
game=HERE/'minecraft-input-r6/jars/1.16.5.jar'
assert hashlib.sha256(game.read_bytes()).hexdigest()=='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
with zipfile.ZipFile(game) as jar:present=set(jar.namelist())
absent=[r for r in records if r['obfuscated'].replace('.','/')+'.class' not in present]
records=[r for r in records if r not in absent]
assert any(r['obfuscated']=='agu' for r in records) and len(records)>100
selected=HERE/'dfu-init-class-selection.json';selected.write_text(json.dumps(records,indent=2))
classes=HERE/'dfu-audit-classes';classes.mkdir(exist_ok=True)
cp=str(HERE/'minecraft-input-r6/jars/*')+';'+str(ROOT/'work/hmc.jar')
subprocess.run([JAVA/'javac.exe','--release','17','-cp',cp,'-d',classes,HERE/'src/DfuInitAudit.java',HERE/'src/NativeNettyContract.java'],check=True)
audit_path=HERE/'dfu-init-static-audit.json'
subprocess.run([JAVA/'java.exe','-cp',str(classes)+';'+cp,'brick.tools.DfuInitAudit',HERE/'minecraft-input-r6/jars/1.16.5.jar',selected,audit_path],check=True)
audit=json.loads(audit_path.read_text())
expected={'STATIC_FIELD aip.a Ljava/util/Random;','STATIC_CALL aip -> java/util/Random.<init>'}
if set(audit['hazards_requiring_review'])!=expected:raise RuntimeError('Unexpected static datafix initialization hazard; review before staging')
audit['reviewed_mitigation']={'aip':'EntityZombieVillagerTypeFix: original nextInt(6) preserved; InjectAccessors routes its static RNG to a fresh runtime-only holder. No RNG seed in the image.'}
audit_path.write_text(json.dumps(audit,indent=2))
with (HERE/'netty-local-host.log').open('wb') as log:
    subprocess.run([JAVA/'java.exe','-XX:ActiveProcessorCount=2','-Dlog4j2.disableJmx=true','-cp',str(classes)+';'+cp,
        'brick.nativegame.NativeNettyContract'],check=True,stdout=log,stderr=subprocess.STDOUT,timeout=60)
assert 'NATIVE_NETTY_LOCAL_CHANNEL_FACTORIES_AND_CLOSE_PASS' in (HERE/'netty-local-host.log').read_text(errors='replace')
(HERE/'dfu-init-provenance.json').write_text(json.dumps({'official_mappings':official,'mappings_sha1':official['sha1'],
    'original_game_sha256':'00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263',
    'namespace':'net.minecraft.util.datafix.*','class_count':len(records),'audit_file':audit_path.name,
    'mapped_entries_absent_from_pinned_client':absent,
    'static_hazards_reviewed':audit['hazards_requiring_review'],'mitigation':audit['reviewed_mitigation'],
    'native_effect':'NOT TESTED until native contract/world run'},indent=2))
main(revision='r7',source_revision='r6',runtime_blacklist=False,extra_build_classes=sorted({r['obfuscated'] for r in records}))
