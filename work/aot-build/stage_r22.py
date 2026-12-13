"""Use precise game/native runtime roots; avoid third-party parent-policy conflicts."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r21/revision.json').read_text())
native_roots=json.loads((HERE/'minecraft-input-r18/revision.json').read_text())['extra_runtime_classes']
game_roots=['vm','gm','gi','blx','buo','bup','brx','cej','ceg','cga','bsv']
runtime=sorted(set(native_roots+game_roots+['javax.net.ssl','sun.security.ssl','sun.net.www.protocol.https']))
build=previous['extra_build_classes']
assert not set(game_roots)&set(build)
assert 'com.google.common.base.Predicate' not in runtime
assert not any(name==root or name.startswith(root+'.') for name in build for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
provenance={'revision':'r22','base':'r21 runtime-registry candidate',
    'previous_failure_log_sha256':file_hash(HERE/'build-r21-durable.serial.log'),
    'failure':'Explicit runtime flag on Guava Predicate conflicted with build-time DFU CharMatcher implementations; no ELF was generated.',
    'fix':'Keep explicit runtime policies only on native/process/TLS families and11 original game registry roots; third-party support classes follow strict default/inherited policies.',
    'runtime_game_roots':game_roots,'data_build_class_count':len(build),
    'registry_mode':'Original runtime; no frozen worldgen Random objects',
    'spawn_agent_sha256':file_hash(agent),'diagnostic_agent_sha256':file_hash(diagnostic_agent),
    'unchanged':['Original signed game JAR','Prepared original DFU graph/current+legacy rules','13 audited stateless interfaces',
        'Fresh TLS at runtime','spawn25/full49','Weak quad sharing','All native1GiB+32MiB reserve, OOM/group/persistence/visual gates'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'precise-runtime-registry-provenance-r22.json').write_text(json.dumps(provenance,indent=2))
main(revision='r22',source_revision='r21',runtime_blacklist=False,extra_build_classes=build,
    prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=runtime,
    builder_headless=True,builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,
    extra_image_args=previous['extra_image_args'])
