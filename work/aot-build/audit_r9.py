import json,re,subprocess
from stage_r5 import HERE,ROOT,JAVA
from arm_fixture import file_hash
source=HERE/'minecraft-input-r8'
for record in json.loads((source/'manifest.json').read_text()):assert file_hash(source/'jars'/record['name'])==record['sha256']
log=(HERE/'build-r8-durable.serial.log').read_text(errors='replace')
names=sorted(set(re.findall(r'^\s*([\w.$]+) was unintentionally initialized at build time',log,re.M)))
print('UNINTENDED_CLASS_COUNT',len(names))
assert len(names)==168
for name in names:
    assert name.startswith(('com.google.common.','com.google.gson.','org.apache.logging.log4j.','io.netty.util.')) or name in ['afa','afd','afm','cx','k','md','ms','mt','mu','nn','nr','nu','nu$1','nu$2','nx','ob','of','q','vk']
selected=HERE/'dfu-support-init-selection-r9.json'
selected.write_text(json.dumps([{'official':n,'obfuscated':n} for n in names],indent=2))
classes=HERE/'dfu-audit-classes'
cp=str(source/'jars/*')+';'+str(ROOT/'work/hmc.jar')
subprocess.run([JAVA/'javac.exe','--release','17','-cp',cp,'-d',classes,HERE/'src/DfuInitAudit.java'],check=True)
subprocess.run([JAVA/'java.exe','-cp',str(classes)+';'+cp,'brick.tools.DfuInitAudit',source/'jars',selected,HERE/'dfu-support-init-audit-r9.json'],check=True)
print('EXACT_R8_UNINTENDED_CLASSES_SELECTED',len(names))
