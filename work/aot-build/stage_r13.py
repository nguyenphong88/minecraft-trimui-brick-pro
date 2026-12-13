"""Keep process-native/AWT/render-buffer state out of the registry image heap."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash
conflicts=json.loads((HERE/'r12-init-conflict-classes.json').read_text())
assert len(conflicts)==26
selected=[]
for name in ['bootstrap-init-selection-r11.json','dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    selected+=json.loads((HERE/name).read_text())
names={r['obfuscated'] for r in selected}
helpers={n for n in conflicts if n.startswith('org.apache.logging.log4j.')}
assert len(helpers)==6
names|=helpers
runtime=['com.sun.jna','oshi','java.awt','dfh','dfj','dfl','dfo','dfq']
assert not any(n.startswith(('com.sun.jna.','oshi.','java.awt.')) or n in runtime for n in names)
provenance={'revision':'r13','base':'r12','failure_log_sha256':file_hash(HERE/'build-r12-durable.serial.log'),
    'conflicts':conflicts,'runtime_classes':runtime,'additional_build_classes':sorted(helpers),
    'reason':'ARM bootstrap did not initialize AWT/JNA/render buffers. Tesselator bytecode owns a2MiB process buffer, which must be created at runtime.',
    'changes':['Force AWT and the five observed vertex/buffer classes to runtime, retaining OSHI/JNA runtime policy',
        'Use non-initializing Class.forName for native quad-contract type lookup',
        'Enable exact initialization tracing for JNA.Native/Toolkit/BufferBuilder/Tesselator and force headless builder',
        'Six observed Log4j array-map/logger predicates stay build-time with existing explicit runtime reconfigure'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'process-state-init-provenance-r13.json').write_text(json.dumps(provenance,indent=2))
main(revision='r13',source_revision='r12',runtime_blacklist=False,extra_build_classes=sorted(names),prepare_bootstrap=True,
    extra_runtime_classes=runtime,builder_headless=True,
    extra_image_args=['--trace-class-initialization=com.sun.jna.Native,java.awt.Toolkit,dfh,dfo'])
