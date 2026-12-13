"""Permit only6 audited stateless game factory/predicate interfaces in the image."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r18/revision.json').read_text())
audit=json.loads((HERE/'r18-lambda-interface-audit.json').read_text())
assert len(audit['classes'])==6 and not audit['static_fields'] and not audit['static_initializer_calls'] and not audit['hazards_requiring_review']
interfaces=sorted(row['obfuscated'] for row in audit['classes'])
assert interfaces==['aqe$b','bje$a','boz$a','bpb$a$a','ceg$d','ceg$e']
classes=sorted(set(previous['extra_build_classes'])|set(interfaces))
runtime=previous['extra_runtime_classes']
assert not any(name==root or name.startswith(root+'.') for name in interfaces for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
provenance={'revision':'r20','base':'r18','source_log':'build-r18-durable.serial.log',
    'error_summary':'r18-unsupported-heap-types.json','interface_audit':audit,
    'additional_build_interfaces':interfaces,
    'reason':'Strict mode reports captured registry lambdas through six functional interfaces not initialized by normal JVM bootstrap. Each has no static fields or initializer code. Enable these specific types as advised by the actual compiler.',
    'unchanged':['Original registry goldens and initialization order','All native/process runtime policies','Strict heap rejection for runtime native objects',
        'Original signed game JAR','Six-byte spawn policy','DFU/current+legacy rules','Weak quad sharing','1GiB+32MiB reserve and all OOM/group/persistence gates'],
    'minimal_fallback':'r19 input6831b2536afc6fac0ceb2d72ddd9f46fca723cf072862503b9505bc1da5a31e0; prepared but NOT RUN; original runtime registries from native r10 baseline',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'lambda-interface-provenance-r20.json').write_text(json.dumps(provenance,indent=2))
main(revision='r20',source_revision='r18',runtime_blacklist=False,extra_build_classes=classes,
    prepare_bootstrap=True,extra_runtime_classes=runtime,builder_headless=True,
    builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,extra_image_args=previous['extra_image_args'])
