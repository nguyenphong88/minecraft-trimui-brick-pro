"""Validate a merged install in memory without reading any live SD files."""
from pathlib import Path
import hashlib, json, re, zipfile, base64, os
os.chdir(Path(__file__).resolve().parents[1])
def sha(data):return hashlib.sha256(data).hexdigest()
def load(path):return json.loads(Path(path).read_text('utf8'))
a=load('reports/v035-final-audit.json')
sd=load('reports/v034-sd-verified.json')
elf=sha(Path('build/brickrust').read_bytes())
assert a['passed'] and a['native_elf_sha256']==elf==load('reports/build.json')['elf_sha256']
assert sha(Path(a['archive']).read_bytes())==a['archive_sha256']
assert len(a['groups'])==19 and len(a['frames'])==38
assert all(g['oom_kill']==['0','0'] for g in a['groups'].values())
before={**sd['verified'],**sd['preserved']}
after=before.copy()
with zipfile.ZipFile(a['archive'])as z:
 assert z.testzip() is None
 for i in z.infolist():
  n=i.filename
  if n in ['HUONG-DAN-0.35.txt','BrickRust-0.35-test.html','Snow-Stag.brmod']:continue
  assert n.startswith('Apps/BrickRust/') and '..' not in n and '\\' not in n
  rel=n[len('Apps/BrickRust/'):]
  if rel.startswith('bin/')or rel.endswith('.sh'):assert (i.external_attr>>16)&0o111
  after[rel]=sha(z.read(i))
 assert json.loads(z.read('Apps/BrickRust/config.json'))['label']=='BrickRust 0.35'
 assert z.read('Apps/BrickRust/bin/brickrust')[:4]==b'\x7fELF'
assert after['bin/brickrust']==elf
assert all(after[k]==v for k,v in sd['preserved'].items())
changes=sorted(k for k in after if after[k]!=before.get(k))
assert changes==['bin/brickrust','build-info.json','config.json','launch.sh'],changes
preview=Path('outputs/BrickRust-0.35-test.html').read_bytes()
assert sha(preview)==a['preview_sha256']
images=re.findall(r'data:image/png;base64,([^"]+)',preview.decode())
assert [sha(base64.b64decode(i,validate=True))for i in images]==[a['frames'][n] for n in ['gateview/camp', 'gateview/arch', 'gateview/nether', 'gateview/well', 'gateview/end', 'gateview/sift', 'lobby/home', 'roads/atlas']]
guide=Path('package-v035/HUONG-DAN-0.35.txt').read_text('utf8')
assert 'world-2.brmod' in guide and 'v28-backup' in guide
assert a['skin_menu']==['Alex','Steve'] and a['supplemental_sd_snapshot_test']['checks']['reopen']
assert 'R2 (RT)' in guide and 'L2 (LT)' in guide and b'id="brickkeys"' in preview
assert guide.count('  =  ')==8
assert load('CHECKPOINT.json')['sha256']==a['archive_sha256']
assert load('planning/BEDROCK-CHECKLIST-SUMMARY.json')['native_baseline']==a['version']
result=dict(zip=a['archive_sha256'],pass_overlay=True,method='In-memory manifest merge with verified 0.34 SD hashes',changed=changes,protected_count=len(sd['preserved']),images=len(images),sd_writes=False,hardware='NOT TESTED',game_process_high_water_kib=a['game_process_high_water_kib'])
Path('reports/v035-merge-check.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf8')
print(json.dumps(result))
