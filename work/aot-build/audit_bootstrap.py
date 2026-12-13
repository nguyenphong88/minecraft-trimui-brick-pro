"""Select actual host-initialized pinned classes, not a blanket game namespace."""
import json,re,zipfile,subprocess,sys
from stage_r5 import HERE,ROOT,JAVA
from arm_fixture import file_hash
source=HERE/'minecraft-input-r10'
records=json.loads((source/'manifest.json').read_text())
available=set()
for record in records:
    path=source/'jars'/record['name'];assert file_hash(path)==record['sha256']
    with zipfile.ZipFile(path) as jar:
        available.update(n[:-6].replace('/','.') for n in jar.namelist() if n.endswith('.class') and not n.startswith('META-INF/'))
arm='--arm' in sys.argv
init_log=HERE/('game-jvm-trace-contract-bootstrap-host-r11-bootstrap-host.log' if arm else 'bootstrap-host-init.log')
text=init_log.read_text(encoding='utf-8',errors='replace')
if arm:
    result=json.loads((HERE/'game-jvm-trace-contract-bootstrap-host-r11-bootstrap-host-result.json').read_text())
    assert result['completed'] and result['game_exit']==['0']
    expected=json.loads((HERE/'bootstrap-host-contract-r11.json').read_text())['results']['vanilla-order']['ordered_content_sha256']
    assert dict(re.findall(r'(blocks|items|states)=([a-f0-9]{64})',text))==expected
initialized=set(n.replace('/','.') for n in re.findall(r"Initializing '([^']+)'",text))
names=sorted(n for n in initialized & available if not n.startswith('brick.'))
assert 'vm' in names and 'gm' in names and 'buo' in names
assert not any(n.startswith('org.lwjgl.') for n in names)
selection=HERE/'bootstrap-init-selection-r11.json'
selection.write_text(json.dumps([{'official':n,'obfuscated':n} for n in names],indent=2))
cp=str(HERE/'dfu-audit-classes')+';'+str(source/'jars/*')+';'+str(ROOT/'work/hmc.jar')
subprocess.run([JAVA/'java.exe','-cp',cp,'brick.tools.DfuInitAudit',source/'jars',selection,HERE/'bootstrap-init-audit-r11.json'],check=True,stdout=subprocess.PIPE)
audit=json.loads((HERE/'bootstrap-init-audit-r11.json').read_text())
audit['init_source']={'log':init_log.name,'sha256':file_hash(init_log),'architecture':'AArch64 GraalJVM21' if arm else 'Windows AMD64 Java25',
    'native_runtime_acceptance':False,'physical_device':'NOT TESTED'}
(HERE/'bootstrap-init-audit-r11.json').write_text(json.dumps(audit,indent=2))
print('ACTUAL_BOOTSTRAP_INITIALIZED_PINNED_CLASSES',len(names))
print('HAZARDS',len(audit['hazards_requiring_review']))
for h in audit['hazards_requiring_review']:print(h)
