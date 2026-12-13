"""Guarded update of the explicitly authorized F:/Apps/BrickRust app only.
No firmware, accounts, world parsing, recursive deletion or unrelated app writes.
"""
from pathlib import Path
import datetime,hashlib,json,os,shutil
R=Path(__file__).resolve().parents[1]
SOURCE=R/'private/ready-to-copy-v021/Apps/BrickRust'
TARGET=Path('F:/Apps/BrickRust').resolve()
assert TARGET==Path('F:/Apps/BrickRust') and TARGET.is_dir() and (TARGET/'launch.sh').is_file(),'expected SD app not found'
assert not TARGET.is_symlink(),'unexpected app symlink'
stamp=datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
BACKUP=(R/'private'/('sd-backup-before-v021-'+stamp)).resolve()
assert BACKUP.is_relative_to((R/'private').resolve());BACKUP.mkdir()

def sha(p):
    with p.open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()

def bounded(p):
    resolved=p.resolve()
    if not resolved.is_relative_to(TARGET):raise ValueError('path leaves authorized SD app')
    return resolved

pins=json.loads((SOURCE.parents[1]/'MANIFEST-SHA256.json').read_text(encoding='utf-8'))
oldelf=sha(TARGET/'bin/brickrust');release=json.loads((R/'reports/package-v021.json').read_text(encoding='utf-8'))
assert oldelf in (release['native_elf_sha256'],json.loads((R/'reports/package-v020.json').read_text())['native_elf_sha256'],json.loads((R/'reports/package-v019.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v018.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v017.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v016.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v014.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v015.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v013.json').read_text(encoding='utf-8'))['native_elf_sha256'],json.loads((R/'reports/package-v012.json').read_text(encoding='utf-8'))['native_elf_sha256']),'unknown existing ELF; preserve and stop'
assert shutil.disk_usage(TARGET).free>128*1024*1024,'not enough SD free space'
# Hash only this app's game-data/log/input files; never copy or interpret worlds.
protected={}
for folder in ('data','logs'):
    root=bounded(TARGET/folder)
    if root.is_dir():
        for q in root.rglob('*'):
            if q.is_file() and q.relative_to(TARGET).as_posix()not in ('data/bedrock.brpack','data/expansion.brtex') and not any(term in q.name.lower() for term in ('token','account','oauth','login','credential')):protected[q.relative_to(TARGET).as_posix()]=sha(bounded(q))
if (TARGET/'input.cfg').is_file():protected['input.cfg']=sha(TARGET/'input.cfg')
updates=[];skipped=[]
for src in SOURCE.rglob('*'):
    if not src.is_file():continue
    rel=src.relative_to(SOURCE);key=rel.as_posix();dest=bounded(TARGET/rel)
    allowed=key in ['launch.sh','config.json','icon.png','input.cfg','LICENSE','THIRD-PARTY.txt','build-info.json','bin/brickrust','bin/brickrust-supervisor','data/bedrock.brpack','data/expansion.brtex'] or key.startswith('licenses/') or key in ['data/skins/BedrockSteve.brskin','data/skins/BedrockAlex.brskin']
    assert allowed,('unexpected payload',key)
    pin=pins['Apps/BrickRust/'+key];assert sha(src)==pin['sha256'] and src.stat().st_size==pin['bytes']
    if dest.exists() and (key=='input.cfg' or key.startswith('data/skins/')):
        skipped.append(key);continue
    if dest.is_file() and sha(dest)==pin['sha256']:continue
    updates.append((key,src,dest,pin))
# Launch script is committed last; all payload names are verified inside this SD app.
updates.sort(key=lambda x:(x[0]=='launch.sh',x[0]))
backups={};written=[]
try:
    for key,src,dest,pin in updates:
        dest.parent.mkdir(parents=True,exist_ok=True);bounded(dest.parent)
        if dest.exists():
            h=sha(dest);bp=BACKUP/key;bp.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(dest,bp);assert sha(bp)==h;backups[key]={'sha256':h,'path':str(bp)}
        tmp=bounded(dest.with_name(dest.name+'.v021-update.tmp'))
        with tmp.open('xb')as f:
            with src.open('rb')as sf:shutil.copyfileobj(sf,f)
            f.flush();os.fsync(f.fileno())
        assert sha(tmp)==pin['sha256'];os.replace(tmp,dest);written.append(key);assert sha(dest)==pin['sha256']
    for key,h in protected.items():assert sha(bounded(TARGET/key))==h,('protected file changed',key)
    for key,src,dest,pin in updates:assert sha(dest)==pin['sha256']
    assert sha(TARGET/'bin/brickrust')==release['native_elf_sha256']
    assert sha(TARGET/'data/bedrock.brpack')==pins['Apps/BrickRust/data/bedrock.brpack']['sha256']
    assert sha(TARGET/'data/expansion.brtex')==pins['Apps/BrickRust/data/expansion.brtex']['sha256']
except Exception:
    # Restore only our changed app payload files, never user data or unrelated paths.
    for key in reversed(written):
        dest=bounded(TARGET/key)
        if key in backups:shutil.copyfile(Path(backups[key]['path']),dest)
        else:dest.unlink()
    raise
report={'pass':True,'target':str(TARGET),'version':'0.21.0-ALPHA','native_elf_sha256':sha(TARGET/'bin/brickrust'),'private_pack_sha256':sha(TARGET/'data/bedrock.brpack'),'old_elf_sha256':oldelf,'backup_dir':str(BACKUP),'backed_up_payloads':backups,'updated_files':written,'preserved_input_and_existing_skins':skipped,'protected_data_logs_input_files_checked':len(protected),'protected_files_unchanged':True,'protected_files_before_sha256':protected,'protected_files_after_sha256':{key:sha(bounded(TARGET/key)) for key in protected},'original_worlds_or_accounts_copied':False,'Stock_OS_modified':False,'physical_v021_launch':'NOT TESTED; copy/hash verification only'}
(BACKUP/'update-report.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
(R/'reports/v021-sd-install.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
print(json.dumps({k:v for k,v in report.items()if k!='backed_up_payloads'},indent=2))
