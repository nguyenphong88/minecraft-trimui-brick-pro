"""Quit only a verified failed build after its diagnostic checkpoint exists."""
import hashlib,json,re,sys,time
from pathlib import Path
from durable_vm import HERE,qmp
revision=sys.argv[1];assert re.fullmatch(r'r\d+',revision)
state=json.loads((HERE/('build-'+revision+'-durable.status.json')).read_text())
assert state['phase'].startswith('build-failed') and state['build_exit']!=0
assert state['last_checkpoint']['name']=='diagnostic-failure'
assert Path(state['vm']['archive']).resolve()==(HERE/('build-'+revision+'.cpio.gz')).resolve()
with Path(state['vm']['archive']).open('rb') as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==state['archive_sha256']
result=qmp(state['vm']['qmp_port'],'query-status')
qmp(state['vm']['qmp_port'],'quit')
(HERE/('cancel-'+revision+'-after-failure.json')).write_text(json.dumps({
    'epoch':time.time(),'revision':revision,'vm_pid':state['vm']['pid'],'status_before':result,
    'reason':'Failed native build; diagnostic checkpoint and all inputs/logs retained','action':'QMP quit'},indent=2))
print('FAILED_DIAGNOSTIC_VM_QUIT',revision)
