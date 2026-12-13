"""Audited desktop introspection runtime state plus signed-source spawn budget."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

beans=json.loads((HERE/'beans-init-policy-r15.json').read_text())
spawn=json.loads((HERE/'spawn-budget-v2/provenance.json').read_text())
assert 'SPAWN_AGENT_ORIGINAL_SIGNED_JAR_AND_BOTH_CLASS_LOADS_PASS' in (HERE/'spawn-agent-host.log').read_text()
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
assert file_hash(agent)==spawn['agent_sha256'] and spawn['total_changed_bytes']==6
names=set()
for filename in ['bootstrap-init-selection-r11.json','dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    names.update(record['obfuscated'] for record in json.loads((HERE/filename).read_text()))
names.update(name for name in json.loads((HERE/'r12-init-conflict-classes.json').read_text()) if name.startswith('org.apache.logging.log4j.'))
runtime=json.loads((HERE/'initializer-owner-provenance-r14.json').read_text())['runtime_roots']
runtime+=beans['runtime_concrete_beans_classes']+beans['extra_runtime_helpers']
assert not any(name==root or name.startswith(root+'.') for name in names for root in runtime)
provenance={'revision':'r15','base':'r14','previous_failure_log_sha256':file_hash(HERE/'build-r14-durable.serial.log'),
    'fix':'R14 resolves native render/JNA/AWT roots; remaining java.beans.Introspector must stay runtime with its concrete desktop machinery.',
    'beans_policy':beans,'spawn_budget':spawn,'builder_agent_sha256':file_hash(agent),
    'agent_scope':'Native Image builder/JVM study only; no runtime game Java agent or authentication changes',
    'source_integrity':'Original game JAR and signer verification intact; only6 bytes transformed in verified in-memory classes',
    'world_semantics_limit':'Smaller always-ticking spawn area affects far-away farms/entities. Terrain algorithms, seeds, save format and player chunk loading remain unchanged.',
    'acceptance':'Native1GiB contracts, menu, first/reloaded world join/movement/save with no OOM/lowRAM; actual frames required',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'beans-spawn-provenance-r15.json').write_text(json.dumps(provenance,indent=2))
main(revision='r15',source_revision='r14',runtime_blacklist=False,extra_build_classes=sorted(names),
    prepare_bootstrap=True,extra_runtime_classes=runtime,builder_headless=True,builder_agent=agent,
    extra_image_args=['--trace-class-initialization=java.beans.Introspector,java.beans.MetaData,com.sun.beans.introspect.ClassInfo'])
