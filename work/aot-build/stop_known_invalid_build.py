"""Stop only a task VM with explicit Native Image rejection already archived."""
import hashlib,json,re,sys,time
from pathlib import Path
from durable_vm import HERE,qmp

revision=sys.argv[1];assert re.fullmatch(r'r\d+',revision)
status=HERE/('build-'+revision+'-durable.status.json')
deadline=time.monotonic()+45
while True:
    state=json.loads(status.read_text())
    if state['phase']!='saving-checkpoint':break
    if time.monotonic()>deadline:raise RuntimeError('Checkpoint is still saving; leave VM untouched')
    time.sleep(2)
log=Path(state['vm']['serial'])
text=log.read_text(errors='replace')
assert "Error: An object of type '" in text and 'was found in the image heap' in text
types=sorted(set(re.findall(r"An object of type '([^']+)'",text)))
assert types and state.get('last_checkpoint')
archive=Path(state['vm']['archive'])
assert archive.resolve()==(HERE/('build-'+revision+'.cpio.gz')).resolve()
with archive.open('rb') as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==state['archive_sha256']
before=qmp(state['vm']['qmp_port'],'query-status')
qmp(state['vm']['qmp_port'],'quit')
receipt={'epoch':time.time(),'revision':revision,'vm_pid':state['vm']['pid'],'action':'QMP quit',
    'reason':'Explicit strict-image-heap rejection captured. No valid ELF can result; stop redundant error output and keep the latest checkpoint and complete inputs/logs.',
    'compiler_exit':'NOT OBSERVED; VM stopped after explicit validation errors','unsupported_types':types,
    'retained_checkpoint':state['last_checkpoint'],'status_before':before,'archive_sha256':state['archive_sha256']}
(HERE/('cancel-'+revision+'-after-known-errors.json')).write_text(json.dumps(receipt,indent=2))
print('KNOWN_INVALID_NATIVE_BUILD_STOPPED',revision,'REJECTED_TYPES',len(types))
