"""Remove only stopped, superseded r11-r13 generated VM disks; retain all inputs/logs."""
from pathlib import Path
import hashlib,json,shutil,time
HERE=Path(__file__).resolve().parent
root=HERE.resolve();records=[]
latest=json.loads((HERE/'build-r14-durable.status.json').read_text())
assert latest['phase'].startswith('build-failed') and latest['last_checkpoint']['name']=='diagnostic-failure'
assert Path(latest['disk']).is_file() and (HERE/'cancel-r14-after-failure.json').is_file()
before=shutil.disk_usage(root).free
for revision in ['r11','r12','r13']:
    state=json.loads((HERE/('build-'+revision+'-durable.status.json')).read_text())
    stopped=json.loads((HERE/('cancel-'+revision+'-after-failure.json')).read_text())
    assert state['phase'].startswith('build-failed') and stopped['action']=='QMP quit'
    assert stopped['vm_pid']==state['vm']['pid']
    disk=(HERE/'sd-fixture'/('build-'+revision+'-durable.qcow2')).resolve()
    assert disk.is_relative_to(root/'sd-fixture') and disk==Path(state['disk']).resolve()
    archive=HERE/('build-'+revision+'.cpio.gz')
    with archive.open('rb') as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==state['archive_sha256']
    log=HERE/('build-'+revision+'-durable.serial.log')
    with log.open('rb') as stream:log_sha=hashlib.file_digest(stream,'sha256').hexdigest()
    if disk.exists():
        size=disk.stat().st_size;disk.unlink()
        records.append({'revision':revision,'removed_generated_disk':str(disk),'bytes':size,'retained_log_sha256':log_sha,'retained_archive_sha256':state['archive_sha256']})
receipt={'epoch':time.time(),'removed':records,'retained_latest_diagnostic':'r14',
    'free_before':before,'free_after':shutil.disk_usage(root).free,
    'scope':'Only generated stopped VM disks; all source JARs, archives, logs, native artifacts and physical SD untouched'}
(HERE/'superseded-failed-vm-cache-prune.json').write_text(json.dumps(receipt,indent=2))
print('SUPERSEDED_FAILED_VM_CACHE_PRUNED',sum(r['bytes'] for r in records),'FREE',receipt['free_after'])
