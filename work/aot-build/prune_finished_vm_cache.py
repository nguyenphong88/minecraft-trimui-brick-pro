"""Reclaim only R9/R10 compiler snapshots after verified outputs were retained."""
import hashlib,json,time
from pathlib import Path
HERE=Path(__file__).resolve().parent
receipt=HERE/'finished-vm-cache-prune-r9-r10.json'
assert not receipt.exists()
rows=[]
for revision in ['r9','r10']:
    state=json.loads((HERE/('build-'+revision+'-durable.status.json')).read_text())
    assert state['phase'] in ['native-contract-failed','complete']
    flat=Path(state['flat_output_disk']).resolve()
    assert flat.parent==(HERE/'sd-fixture').resolve() and flat.is_file()
    artifacts=HERE/('artifacts-'+revision)
    for record in json.loads((artifacts/'manifest.json').read_text()):
        with (artifacts/record['name']).open('rb') as stream:
            assert hashlib.file_digest(stream,'sha256').hexdigest()==record['sha256']
    target=Path(state['vm']['disk']).resolve()
    assert target==(HERE/'sd-fixture'/('build-'+revision+'-durable.qcow2')).resolve()
    rows.append({'deleted_generated_cache':str(target),'bytes':target.stat().st_size,
        'retained_flat_output':str(flat),'retained_artifacts':str(artifacts)})
receipt.write_text(json.dumps({'epoch':time.time(),'operation':'planned','files':rows},indent=2))
for row in rows:Path(row['deleted_generated_cache']).unlink()
receipt.write_text(json.dumps({'epoch':time.time(),'operation':'completed','files':rows},indent=2))
print('GENERATED_COMPILER_CACHE_PRUNED_BYTES',sum(r['bytes'] for r in rows))
