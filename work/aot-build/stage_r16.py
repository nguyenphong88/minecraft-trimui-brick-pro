"""Use official JDK21 strict image-heap semantics for builder/runtime separation."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r15/revision.json').read_text())
runtime=previous['extra_runtime_classes']+['com.sun.jmx.mbeanserver']
classes=previous['extra_build_classes']
assert not any(name==root or name.startswith(root+'.') for name in classes for root in runtime)
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
assert file_hash(agent)==previous['builder_agent_sha256']
log=(HERE/'build-r15-durable.serial.log').read_text(errors='replace')
assert 'com.sun.jmx.mbeanserver.JavaBeansAccessor caused initialization' in log
provenance={'revision':'r16','base':'r15','failure_log_sha256':file_hash(HERE/'build-r15-durable.serial.log'),
    'traced_owner':'com.sun.jmx.mbeanserver.JavaBeansAccessor -> java.beans.Introspector',
    'strict_image_heap':True,
    'official_semantics':'All classes may be used in the builder; runtime classes start uninitialized in the native process. Object types retained in the image heap must be explicitly build-time enabled.',
    'references':['https://www.graalvm.org/release-notes/JDK_21/',
        'https://www.graalvm.org/jdk21/reference-manual/native-image/overview/Options/'],
    'safety':'Keep existing native/render/AWT/JNA/Beans runtime policies and audit of original registry/DFU build-time classes. Add the traced JMX server owner family to runtime. Strict mode rejects retained objects of runtime classes.',
    'spawn_agent_sha256':file_hash(agent),'game_jar':'Original signed1.16.5 JAR unchanged; only six in-memory spawn-policy bytes transformed at image build',
    'runtime_fixture':'1GiB plus32MiB resident reserve;192/16/arena2/smallNetty/production guard96MiB2s/kernel49',
    'acceptance':'Same five native contracts; menu; first/reloaded world join, motion, saved DataVersion2586, seed/position restoration, no allocation/lowRAM/kernelOOM, group0 and actual frame review',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'strict-heap-provenance-r16.json').write_text(json.dumps(provenance,indent=2))
main(revision='r16',source_revision='r15',runtime_blacklist=False,extra_build_classes=classes,
    prepare_bootstrap=True,extra_runtime_classes=runtime,builder_headless=True,builder_agent=agent,
    extra_image_args=['--strict-image-heap','--trace-class-initialization=java.beans.Introspector,com.sun.jmx.mbeanserver.JavaBeansAccessor'])
