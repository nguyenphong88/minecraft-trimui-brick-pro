import json,subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent
policy=['--revision','r26','--heap-mib','192','--new-mib','16','--malloc-arenas','2','--supervised','--small-netty-pools','--kernel49']
subprocess.run([sys.executable,p/'test_minecraft.py',*policy,'--quit-menu','--seconds','600','--label','r26-diagnostic'],check=True)
r=json.loads((p/'game-native-menu-exit-r26-diagnostic-result.json').read_text())
if r['game_exit']==['0'] and not r['allocation_failure_seen'] and not r['low_system_memory_stop_seen']:
 subprocess.run([sys.executable,p/'test_minecraft.py',*policy,'--world','--reload-world','--seconds','1800','--label','r26-diag-world'],check=True)
