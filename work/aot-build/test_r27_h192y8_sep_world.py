import subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent
subprocess.run([sys.executable,p/'test_minecraft.py','--revision','r27','--heap-mib','192','--new-mib','8','--separate-young-gc','--malloc-arenas','2','--supervised','--small-netty-pools','--kernel49','--world','--reload-world','--world-ready-wait-seconds','90','--seconds','900','--label','r27-h192y8-s90-world'],check=True)
