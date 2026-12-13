"""Finite, task-scoped background entry point. No services or startup tasks."""
from pathlib import Path
import json,os,runpy,sys,time,traceback

HERE=Path(__file__).resolve().parent
JOBS={'checkpoint':'test_vm_checkpoint.py','build':'build_durable.py','build-r3':'build_r3.py','build-r4':'build_r4.py','build-r5':'build_r5.py','build-r6':'build_r6.py','build-r7':'build_r7.py','build-r8':'build_r8.py','build-r9':'build_r9.py','world-r4':'wait_world_r4.py'}
JOBS.update({'menu-r9':'test_r9_menu.py','build-r10':'build_r10.py'})
JOBS['world-r10-pools']='test_r10_small_world.py'
JOBS['world-r10-160']='test_r10_160_world.py'
JOBS['world-r10-gc192']='test_r10_gc_world.py'
JOBS['build-r11']='build_r11.py'
JOBS['build-r12']='build_r12.py'
JOBS['build-r13']='build_r13.py'
JOBS['build-r14']='build_r14.py'
JOBS['build-r15']='build_r15.py'
JOBS['build-r16']='build_r16.py'
JOBS['build-r17']='build_r17.py'
JOBS['build-r18']='build_r18.py'
JOBS['build-r19']='build_r19.py'
JOBS['build-r20']='build_r20.py'
JOBS['build-r21']='build_r21.py'
JOBS['build-r22']='build_r22.py'
JOBS['build-r23']='build_r23.py'
JOBS['build-r24']='build_r24.py'
JOBS['build-r25']='build_r25.py'
JOBS['build-r26']='build_r26.py'
JOBS['build-r27']='build_r27.py'
JOBS['build-r28']='build_r28.py'
JOBS['compact23-probe']='probe_compacting23.py'
JOBS['compact23-probe-retry']='probe_compacting23_retry.py'
JOBS['compact23-probe-gnu']='probe_compacting23_gnu.py'
JOBS['compact23-probe-gnu2']='probe_compacting23_gnu2.py'
JOBS['r27-h176y8-world']='test_r27_h176y8_world.py'
JOBS['r27-h176-wait90']='test_r27_h176_wait90.py'
JOBS['r27-h192y8-world']='test_r27_h192y8_sep_world.py'
JOBS['r26-diagnostic-world']='test_r26_diagnostic_world.py'
JOBS['r26-h160-world']='test_r26_h160_world.py'
JOBS['r26-h176y8-world']='test_r26_h176y8_world.py'
JOBS['spawn-reference']='test_spawn_reference.py'
JOBS['spawn-agent-reference']='test_spawn_reference.py'
JOBS['spawn-agent-reference2']='test_spawn_reference.py'
if len(sys.argv)!=2 or sys.argv[1] not in JOBS:raise SystemExit(64)
job=sys.argv[1]
log=(HERE/('background-'+job+'.log')).open('a',encoding='utf-8',buffering=1)
sys.stdout=log;sys.stderr=log
state=HERE/('background-'+job+'.json')
record={'job':job,'pid':os.getpid(),'started_epoch':time.time(),'status':'running'}
state.write_text(json.dumps(record,indent=2))
os.chdir(HERE.parents[1])
sys.argv=[str(HERE/JOBS[job])]
try:
    runpy.run_path(sys.argv[0],run_name='__main__')
except BaseException:
    traceback.print_exc();record['status']='failed'
else:record['status']='complete'
record['ended_epoch']=time.time();state.write_text(json.dumps(record,indent=2));log.flush()
