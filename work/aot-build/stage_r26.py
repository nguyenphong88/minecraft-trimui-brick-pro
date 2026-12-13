"""Permit only bytecode-proven stateless original NBT TagType factories."""
import hashlib,json,zipfile
from stage_r5 import HERE,main
from arm_fixture import file_hash
previous=json.loads((HERE/'minecraft-input-r25/revision.json').read_text())
audit=json.loads((HERE/'nbt-factory-audit-r26.json').read_text())
static=json.loads((HERE/'nbt-factory-static-audit-r26.json').read_text())
assert len(audit['selected'])==13 and len(audit['excluded_stateful'])==1
assert audit['excluded_stateful'][0]['obfuscated']=='mv$1'
assert not static['static_fields'] and not static['static_initializer_calls'] and not static['hazards_requiring_review']
support={r['obfuscated'] for r in audit['selected']}
assert 'ms$1' in support and 'mv$1' not in support
proofs=[]
with zipfile.ZipFile(HERE/'minecraft-input-r25/jars/1.16.5.jar') as jar:
 for name in sorted(support):proofs.append({'class':name,'sha256':hashlib.sha256(jar.read(name+'.class')).hexdigest()})
provenance={'revision':'r26','base':'r25 precise TLS/runtime registries/data support',
 'failure_log_sha256':file_hash(HERE/'build-r25-durable.serial.log'),
 'previous_failure':'Compiler exit1: StringTag.TYPE factory ms$1 (not ListTag) rejected by strict image heap after other r24 support errors resolved',
 'fix':'Allow13 original stateless TagType factory implementations; all have zero fields, no class initializer, zero-argument constructor calling Object only;12 are new to explicit build set.',
 'excluded':'mv$1 captures an invalid tag ID; stateful and not added',
 'class_proofs':proofs,'bytecode_audit':'nbt-factory-audit-r26.json','static_audit':'nbt-factory-static-audit-r26.json',
 'unchanged':['Original signed game JAR and official authentication','Original runtime registries/worldgen RNG','Prepared original DFU rules','spawn25/full49','Weak quad sharing','Strict image-heap validation','Native1GiB plus32MiB reserve, world movement/save/reload, no OOM and visual gates'],
 'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'nbt-factory-provenance-r26.json').write_text(json.dumps(provenance,indent=2))
main(revision='r26',source_revision='r25',runtime_blacklist=False,
 extra_build_classes=sorted(set(previous['extra_build_classes'])|support),
 prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=previous['extra_runtime_classes'],
 builder_headless=True,builder_agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar',
 builder_diagnostics_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar',extra_image_args=previous['extra_image_args'])
