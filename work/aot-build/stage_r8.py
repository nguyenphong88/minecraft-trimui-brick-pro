import json
from stage_r5 import main,HERE
audit=json.loads((HERE/'dfu-init-static-audit.json').read_text())
assert len(audit['classes'])==211 and 'reviewed_mitigation' in audit
records=json.loads((HERE/'dfu-init-class-selection.json').read_text())
main(revision='r8',source_revision='r7',runtime_blacklist=False,extra_build_classes=sorted({r['obfuscated'] for r in records}))
