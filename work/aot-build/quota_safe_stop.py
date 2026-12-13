from pathlib import Path
import json,os,time,subprocess
from durable_vm import qmp,checkpoint,atomic_json
p=Path(__file__).resolve().parent
status=p/'build-r27-durable.status.json'
s=json.loads(status.read_text());vm=s['vm'];receipt={'started_epoch':time.time(),'reason':'User quota safety reserve:24percent5h remaining, dropping quickly; stop before below10percent','vm_pid':vm['pid'],'checkpoint_before':s.get('last_checkpoint')}
try:
 saved=checkpoint(vm,'quota-stop-r27');s['last_checkpoint']=saved;s['snapshots']=list(dict.fromkeys(s.get('snapshots',[])+['quota-stop-r27']));receipt['saved_checkpoint']=saved
except Exception as error:receipt['checkpoint_error']=str(error)
finally:
 try:qmp(vm['qmp_port'],'quit',timeout=10);receipt['quit']='QMP quit sent'
 except Exception as error:receipt['quit_error']=str(error)
 s.update(phase='interrupted; quota safety stop; resume checkpoint when quota permits',quota_safety_stop=receipt,controller_stopped_for_quota=True)
 atomic_json(status,s);receipt['completed_epoch']=time.time();atomic_json(p/'quota-safe-stop-r27.json',receipt)
 lease=json.loads((p/'session-safety-lease.json').read_text());lease['expires_epoch']=time.time();atomic_json(p/'session-safety-lease.json',lease)
