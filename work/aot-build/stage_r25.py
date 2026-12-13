"""Explicitly permit ten bytecode-audited immutable/stateless support types."""
import hashlib,json,zipfile
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r24/revision.json').read_text())
audit=json.loads((HERE/'r24-data-support-audit.json').read_text())
support={r['obfuscated'] for r in audit['classes']}
assert len(support)==10 and audit['hazards_requiring_review']==[]
assert {'afx','md$1','mo','com.mojang.brigadier.exceptions.Dynamic2CommandExceptionType$Function'}<=support
assert len([n for n in support if n.startswith('com.mojang.datafixers.') and n.endswith('$Mu$1')])==6
assert set(audit['static_fields'])=={'afx.a Lafx;','afx.b [Lafx;','mo.a Lmo;'}
class_proofs=[]
for name in sorted(support):
    entry=name.replace('.','/')+'.class'
    for jar in sorted((HERE/'minecraft-input-r24/jars').glob('*.jar')):
        with zipfile.ZipFile(jar) as source:
            if entry not in source.namelist():continue
            data=source.read(entry)
            class_proofs.append({'class':name,'jar':jar.name,'sha256':hashlib.sha256(data).hexdigest()})
            break
    else:raise RuntimeError('Missing audited class '+name)
provenance={
    'revision':'r25','base':'r24 precise TLS plus runtime registries',
    'failure_log_sha256':file_hash(HERE/'build-r24-durable.serial.log'),
    'previous_compiler_exit':'NOT OBSERVED; VM stopped after explicit strict heap rejection',
    'fix':'Explicit build-time policy for10 audited support types; one stateless Brigadier Function interface covers8 noncapturing exception lambdas.',
    'review':{'afx':'Original immutable Unit enum, one INSTANCE; no stateful clinit',
        'md$1':'Original CompoundTag TagType factory; no fields/clinit',
        'mo':'Original stateless NbtOps singleton; only static self field',
        'six_DFU_Mu_1':'Original fieldless TypeToken subclasses; constructor only invokes TypeToken constructor',
        'Brigadier_Function':'Original functional interface; no fields/clinit;8 original exception formatter lambdas capture no arguments'},
    'class_proofs':class_proofs,'static_audit':'r24-data-support-audit.json',
    'bytecode_review':'r24-data-support-exact-bytecode.txt',
    'runtime_policy':'Same r24 precise native/process/game roots and HttpsURLConnection; no additional registry/worldgen snapshots',
    'unchanged':['Original signed game JAR and official authentication','Original runtime game registries','Prepared original DFU rules','spawn25/full49','Weak quad sharing','Strict image-heap validation','Native1GiB plus32MiB reserve, world movement/save/reload, no OOM and visual gates'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'data-support-provenance-r25.json').write_text(json.dumps(provenance,indent=2))
main(revision='r25',source_revision='r24',runtime_blacklist=False,
    extra_build_classes=sorted(set(previous['extra_build_classes'])|support),
    prepare_bootstrap=False,runtime_registry=True,
    extra_runtime_classes=previous['extra_runtime_classes'],builder_headless=True,
    builder_agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar',
    builder_diagnostics_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar',
    extra_image_args=previous['extra_image_args'])
