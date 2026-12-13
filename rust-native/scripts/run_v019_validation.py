
from pathlib import Path
import concurrent.futures,subprocess,sys,time,json,hashlib,threading
R=Path(__file__).resolve().parents[1];STOP=R/'work/v019-validation-stop.request';OUT=R/'reports/v019-validation-queue.json';lock=threading.Lock();results={};elf=hashlib.sha256((R/'build/brickrust').read_bytes()).hexdigest()
if '--resume'in sys.argv and OUT.exists():
 old=json.loads(OUT.read_text());assert old['native_elf_sha256']==elf,'Resume ELF mismatch';results={n:v for n,v in old['results'].items()if v['exit']==0}
names=['core','launcher','life','hand_animation','wide','newlogic','containers','actual_migration','economy','visual','review','content','migration13','newhands','objects']
def task(n):
 with lock:
  if STOP.exists()or n in results:return
  assert hashlib.sha256((R/'build/brickrust').read_bytes()).hexdigest()==elf,'ELF mutated during gates'
 script='v019_test_objects.py'if n=='objects'else'test_v019_'+n+'.py';log=R/('reports/v019-validation-'+n+'.log');start=time.time()
 with log.open('wb') as f:
  p=subprocess.Popen([sys.executable,'-B',str(R/'scripts'/script)],cwd=R,stdout=f,stderr=subprocess.STDOUT)
  code=p.wait() # Each harness owns an explicit QEMU and guest watchdog deadline.
 with lock:
  results[n]={'exit':code,'seconds':round(time.time()-start,2),'log':str(log.relative_to(R))};OUT.write_text(json.dumps({'native_elf_sha256':elf,'results':results,'total':len(names),'concurrency':2,'stopped':STOP.exists()},indent=2));print(n,code,flush=True)
  if code:STOP.write_text('Automatic safe queue stop after failed gate '+n+'; collect active bounded gate before retry.\n')
assert not STOP.exists(),'Clear stop request only after resolving recorded failure'
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:list(pool.map(task,names))
assert len(results)==len(names) and all(r['exit']==0 for r in results.values()),'Validation incomplete or failed; NOT READY'
print('ALL_15_SAME_ELF_GATES_PASS',flush=True)
