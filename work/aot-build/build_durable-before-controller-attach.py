"""Resume-safe private build. Run via run_background.py with direct VM log files."""
from pathlib import Path
import json,os,re,subprocess,sys,time
from durable_vm import HERE,QEMU_IMG,atomic_json,launch,qmp,checkpoint,delete_checkpoint
from build_disk import extract
from arm_fixture import file_hash

REVISION=os.environ.get('BRICK_AOT_REVISION','r2')
if REVISION not in ('r2','r3','r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25'):raise ValueError('Unsupported build revision')
PREFIX=HERE/('build-durable' if REVISION=='r2' else 'build-'+REVISION+'-durable')
STATUS=PREFIX.with_suffix('.status.json')


def log(message):
    print(message,flush=True)


def main():
    if (HERE/('cancel-'+REVISION+'-after-known-errors.json')).exists():
        raise RuntimeError('This input was explicitly rejected by Native Image and stopped; stage a new revision, do not resume it')
    archive=HERE/('build-'+REVISION+'.cpio.gz')
    if not archive.exists():raise RuntimeError('Missing pinned r2 build initramfs')
    inputs=HERE/('minecraft-input-'+REVISION)/'manifest.json'
    for record in json.loads(inputs.read_text()):
        assert file_hash(inputs.parent/'jars'/record['name'])==record['sha256']
    assets=json.loads((HERE/'sd-fixture/manifest.json').read_text())
    base=HERE/'sd-fixture'/assets['disk'];assert file_hash(base)==assets['sha256']
    disk=HERE/'sd-fixture'/(PREFIX.name+'.qcow2')
    prior=json.loads(STATUS.read_text()) if STATUS.exists() else {}
    if prior.get('phase')=='complete':
        log('DURABLE_BUILD_ALREADY_COMPLETED');return
    if prior.get('vm'):
        try:
            active=qmp(prior['vm']['qmp_port'],'query-status',timeout=2)
        except (OSError,ValueError,RuntimeError):active=None
        if active:
            log('DURABLE_VM_ALREADY_ACTIVE; leaving the existing controller in charge');return
    if not disk.exists():
        subprocess.run([QEMU_IMG,'create','-f','qcow2','-F','raw','-b',base,disk],
            check=True,stdout=sys.stdout,stderr=sys.stderr)
    restore=(prior.get('last_checkpoint') or {}).get('name')
    if restore and prior.get('archive_sha256')!=file_hash(archive):
        raise RuntimeError('Checkpoint initramfs differs; refusing an unsafe restore')
    state={'phase':'starting','started_epoch':time.time(),'restored_from':restore,
        'archive_sha256':file_hash(archive),'disk':str(disk),
        'last_checkpoint':prior.get('last_checkpoint'),'snapshots':prior.get('snapshots',[])}
    atomic_json(STATUS,state)
    serial_path=PREFIX.with_suffix('.serial.log')
    log_offset=serial_path.stat().st_size if serial_path.exists() else 0
    build_started=bool(restore)
    process,vm=launch(PREFIX,archive,disk,restore=restore)
    state.update(vm=vm,phase='building');atomic_json(STATUS,state)
    serial=Path(vm['serial']);next_save=time.monotonic()+120
    last_phase=None
    while process.poll() is None:
        text=serial.read_bytes()[log_offset:].decode(errors='replace') if serial.exists() else ''
        build_started=build_started or ('AOT_'+REVISION.upper()+'_BUILD_START') in text
        phases=re.findall(r'\[([1-8])/8\]',text)
        phase=phases[-1] if phases else 'toolchain'
        state.update(phase='building',compiler_phase=phase,heartbeat_epoch=time.time(),serial_bytes=len(text))
        atomic_json(STATUS,state)
        if 'AOT_DISK_ARTIFACTS_WRITTEN' in text:break
        ended=re.findall('AOT_'+REVISION.upper()+r'_BUILD_EXIT=(\d+)',text)
        if ended and ended[-1]!='0':
            state['phase']='build-failed; preserving VM and checkpoint'
            state['build_exit']=int(ended[-1]);atomic_json(STATUS,state)
            saved=checkpoint(vm,'diagnostic-failure');state['last_checkpoint']=saved
            atomic_json(STATUS,state)
            raise RuntimeError('Native Image failed; guest retained for diagnosis')
        should_save=(time.monotonic()>=next_save or phase in ['7','8'] and phase!=last_phase)
        if should_save and build_started and not ended:
            previous=state.get('last_checkpoint') or {}
            name='checkpoint-b' if previous.get('name')=='checkpoint-a' else 'checkpoint-a'
            state['phase']='saving-checkpoint';state['checkpoint_started_epoch']=time.time();atomic_json(STATUS,state)
            try:
                if name in state['snapshots']:delete_checkpoint(vm,name)
                saved=checkpoint(vm,name)
            except (OSError,ValueError,RuntimeError) as error:
                state['checkpoint_error']=str(error);log('CHECKPOINT_ERROR '+str(error))
                if process.poll() is not None:break
            else:
                saved['compiler_phase']=phase
                state['last_checkpoint']=saved
                state['snapshots']=list(dict.fromkeys(state['snapshots']+[name]))
                state.pop('checkpoint_error',None)
                log('DURABLE_CHECKPOINT_SAVED '+name)
            atomic_json(STATUS,state)
            next_save=time.monotonic()+600
        last_phase=phase
        time.sleep(2)
    try:code=process.wait(timeout=120)
    except subprocess.TimeoutExpired:
        state['phase']='guest-finished-but-not-powered-off';atomic_json(STATUS,state)
        raise RuntimeError('Guest did not power off; retained for diagnosis')
    text=serial.read_bytes()[log_offset:].decode(errors='replace')
    if code!=0 or 'AOT_DISK_ARTIFACTS_WRITTEN' not in text:
        state.update(phase='interrupted; restart this job to resume checkpoint',qemu_exit=code)
        atomic_json(STATUS,state);raise RuntimeError('VM interrupted before verified output')
    state['phase']='extracting-verified-artifacts';atomic_json(STATUS,state)
    raw=HERE/'sd-fixture'/(PREFIX.name+'-final-'+str(int(time.time()))+'.raw')
    subprocess.run([QEMU_IMG,'convert','-O','raw',disk,raw],check=True,stdout=sys.stdout,stderr=sys.stderr)
    extract(raw,HERE/('artifacts-'+REVISION))
    state.update(phase='preparing-native-runtime-sd',flat_output_disk=str(raw));atomic_json(STATUS,state)
    # These are disposable, account-free fixtures. Their exit is not hardware acceptance.
    revision_args=[] if REVISION=='r2' else ['--revision',REVISION]
    steps=[('prepare_native_disk.py',revision_args)]
    prepared_dfu=REVISION in ['r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25']
    if REVISION in ['r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25']:
        for contract in ['resources','authlib-json']+(['dfu'] if prepared_dfu else [])+(['netty-local'] if REVISION in ['r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25'] else [])+(['bootstrap'] if REVISION in ['r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25'] else []):
            policy=['--heap-mib','192','--new-mib','16','--malloc-arenas','2','--small-netty-pools','--kernel49'] if REVISION in ['r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25'] else []
            steps.append(('test_minecraft.py',revision_args+policy+['--contract',contract,'--seconds',('180' if contract in ['dfu','bootstrap'] else '90'),'--label',REVISION]))
    final_policy=['--heap-mib','192','--new-mib','16','--malloc-arenas','2','--supervised','--kernel49'] if prepared_dfu else []
    if REVISION in ['r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25']:final_policy+=['--small-netty-pools']
    steps.append(('test_minecraft.py',revision_args+final_policy+['--quit-menu','--seconds',('600' if prepared_dfu else '360'),'--label',('durable' if REVISION=='r2' else REVISION)]))
    for script,arguments in steps:
        subprocess.run([sys.executable,str(HERE/script),*arguments],check=True,stdout=sys.stdout,stderr=sys.stderr)
        if '--contract' in arguments:
            contract=arguments[arguments.index('--contract')+1]
            check=json.loads((HERE/('game-native-contract-'+contract+'-'+REVISION+'-result.json')).read_text())
            if check['game_exit']!=['0']:
                state.update(phase='native-contract-failed',contract=contract,result=check);atomic_json(STATUS,state)
                raise RuntimeError('Full native image contract failed: '+contract)
    result=HERE/('game-native-menu-exit-'+('durable' if REVISION=='r2' else REVISION)+'-result.json')
    menu=json.loads(result.read_text())
    if prepared_dfu and menu['game_exit']==['0']:
        state.update(phase='native-world-save-reload-running',runtime_menu_result=menu);atomic_json(STATUS,state)
        subprocess.run([sys.executable,HERE/'test_minecraft.py',*revision_args,*final_policy,'--world','--reload-world',
            '--seconds','1800','--label',REVISION+'-world'],check=True,stdout=sys.stdout,stderr=sys.stderr)
        state['runtime_world_result']=json.loads((HERE/('game-native-world-'+REVISION+'-world-result.json')).read_text())
    state.update(phase='complete',completed_epoch=time.time(),runtime_menu_result=menu)
    atomic_json(STATUS,state);log('DURABLE_BUILD_AND_MENU_FIXTURE_RECORDED; device acceptance NOT TESTED')


if __name__=='__main__':main()
