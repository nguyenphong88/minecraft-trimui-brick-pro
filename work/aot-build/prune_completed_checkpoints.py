"""Remove only obsolete generated VM checkpoints, retaining verified outputs."""
import hashlib,json,time
from pathlib import Path

HERE=Path(__file__).resolve().parent
items=[('r2','build-durable.qcow2','build-durable-final-1795837214.raw'),
       ('r3','build-r3-durable.qcow2','build-r3-durable-final-1795855366.raw'),
       ('r4','build-r4-durable.qcow2','build-r4-durable-final-1795858573.raw')]
active=json.loads((HERE/'build-r9-durable.status.json').read_text())
current=Path(active['vm']['disk']).resolve()
receipt=[]
for rev,disk,flat in items:
    folder=HERE/('artifacts-'+rev)
    for record in json.loads((folder/'manifest.json').read_text()):
        with (folder/record['name']).open('rb') as stream:
            assert hashlib.file_digest(stream,'sha256').hexdigest()==record['sha256']
    target=(HERE/'sd-fixture'/disk).resolve()
    assert target.parent==(HERE/'sd-fixture').resolve() and target!=current
    assert (HERE/'sd-fixture'/flat).is_file()
    receipt.append({'revision':rev,'deleted_generated_checkpoint':str(target),
                    'bytes':target.stat().st_size,'retained_artifacts':str(folder),
                    'retained_final_disk':flat})
report=HERE/'completed-checkpoint-prune.json'
assert not report.exists()
report.write_text(json.dumps({'epoch':time.time(),'operation':'planned','files':receipt},indent=2))
for row in receipt:
    Path(row['deleted_generated_checkpoint']).unlink()
report.write_text(json.dumps({'epoch':time.time(),'operation':'completed','files':receipt},indent=2))
print('OBSOLETE_GENERATED_CHECKPOINTS_PRUNED_BYTES',sum(r['bytes'] for r in receipt))
