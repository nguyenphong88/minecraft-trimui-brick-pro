import json,subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent
policy=['--revision','r27','--heap-mib','176','--new-mib','8','--malloc-arenas','2','--supervised','--small-netty-pools','--kernel49']
subprocess.run([sys.executable,p/'test_minecraft.py',*policy,'--quit-menu','--seconds','900','--label','r27-h176y8-wait90'],check=True)
r=json.loads((p/'game-native-menu-exit-r27-h176y8-wait90-result.json').read_text())
if r['game_exit']==['0'] and not r['allocation_failure_seen'] and not r['low_system_memory_stop_seen']:
 subprocess.run([sys.executable,p/'test_minecraft.py',*policy,'--world','--world-ready-wait-seconds','90','--reload-world','--seconds','900','--label','r27-h176y8-wait90-world'],check=True)
