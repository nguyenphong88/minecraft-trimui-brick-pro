from pathlib import Path
import json,hashlib,zipfile,shutil
R=Path(__file__).resolve().parents[1];root=R/'private/ready-to-copy-v024';out=R/'private/BrickRust-TG4040-0.24.0-ALPHA-OWNER-ONLY.zip'
assert json.loads((R/'reports/v024-final-audit.json').read_text())['pass'] and not out.exists()
m=json.loads((root/'MANIFEST-SHA256.json').read_text());tmp=out.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED,compresslevel=9)as z:
 for rel,pin in m.items():
  p=root/rel;assert hashlib.sha256(p.read_bytes()).hexdigest()==pin['sha256'];z.write(p,rel)
 z.write(root/'MANIFEST-SHA256.json','MANIFEST-SHA256.json')
with zipfile.ZipFile(tmp)as z:
 assert z.testzip()is None and set(z.namelist())==set(m)|{'MANIFEST-SHA256.json'}
 for rel,pin in m.items():
  b=z.read(rel);assert len(b)==pin['bytes']and hashlib.sha256(b).hexdigest()==pin['sha256']
tmp.rename(out);j={'zip':str(out),'bytes':out.stat().st_size,'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'entries':len(m)+1,'CRC_and_all_entry_SHA_verified':True,'scope':'Owner-local complete asset bundle; do not redistribute','no_user_worlds_accounts_logs':True,'physical_TG4040':'NOT TESTED'}
(R/'reports/v024-ownerzip.json').write_text(json.dumps(j,indent=2));p=R/'CHECKPOINT-v024-READY.json';c=json.loads(p.read_text());c['owner_complete_zip']=j;p.write_text(json.dumps(c,indent=2));(R/'CHECKPOINT.json').write_text(json.dumps(c,indent=2));shutil.copy2(p,R/'work/v024-release-evidence'/p.name);print(json.dumps(j,indent=2))
