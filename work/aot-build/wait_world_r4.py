"""Finite continuation of this build: run fresh native world QA after menu exit0.

No release ZIP is generated here: actual captured menu/world images still need
review. No account files, existing worlds or physical SD devices are accessed.
"""
from pathlib import Path
import json,subprocess,sys,time
from durable_vm import atomic_json

HERE=Path(__file__).resolve().parent
STATUS=HERE/'world-r4.status.json'


def main():
    state={'phase':'waiting-for-r4-menu','started_epoch':time.time()};atomic_json(STATUS,state)
    deadline=time.monotonic()+4*3600
    while time.monotonic()<deadline:
        source=HERE/'build-r4-durable.status.json'
        if source.exists():
            build=json.loads(source.read_text())
            if build.get('phase')=='complete':
                result=build['runtime_menu_result']
                if result.get('game_exit')!=['0'] or not result.get('completed'):
                    state.update(phase='menu-failed-no-world-launched',result=result);atomic_json(STATUS,state);return
                break
            if build.get('phase')=='native-contract-failed' or 'failed' in build.get('phase',''):
                state.update(phase='build-or-contract-failed-no-world-launched',build_phase=build['phase']);atomic_json(STATUS,state);return
        time.sleep(2)
    else:raise RuntimeError('Build continuation deadline; inspect live build before restarting')
    target=HERE/'game-native-world-r4-world-result.json'
    if target.exists():raise RuntimeError('World fixture result already exists; do not overwrite evidence')
    state.update(phase='running-native-1gib-save-reload',started_world_epoch=time.time());atomic_json(STATUS,state)
    subprocess.run([sys.executable,HERE/'test_minecraft.py','--revision','r4','--world','--reload-world',
        '--supervised','--kernel49','--seconds','1800','--label','r4-world'],check=True,stdout=sys.stdout,stderr=sys.stderr)
    result=json.loads(target.read_text())
    passed=(result['game_exit']==['0','0'] and result['world_joined'] and result['world_save_started']
        and result['saved_level_and_region_present'] and result['world_reload_joined']
        and result['world_reload_exit']==['0'] and result.get('app_group_remaining')==['0','0']
        and result['kernel49_syscall_filter'] and result['sd_base_unchanged'])
    state.update(phase='world-results-ready-for-image-review' if passed else 'world-test-failed',
        result=result,completed_epoch=time.time());atomic_json(STATUS,state)
    print('NATIVE_WORLD_QA_RECORDED',state['phase'],'physical device NOT TESTED',flush=True)


if __name__=='__main__':main()
