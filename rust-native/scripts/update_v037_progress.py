from pathlib import Path
import json,re,shutil,os
os.chdir(Path(__file__).resolve().parents[1])
def load(path):return json.loads(path.read_text(encoding='utf-8'))
def write(path,data):path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
p=Path('planning')
evidence=load(Path('reports/v037-final-audit.json'))
assert evidence['passed']
folder=Path('work/v037-baseline-v036/planning')
folder.mkdir(exist_ok=True)
names=['BEDROCK-CHECKLIST.json','BEDROCK-CHECKLIST-SUMMARY.json','BEDROCK-CHECKLIST.html','BEDROCK-CHECKLIST.txt','PARITY-CURRENT.json']
for n in names:
 if not (folder/n).exists():shutil.copy2(p/n,folder/n)
data=load(folder/names[0]);status=data['summary']
notes={'WORLD-007': 'Curved borders and paths in new shared surface starts.', 'INVENTORY-001': 'Character preview, backpack and crafting on one panel.', 'INVENTORY-002': 'Separate bottom hotbar.', 'INVENTORY-003': 'Four gear targets beside preview.', 'INVENTORY-004': 'Offhand beside model.', 'BLOCK-018': 'Hinged door rendering, no synchronous write per interaction.', 'SAVE-003': 'Backup of v30, persisted pet names in v31.'}
html=(folder/names[2]).read_text(encoding='utf-8')
start=html.index('const data=')+len('const data=')
obj,size=json.JSONDecoder().raw_decode(html[start:])
assert len(obj['catalogue'])==8199 and len(data['features'])==559
txt=(folder/names[3]).read_text(encoding='utf-8')
for row in data['features']:
 if row['id'] in notes:
  row.update(implementation='NATIVE_SUBSET',arm64_fixture='NATIVE_SUBSET_PASS',physical_TG4040='NOT TESTED',v037_scope=notes[row['id']])
  row['evidence']=list(dict.fromkeys(row['evidence']+['src/layout.rs','src/greenway.rs','src/graphics.rs','src/hatch.rs','src/main.rs','src/storage.rs','src/realms.rs','src/lobby.rs','private/bedrock-v037/gateview-arm64/result.json','reports/v037-gates-arm64.json','reports/v037-final-audit.json']))
 txt=re.sub(r'(?m)^(\[ \] '+re.escape(row['id'])+r' .*? :: ).*$',lambda m:m[1]+row['implementation'],txt)
assert len([x for x in data['features'] if x['id'] in notes])==len(notes)
status.update(native_baseline=evidence['version'],native_audited_subset_rows=sum(row['implementation']=='NATIVE_SUBSET' for row in data['features']),candidate_status='11 ARM64 groups passed. Physical TG4040 NOT TESTED',native_update_build='0.37.0-ALPHA')
status.pop('native_update_date',None)
assert [row['id'] for row in obj['systems']]==[row['id'] for row in data['features']]
obj.update(summary=status,systems=data['features'])
encoded=json.dumps(obj,ensure_ascii=False).replace('</','<\\/')
new=html[:start]+encoded+html[start+size:]
assert json.JSONDecoder().raw_decode(new[start:])[0]==obj
current=load(folder/names[4])
current.update(baseline_release=evidence['version'],native_elf_sha256=evidence['native_elf_sha256'],v037={'changes':notes,'evidence':'reports/v037-final-audit.json','physical_TG4040':'NOT TESTED'})
assert all(any(line.startswith('[ ] '+row['id']+' ') and line.endswith(' :: '+row['implementation']) for line in txt.splitlines()) for row in data['features'])
write(p/names[0],data);write(p/names[1],status);write(p/names[4],current)
(p/names[2]).write_text(new,encoding='utf-8')
(p/names[3]).write_text(txt,encoding='utf-8')
print('Checklist',len(data['features']),len(obj['catalogue']),status['native_audited_subset_rows'])
