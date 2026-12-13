"""Keep traced native-state initializer owners at runtime, rather than their results."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

selected=[]
for filename in ['bootstrap-init-selection-r11.json','dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    selected+=json.loads((HERE/filename).read_text())
names={record['obfuscated'] for record in selected}
conflicts=json.loads((HERE/'r12-init-conflict-classes.json').read_text())
names|={name for name in conflicts if name.startswith('org.apache.logging.log4j.')}
runtime=['com.sun.jna','oshi','java.awt','dfh','dfj','dfl','dfo','dfq',
    'com.mojang.blaze3d','com.mojang.text2speech','com.sun.imageio','javax.imageio']
assert not any(name==root or name.startswith(root+'.') for name in names for root in runtime)
log=(HERE/'build-r13-durable.serial.log').read_text(errors='replace')
owners={
    'com.mojang.blaze3d.systems.RenderSystem':'dfh',
    'com.mojang.text2speech.NarratorLinux':'com.sun.jna.Native',
    'com.sun.imageio.plugins.jpeg.JPEGImageWriter':'java.awt.Toolkit',
}
for owner,dependency in owners.items():
    assert owner+' caused initialization of this class' in log
    assert dependency in log
provenance={'revision':'r14','base':'r13','failure_log_sha256':file_hash(HERE/'build-r13-durable.serial.log'),
    'traced_initializer_owners':owners,'runtime_roots':runtime,
    'reason':'R13 traces identify RenderSystem, NarratorLinux and JPEGImageWriter as the roots. Delay these native/render/audio/image I/O families as well as their dependencies.',
    'bootstrap_intersection':[],
    'unchanged':'Original game JAR, registry/DFU graph, all native-state dependencies remain runtime, heap and guard budgets',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'initializer-owner-provenance-r14.json').write_text(json.dumps(provenance,indent=2))
main(revision='r14',source_revision='r13',runtime_blacklist=False,extra_build_classes=sorted(names),
    prepare_bootstrap=True,extra_runtime_classes=runtime,builder_headless=True,
    extra_image_args=['--trace-class-initialization=com.sun.jna.Native,java.awt.Toolkit,java.awt.color.ICC_Profile,dfh,dfo,com.mojang.blaze3d.systems.RenderSystem,com.mojang.text2speech.NarratorLinux,com.sun.imageio.plugins.jpeg.JPEGImageWriter'])
