from pathlib import Path
import json,time,sys
p=Path(__file__).resolve().parent
minutes=int(sys.argv[1]) if len(sys.argv)>1 else 15
assert 1<=minutes<=20
state={'armed':True,'renewed_epoch':time.time(),'expires_epoch':time.time()+minutes*60,'scope':'E:/casino-99/minecraft-trimui-brick-pro','quota_policy':'Stop all task VMs/controllers before remaining5h or weekly falls below10%; agent checks usage tool; independent lease expires when agent absent'}
f=p/'session-safety-lease.json';tmp=f.with_suffix('.tmp');tmp.write_text(json.dumps(state,indent=2));tmp.replace(f);print('SESSION_SAFETY_LEASE_RENEWED_MINUTES',minutes)
