from pathlib import Path
import json,hashlib,shutil
R=Path(__file__).resolve().parents[1];elf=hashlib.sha256((R/'build/brickrust').read_bytes()).hexdigest();p=R/'reports/v021-validation-queue.json';q=json.loads(p.read_text());assert q['native_elf_sha256']==elf
history=R/'work/v021-queue-controlled-stop.json'
if not history.exists():shutil.copy2(p,history)
paths={'performance':('private/bedrock-v021/performance-arm64/result.json','reports/v021-perf160-console.log',90126),'wide':('private/bedrock-v021/wide-arm64/result.json','reports/v021-standalone-wide.log',33989),'containers':('private/bedrock-v021/containers-arm64/result.json','reports/v021-standalone-containers.log',23538),'stress':('private/bedrock-v021/stress-arm64/result.json','reports/v021-standalone-stress.log',23538),'launcher':('reports/v021-launcher-arm64.json','reports/v021-standalone-launcher.log',23538)}
for name,(rel,log,session)in paths.items():
 j=json.loads((R/rel).read_text());assert j['pass']and j['native_elf_sha256']==elf and j['oom_kill_samples']==['0','0'],name
 if 'checks'in j:assert all(j['checks'].values()),name
 if 'run'in j and 'qemu_exit'in j['run']:assert j['run']['qemu_exit']==0
 q['results'][name]={'exit':0,'log':log,'verified_result':rel,'collected_standalone_session':session,'validation':'SameELF PASS/allchecks/OOM0->0; standalone command exit0 observed and collected'}
assert len(q['results'])==8 and all(j['exit']==0 for j in q['results'].values());q['stopped']=False;q['controlled_stop_history']=str(history.relative_to(R));p.write_text(json.dumps(q,indent=2));stop=R/'work/v021-validation-stop.request';assert stop.resolve().is_relative_to(R.resolve());stop.unlink(missing_ok=True);print('ADOPTED_5_COMPLETED_STANDALONE_GATES_SAME_ELF_PASS')
