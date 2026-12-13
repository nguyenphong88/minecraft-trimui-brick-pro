"""Runtime registries: proven r10 DFU image, spawn25, quad sharing, fresh TLS."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

build=set()
for filename in ['dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    build.update(record['obfuscated'] for record in json.loads((HERE/filename).read_text()))
build.update(name for name in json.loads((HERE/'r12-init-conflict-classes.json').read_text()) if name.startswith('org.apache.logging.log4j.'))
interfaces=[]
for filename in ['r18-lambda-interface-audit.json','r20-extra-interface-audit.json']:
    audit=json.loads((HERE/filename).read_text())
    assert not audit['static_fields'] and not audit['static_initializer_calls'] and not audit['hazards_requiring_review']
    interfaces+=audit['classes']
build.update(record['obfuscated'] for record in interfaces)
assert len(interfaces)==13 and len(build)==398
previous=json.loads((HERE/'minecraft-input-r19/revision.json').read_text())
runtime=[name for name in previous['extra_runtime_classes'] if name not in build]
runtime+=['javax.net.ssl','sun.security.ssl','sun.net.www.protocol.https']
runtime=sorted(set(runtime))
assert all(name in runtime for name in ['gm','vm','blx','buo','brx','cej'])
assert not any(name==root or name.startswith(root+'.') for name in build|{'agb','x','w'} for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
metadata={'reflect':json.loads((HERE/'minecraft-input-r19/metadata/reflect-config.json').read_text())}
provenance={'revision':'r21','base':'r10 verified native DFU/Netty/menu, runtime-registry r19 prototype',
    'basis':'R20 strict heap rejection: configured registry/worldgen graph retained aup Random instances; HTTPS default socket factory retained SecureRandom.',
    'registry_mode':'Original vm.a at runtime; all audited registry classes except DFU prerequisites explicitly runtime. No frozen worldgen/random graph.',
    'fresh_tls':'javax.net.ssl, sun.security.ssl and HTTPS handler family runtime; original authentication flow and security checks unchanged',
    'dfu_and_data_build_classes':len(build),'stateless_interfaces':interfaces,
    'spawn_agent_sha256':file_hash(agent),'diagnostic_agent_sha256':file_hash(diagnostic_agent),
    'game_sha256':'00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263',
    'retained':['Original prepared DFU/current+legacy migrations and independent fresh math/DFU RNGs',
        'Six-byte signed-source spawn3/ticking25/full49 policy','Weak immutable quad payload sharing',
        'Original runtime registry goldens, original stdout and actual Item RNG checked in native contract',
        'Native resources/authlib/DFU/Netty/runtime-bootstrap-quad contracts',
        '1GiB+32MiB reserve; heap192/new16/arena2/smallNetty/guard96MiB2s/kernel49; world motion/save/position-restoring reload and no OOM/group leaks'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'runtime-registry-fresh-tls-provenance-r21.json').write_text(json.dumps(provenance,indent=2))
main(revision='r21',source_revision='r10',runtime_blacklist=False,extra_build_classes=sorted(build),
    extra_metadata=metadata,prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=runtime,
    builder_headless=True,builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,
    extra_image_args=['--strict-image-heap','--features=brick.nativegame.DfuOnlyBuildFeature'])
