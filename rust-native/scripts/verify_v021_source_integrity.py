from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];I=Path('D:/XboxGames/Minecraft for Windows/Content').resolve()
a=json.loads((R/'private/bedrock-fidelity-2026-12-05/audit.json').read_text())['source_hashes']
b=json.loads((R/'private/reference-catalogue-v013/sources.json').read_text())
allpins={Path(p).resolve():v for p,v in a.items()}
for rel,v in b.items():
 p=(I/rel).resolve()
 if p in allpins:assert allpins[p]==v,'reference pins disagree'
 allpins[p]=v
changed=[]
for p,v in allpins.items():
 assert p.is_relative_to(I),'source path outside installed game'
 with p.open('rb')as f:h=hashlib.file_digest(f,'sha256').hexdigest()
 if h!=v['sha256'] or p.stat().st_size!=v['bytes']:changed.append(p.relative_to(I).as_posix())
report={'pass':not changed,'original_import_pins':len(a),'catalogue_pins':len(b),'unique_original_files_checked':len(allpins),'changed_files':changed,'account_world_data':'Not read; only previously pinned installation source files','physical_TG4040':'NOT TESTED'}
(R/'reports/v021-installed-source-integrity.json').write_text(json.dumps(report,indent=2),encoding='utf-8');print(json.dumps(report,indent=2));assert report['pass']
