"""Audit an already tested/packaged release; never build or mutate the SD here."""
from pathlib import Path
import hashlib,json,zipfile,shutil,datetime
R=Path(__file__).resolve().parents[1]
def read(p):return json.loads((R/p).read_text(encoding='utf-8-sig'))
def sha(p):
 with p.open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
pkg=read('reports/package-v017.json');elf=pkg['native_elf_sha256']
paths={'core':'reports/v017-core-arm64.json','launcher':'reports/v017-launcher-arm64.json','objects':'reports/v017-objects/result.json','integration39':'private/bedrock-v017/wide-arm64/result.json','newlogic15':'private/bedrock-v017/newlogic-arm64/result.json','containers6':'private/bedrock-v017/containers-arm64/result.json','actualMigration':'private/bedrock-v017/migration-arm64/result.json','economy8':'private/bedrock-v017/economy-arm64/result.json','feedback7':'private/bedrock-v017/feedback-arm64/result.json'}
for name,path in paths.items():
 j=read(path);assert j['pass'] and j['native_elf_sha256']==elf and j['oom_kill_samples']==['0','0'],name
corelog=(R/'reports/v017-core-arm64.log').read_text(errors='replace')
assert all('V'+str(v)+'_SAVE_BACKUP_CREATED'in corelog for v in (6,7,8,9,10,11))
with zipfile.ZipFile(pkg['zip'])as z:
 assert z.testzip()is None and sha(Path(pkg['zip']))==pkg['zip_sha256'];manifest=json.loads(z.read('MANIFEST-SHA256.json'))
 assert set(z.namelist())==set(manifest)|{'MANIFEST-SHA256.json'}
 for rel,pin in manifest.items():
  b=z.read(rel);assert len(b)==pin['bytes'] and hashlib.sha256(b).hexdigest()==pin['sha256']
private=R/'private/ready-to-copy-v017';pm=json.loads((private/'MANIFEST-SHA256.json').read_text(encoding='utf-8'))
for rel,pin in pm.items():assert (private/rel).stat().st_size==pin['bytes'] and sha(private/rel)==pin['sha256']
for version in ('v012','v013','v014','v015','v016'):
 old=read('reports/package-'+version+'.json');assert sha(Path(old['zip']))==old['zip_sha256']
 root=R/'private'/('ready-to-copy-'+version)
 for rel,pin in json.loads((root/'MANIFEST-SHA256.json').read_text(encoding='utf-8')).items():assert sha(root/rel)==pin['sha256']
install=read('reports/v017-sd-install.json') if (R/'reports/v017-sd-install.json').exists()else None
if install:
 assert install['pass'] and install['protected_files_unchanged'] and install['native_elf_sha256']==elf
 assert install['protected_files_before_sha256']==install['protected_files_after_sha256']
proof={'pass':True,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'release':pkg,'public_CRC_SHA_entries':len(manifest)+1,'personal_SHA_files':len(pm),'old_v012_v013_v014_v015_v016_packages_unchanged':True,'save_version':12,'real_v6_v7_v8_v9_v10_v11_backups_tested':True,'same_ELF_all_runtime_gates':True,'OOM_all':['0','0'],'fixture_contracts_filesystem':'Dedicated128MiB; guestRAM256/768MiB','SD_report':install,'physical_v017':'NOT TESTED','full_Bedrock_parity':False}
(R/'reports/v017-final-audit.json').write_text(json.dumps(proof,indent=2),encoding='utf-8')
freeze=R/'work/v017-release-evidence';freeze.mkdir(exist_ok=True)
for path in list(paths.values())+['reports/v017-core-arm64.log','reports/build.json','reports/v017-visual-review.json','reports/v017-installed-source-integrity.json','reports/v017-logic-reference.json','reports/package-v017.json','reports/v017-final-audit.json']+[f'private/bedrock-v017/{g}-arm64/{f}'for g in ['wide','newlogic','containers','migration','water-retry','economy','feedback']for f in ['serial.log','run.json']if (R/f'private/bedrock-v017/{g}-arm64/{f}').exists()]+(['reports/v017-sd-install.json']if install else []):
 src=R/path;dest=freeze/path;dest.parent.mkdir(parents=True,exist_ok=True)
 if dest.exists():assert sha(dest)==sha(src)
 else:shutil.copyfile(src,dest)
print('V016_FINAL_AUDIT_PASS',len(manifest)+1,'public',len(pm),'personal','same_ELF',elf)
