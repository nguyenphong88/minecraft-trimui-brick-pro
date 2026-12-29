from pathlib import Path
import subprocess,sys,time,json,hashlib
def digest():return hashlib.sha256(Path('build/brickrust').read_bytes()).hexdigest()
elf=digest()
for name in sys.argv[1:]:
 if Path('work/v044-validation-stop.request').exists() or digest()!=elf:raise SystemExit('stop')
 print('START',name,flush=True)
 start=time.monotonic()
 with open('reports/v044-'+name+'-runner.txt','wb')as log:
  proc=subprocess.run([sys.executable,'-B','-X','utf8','scripts/test_v044_'+name+'.py'],stdout=log,stderr=subprocess.STDOUT)
 print(name,proc.returncode,round(time.monotonic()-start,1),flush=True)
 if proc.returncode:print(Path('reports/v044-'+name+'-runner.txt').read_text(errors='replace')[-420:],flush=True)

 if proc.returncode:raise SystemExit(proc.returncode)
