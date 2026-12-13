import json
from stage_r5 import HERE,ROOT,main
from arm_fixture import file_hash
probe=json.loads((HERE/'compact23-probe-gnu2/result.json').read_text());assert probe['pass'] and probe['runtime_vm_mib']==1024
previous=json.loads((HERE/'minecraft-input-r27/revision.json').read_text())
tools=ROOT/'work/aot-study/toolchain23';provenance=json.loads((tools/'provenance.json').read_text())
assert file_hash(tools/'graalvm-arm64.tar.gz')==provenance['graalvm']['sha256']
plan={'revision':'r28','base':'r27 unchanged signed Minecraft1.16.5/spawn25/DFU/weak quads/official authentication',
 'change':'GraalVM CE23.0.2 with SerialGC -H:+CompactingOldGen, to evaluate lower full-GC transient footprint',
 'probe':probe,'sdk':json.loads((tools/'sdk-provenance.json').read_text()),
 'class_init_policy':'Same explicit data/runtime classes as r27. JDK23 strict image heap is default; obsolete --strict-image-heap argument removed.',
 'diagnostic_agent':'21 ObjectScanner binary patch NOT APPLIED to23; original pinned build-only agent remains inert in copied input JAR manifest',
 'acceptance':'Same native contracts and actual world HUD/motion/save/reload/position+seed/noOOM/noLowRAM/groups0; physical TG4040 NOT TESTED',
 'new_gc_memory_savings':'NOT MEASURED for Minecraft; only probe compatibility confirmed'}
(HERE/'compacting-gc-provenance-r28.json').write_text(json.dumps(plan,indent=2))
main(revision='r28',source_revision='r27',runtime_blacklist=False,
 extra_build_classes=previous['extra_build_classes'],prepare_bootstrap=False,runtime_registry=True,
 extra_runtime_classes=previous['extra_runtime_classes'],builder_headless=True,
 builder_agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar',builder_diagnostics_agent=None,
 extra_image_args=['--features=brick.nativegame.DfuOnlyBuildFeature','-H:+UnlockExperimentalVMOptions','-H:+CompactingOldGen'],
 toolchain_directory=tools,builder_gnu_tools=True)
