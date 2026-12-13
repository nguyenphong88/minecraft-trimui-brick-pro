"""Permit previously observed/audited library metadata with runtime game registries."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r22/revision.json').read_text())
audit=json.loads((HERE/'r23-thirdparty-support-audit.json').read_text())
assert len(audit['classes'])==853
hazards=audit['hazards_requiring_review']
assert len(hazards)==8
assert all(h.startswith('STATIC_FIELD org.apache.logging.log4j.') and h.endswith(' Ljava/lang/ThreadLocal;') or
    h=='STATIC_CALL org.apache.logging.log4j.util.StackLocator -> java/lang/System.getProperty' for h in hazards)
support={record['obfuscated'] for record in audit['classes']}
assert 'org.apache.logging.log4j.core.config.plugins.util.PluginType' in support
assert all('.' in name for name in support)
runtime=previous['extra_runtime_classes']
build=sorted(set(previous['extra_build_classes'])|support)
assert not any(name==root or name.startswith(root+'.') for name in build for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
provenance={'revision':'r23','base':'r22 original runtime registries',
    'failure_log_sha256':file_hash(HERE/'build-r22-durable.serial.log'),
    'fix':'Enable853 actual initialized third-party support types from the prior ARM registry trace; no game registry types added to the image.',
    'support_audit':'r23-thirdparty-support-audit.json','support_count':len(support),
    'reviewed_hazards':hazards,
    'hazard_handling':'Original per-thread logger caches; mandatory native main runtime reconfigure. StackLocator java.version remains pinned to the same JDK21. All process/native/TLS families remain runtime.',
    'registry_mode':'Original runtime; no frozen worldgen Random graph',
    'unchanged':['Original signed game JAR','DFU/current+legacy rules','spawn25/full49','Weak quad sharing',
        '13 stateless functional interfaces','All native1GiB+32MiB reserve, OOM/group/persistence/visual gates'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'thirdparty-support-provenance-r23.json').write_text(json.dumps(provenance,indent=2))
main(revision='r23',source_revision='r22',runtime_blacklist=False,extra_build_classes=build,
    prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=runtime,
    builder_headless=True,builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,
    extra_image_args=previous['extra_image_args'])
