"""Minimal spawn candidate from proven r10: DFU image only, runtime registries."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

build=set()
for filename in ['dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    build.update(record['obfuscated'] for record in json.loads((HERE/filename).read_text()))
build.update(name for name in json.loads((HERE/'r12-init-conflict-classes.json').read_text()) if name.startswith('org.apache.logging.log4j.'))
assert len(build)==385
full={record['obfuscated'] for record in json.loads((HERE/'bootstrap-init-selection-r11.json').read_text())}
runtime_registry=sorted(full-(build|{'agb','x','w','com'}))
assert all(name in runtime_registry for name in ['gm','vm','blx','buo','brx','cej'])
runtime=json.loads((HERE/'minecraft-input-r18/revision.json').read_text())['extra_runtime_classes']
runtime=sorted(set(runtime+runtime_registry))
assert not any(name==root or name.startswith(root+'.') for name in build|{'agb','x','w'} for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
metadata={'reflect':[
    {'name':'gm','fields':[{'name':'Q'},{'name':'T'}]},
    {'name':'buo','fields':[{'name':'m'}]},
    {'name':'vm','fields':[{'name':'a'},{'name':'b'}],'methods':[{'name':'a','parameterTypes':[]}]},
    {'name':'blx','fields':[{'name':'h'}]},
    {'name':'eba','methods':[{'name':'<init>','parameterTypes':['int[]','int','gc','ekc','boolean']},
        *[{'name':name,'parameterTypes':[]} for name in ['a','b','c','d','e','f']]]},
    {'name':'gc','methods':[{'name':'values','parameterTypes':[]}]},{'name':'ekc'}]}
provenance={'revision':'r19','base':'r10 verified native menu/DFU/Netty build',
    'purpose':'Test the measured spawn25 policy on native game without precomputing the full registry graph',
    'base_native_sha256':'4e9f4f5f86329530dc06b7ccea79f2741802f1d765baaa34e026c93d521c9fe9',
    'registry_mode':'Original runtime vm.a; no prepared block/item/world state in image heap',
    'dfu_build_class_count':len(build),'runtime_registry_class_count':len(runtime_registry),
    'implicit_runtime_exception':'Default-package game class com is left to strict-mode runtime default, avoiding ambiguity with package com in option matching',
    'runtime_registry_classes':runtime_registry,'game_jar_sha256':'00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263',
    'spawn_agent_sha256':file_hash(agent),'diagnostic_agent_sha256':file_hash(diagnostic_agent),
    'retained':['Original prepared DFU and fresh math/DFU RNG holders','Full Netty local-channel metadata from actual ARM21 trace',
        'Six-byte signed-source spawn policy','Weak immutable quad payload sharing','Original registry goldens checked after runtime bootstrap',
        'Native resources/authlib/DFU/Netty/runtime-bootstrap-quad contracts','1GiB plus32MiB reserve and all OOM/cleanup/persistence gates'],
    'source_integrity':'Original signed game JAR and license/authentication flow unchanged',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'runtime-registry-provenance-r19.json').write_text(json.dumps(provenance,indent=2))
main(revision='r19',source_revision='r10',runtime_blacklist=False,extra_build_classes=sorted(build),
    extra_metadata=metadata,prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=runtime,
    builder_headless=True,builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,
    extra_image_args=['--strict-image-heap','--features=brick.nativegame.DfuOnlyBuildFeature'])
