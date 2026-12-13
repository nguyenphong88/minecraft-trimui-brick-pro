"""Refresh local test evidence without promoting an unfinished hardware claim."""
from datetime import datetime,timezone,timedelta
import json
from pathlib import Path

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]


def main():
    target=ROOT/'outputs/AOT-TEST-MATRIX.json'
    old=json.loads(target.read_text())
    generated=('Minecraft 1.16.5 full AOT','Minecraft full AOT','Native Minecraft GPU','JVM metadata trace',
        'Minecraft Java1.16.5 r4','Native contract-','Native menu-exit-r4-','Native world-r4-','Physical TG4040 AOT')
    tests=[t for t in old['tests'] if not t['check'].startswith(generated)]
    client=next(r for r in json.loads((HERE/'artifacts-r4/manifest.json').read_text()) if r['name']=='minecraft-native')
    tests.append({'check':'Minecraft Java1.16.5 r4 -O2 AArch64 native executable','status':'BUILD PASS / HASH VERIFIED',
        'client':client,'build_ram_mib':12288,'build_seconds':2542,'runtime_requirement':'Measured separately; compiler RAM is not runtime RAM',
        'evidence':'work/aot-build/build-r4-durable.serial.log'})
    for label in ['contract-resources-r4','contract-authlib-json-r4','menu-exit-r4-icu192','menu-exit-r4-icu160',
            'world-r4-icu192-world','world-r4-icu160-progress','world-r4-h192-y16-a2']:
        path=HERE/('game-native-'+label+'-result.json')
        result=json.loads(path.read_text()) if path.exists() else None
        status='IN PROGRESS' if result is None else 'PASS' if result['completed'] and result['game_exit'] in (['0'],['0','0']) else 'FAIL'
        if label.startswith('world') and result and not (result.get('world_reload_joined') and result.get('saved_level_and_region_present')):status='FAIL'
        tests.append({'check':'Native '+label,'status':status,'result':result,'evidence':str(path.relative_to(ROOT))})
    tests.append({'check':'Physical TG4040 AOT GPU/ALSA/input/OSK/world/performance/return','status':'NOT TESTED',
        'model':'Trimui Brick Pro TG4040','firmware_reference':'Stockv1.1.1-20260717; Linux4.9.191; glibc2.33',
        'boot_path':'/mnt/SDCARD/Apps/MinecraftJava/launch.sh','physical_sd_writes_this_session':False})
    matrix={'observed_at':datetime.now(timezone(timedelta(hours=7))).isoformat(),'tests':tests,
        'fixture_correction':'Identical Mesa SONAME/version files are symlinks, removing82609960bytes of redundant RAM-backed files; no game/RAM guard bypass',
        'historical_r4_failures':['game-native-menu-exit-r4-result.json: heap288MiB, lowRAM stop125, fixture duplicates present',
            'game-native-menu-exit-r4-diag192-result.json: missing ICU Unicode data, exit255, fixture duplicates present'],
        'current_checkpoint':'AOT-CHECKPOINT-2026-11-28.txt'}
    target.write_text(json.dumps(matrix,indent=2))
    state_path=HERE/'STATUS.json';state=json.loads(state_path.read_text())
    state['active_build'].update(compiler_result='BUILD PASS r4 -O2; native ELF verified',client=client,
        menu_result='game-native-menu-exit-r4-icu192-result.json',world_result='game-native-world-r4-h192-y16-a2-result.json',
        runtime_corrections=['External unmodified ICU66.1 data via existing ICU property','heap192MiB / initial32MiB',
            'Deduplicate fixture-only Mesa file bytes as symlinks; physical Stock files unchanged'])
    state['latest_test_matrix']=str(target.relative_to(ROOT));state['observed_at']=matrix['observed_at']
    state['current_native_world_test']={'session_id':58040,'result':'game-native-world-r4-h192-y16-a2-result.json',
        'log':'game-native-world-r4-h192-y16-a2.log','configuration':'r4 / ICU external / heap192MiB / young16MiB / MALLOC_ARENA_MAX2 / 1GiB / production supervisor / kernel49 / default demo world save+reload / 1800s per launch',
        'note':'Do not duplicate this active test. Old blind160 VM26248 explicitly stopped (cancel-r4-icu160-blind.json); heap160 independently proven OOM in level init. New hook retries Play and emits spawn progress; awk called through BusyBox.',
        'next_if_pass':['Review menu/world/reloaded images','Integrate tested MaxNewSize and allocator env in launcher; rebuild/check exec agent',
            'Run menu with exact final flags','Update package_aot.py gates to chosen menu/world result and flags',
            'Create visual-review-r4.json only after viewing images; package_aot.py then ZIP CRC/hash validation'],
        'release_state':'No AOT ZIP yet. package_aot.py currently pins heap192 and expects visual-review file, not yet present.'}
    state_path.write_text(json.dumps(state,indent=2))
    print('R4_EVIDENCE_REFRESHED',[(t['check'],t['status']) for t in tests[-5:]])


if __name__=='__main__':main()
