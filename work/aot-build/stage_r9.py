import json
import audit_r9
from stage_r5 import main,HERE
audit_path=HERE/'dfu-support-init-audit-r9.json'
audit=json.loads(audit_path.read_text())
hazards=audit['hazards_requiring_review']
for hazard in hazards:
    assert hazard in ['STATIC_FIELD afm.c Ljava/util/Random;','STATIC_CALL afm -> java/util/Random.<init>',
        'STATIC_CALL org.apache.logging.log4j.util.StackLocator -> java/lang/System.getProperty'] or (
            hazard.startswith('STATIC_FIELD org.apache.logging.log4j.') and hazard.endswith(' Ljava/lang/ThreadLocal;'))
assert len(hazards)==10
audit['reviewed_mitigations']={
    'afm.c':'Original Mth Random is injected to its own fresh runtime holder, separate from aip RNG; original UUID overloads compare in native contract.',
    'log4j_threadlocals':'ThreadLocal cache keys, not Thread objects; per-runtime thread storage and explicit runtime logging reconfiguration.',
    'StackLocator_property':'Reads java.version only for a compatibility diagnostic; builder and target use the same pinned GraalJDK21.0.2.',
    'scope':'Exact168 names reported as already initialized by r8; original JARs and211 datafix mappings remain hash-pinned.'}
audit_path.write_text(json.dumps(audit,indent=2))
records=json.loads((HERE/'dfu-init-class-selection.json').read_text())
classes=sorted({r['obfuscated'] for r in records}|set(audit_r9.names))
main(revision='r9',source_revision='r8',runtime_blacklist=False,extra_build_classes=classes)
