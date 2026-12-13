"""Bounded, read-only build progress; never inspects account or world folders."""
from pathlib import Path
import json,re,sys,time

here=Path(__file__).resolve().parent
revision=sys.argv[1]
assert re.fullmatch(r'r\d+',revision)
state=json.loads((here/f'build-{revision}-durable.status.json').read_text())
print(revision,'elapsed_s',round(time.time()-state['started_epoch']),
      'phase',state['phase'],state.get('compiler_phase'),
      'heartbeat_age_s',round(time.time()-state.get('heartbeat_epoch',time.time())))
log=here/f'build-{revision}-durable.serial.log'
if log.exists():
    with log.open('rb') as stream:
        stream.seek(max(0,log.stat().st_size-32768))
        tail=stream.read().decode(errors='replace')
    tail=re.sub(r'\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\[[0-?]*[ -/]*[@-~]','',tail)
    print('log_bytes',log.stat().st_size,'tail_errors',len(re.findall(r'(?m)^Error:',tail)))
    for line in tail.splitlines()[-8:]:
        print(line[:350])
print('checkpoint',(state.get('last_checkpoint')or{}).get('name'))
