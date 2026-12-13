"""Keep OSHI/JNA platform-native loading at runtime, after R11 evidence."""
import json
from stage_r5 import HERE,main
from arm_fixture import file_hash
log=(HERE/'build-r11-durable.serial.log').read_text(errors='replace')
assert 'Class initialization of com.sun.jna.platform.win32.Advapi32 failed' in log
assert "Unable to load library 'Advapi32'" in log
selected=[]
for name in ['bootstrap-init-selection-r11.json','dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    selected+=json.loads((HERE/name).read_text())
classes=sorted({r['obfuscated'] for r in selected})
assert not any(n.startswith(('com.sun.jna.','oshi.')) for n in classes)
provenance={'revision':'r12','base':'r11','failure_log_sha256':file_hash(HERE/'build-r11-durable.serial.log'),
    'failure':'Native Image auto-initialized Advapi32 while analyzing the Windows OSHI hardware branch on Linux ARM64',
    'fix':'Initialize com.sun.jna and oshi packages at runtime; OS-dependent native libraries and diagnostics are selected on the real target',
    'nonconflict':'Neither package occurs in the2118 actually initialized registry-bootstrap classes or additional DFU support classes',
    'preserved':'All original OSHI/JNA classes and game JAR bytes, registry bootstrap, quad sharing, auth and memory safety policy',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'os-native-init-provenance-r12.json').write_text(json.dumps(provenance,indent=2))
main(revision='r12',source_revision='r11',runtime_blacklist=False,extra_build_classes=classes,
    prepare_bootstrap=True,extra_runtime_classes=['com.sun.jna','oshi'])
