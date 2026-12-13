from pathlib import Path
import json,hashlib
R=Path(__file__).resolve().parents[1]
def sha(p):
 with p.open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
r=json.loads((R/'reports/v018-expansion-textures.json').read_text());changes=[p for p,h in r['sources_sha256'].items()if sha(Path(p))!=h]
assert not changes
assert sha(Path(r['output']))==r['sha256']
out={'pass':True,'original_archives_checked':len(r['sources_sha256']),'private_sidecar_sha256':r['sha256'],'changed':changes,'original_files':'READ ONLY','accounts_worlds':'NOT READ'}
(R/'reports/v018-expansion-source-integrity.json').write_text(json.dumps(out,indent=2),encoding='utf-8');print(out)
