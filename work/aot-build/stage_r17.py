"""Force original bootstrap order before strict-heap analysis reaches world metadata."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r16/revision.json').read_text())
log=(HERE/'build-r16-durable.serial.log').read_text(errors='replace')
assert 'Class initialization of brx failed' in log and 'brx.f' in log
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
assert file_hash(agent)==previous['builder_agent_sha256']
provenance={'revision':'r17','base':'r16','failure_log_sha256':file_hash(HERE/'build-r16-durable.serial.log'),
    'failure':'Strict mode defers explicit initializers. Reflection metadata first initialized brx, creating brx->gm->ayd->gf->brx codec cycle before original bootstrap.',
    'fix':'NativeBootstrapFeature.duringSetup forces original PreparedBootstrap (DFU then vm.a and registry goldens) before metadata/analysis reachability.',
    'feature_source_sha256':file_hash(HERE/'src/NativeBootstrapFeature.java'),
    'strict_image_heap':True,'native_states':'All previous runtime policies retained; no JNA/AWT/render/Beans native object is permitted into the image heap',
    'original_game':'JAR/signers unchanged; same six in-memory spawn-policy byte edits through pinned build-only agent',
    'runtime_fixture':'1GiB plus32MiB reserve;192/16/arena2/smallNetty/actual guard96MiB2s/kernel49',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'early-bootstrap-provenance-r17.json').write_text(json.dumps(provenance,indent=2))
main(revision='r17',source_revision='r16',runtime_blacklist=False,extra_build_classes=previous['extra_build_classes'],
    prepare_bootstrap=True,extra_runtime_classes=previous['extra_runtime_classes'],builder_headless=True,builder_agent=agent,
    extra_image_args=['--strict-image-heap','--features=brick.nativegame.NativeBootstrapFeature',
        '--trace-class-initialization=java.beans.Introspector,com.sun.jmx.mbeanserver.JavaBeansAccessor'])
