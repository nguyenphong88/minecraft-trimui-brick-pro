import json
from stage_r5 import HERE,main
from arm_fixture import file_hash
previous=json.loads((HERE/'minecraft-input-r26/revision.json').read_text())
provenance={'revision':'r27','base':'r26 successful native build; resources/authlib/DFU/Netty PASS','failure':'Own bootstrap test called nonexistent public eba.a(); original BakedQuad exposes protected sprite field d','fix':'Test reads original field d with reflection metadata; game, quad substitution and initialization policies unchanged','r26_native_sha256':'c423659e05b5afef6ff915e56c77dc1b9585f409eda998a2d2844490ec94ed7f','failure_log_sha256':file_hash(HERE/'game-native-contract-bootstrap-r26.log'),'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'quad-test-api-provenance-r27.json').write_text(json.dumps(provenance,indent=2))
main(revision='r27',source_revision='r26',runtime_blacklist=False,extra_build_classes=previous['extra_build_classes'],extra_metadata={'reflect':[{'name':'eba','fields':[{'name':'d'}]}]},prepare_bootstrap=False,runtime_registry=True,extra_runtime_classes=previous['extra_runtime_classes'],builder_headless=True,builder_agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar',builder_diagnostics_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar',extra_image_args=previous['extra_image_args'])
