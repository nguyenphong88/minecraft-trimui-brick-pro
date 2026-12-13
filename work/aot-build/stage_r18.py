"""Expose strict image-heap error without unbounded application toString formatting."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r17/revision.json').read_text())
diagnostics=json.loads((HERE/'builder-diagnostics/provenance.json').read_text())
diagnostic_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar'
assert file_hash(diagnostic_agent)==diagnostics['agent_sha256']
log=(HERE/'build-r17-durable.serial.log').read_text(errors='replace')
assert 'Image generator watchdog is aborting' in log and 'at cej.toString' in log
agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar'
assert file_hash(agent)==previous['builder_agent_sha256']
provenance={'revision':'r18','base':'r17','failure_log_sha256':file_hash(HERE/'build-r17-durable.serial.log'),
    'failure':'Watchdog exit30: all4 compiler workers recursively formatting a registry collection through cej.toString in ObjectScanner.unsupportedFeatureDuringFieldScan; root diagnostic never printed.',
    'diagnostic_only_transform':diagnostics,
    'fix':'One byte in compiler ObjectScanner.asString default overload changes includeContents true to false; preserves type/hash/field paths without invoking game toString.',
    'unchanged':['Strict image-heap validation','Reachability/object scanning','Watchdog threshold','Early original bootstrap','Signed six-byte spawn policy','Native RAM/cleanup gates'],
    'gameplay_effect':'None from diagnostic agent; builder-only and excluded from app',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'bounded-diagnostics-provenance-r18.json').write_text(json.dumps(provenance,indent=2))
main(revision='r18',source_revision='r17',runtime_blacklist=False,extra_build_classes=previous['extra_build_classes'],
    prepare_bootstrap=True,extra_runtime_classes=previous['extra_runtime_classes'],builder_headless=True,
    builder_agent=agent,builder_diagnostics_agent=diagnostic_agent,extra_image_args=previous['extra_image_args'])
