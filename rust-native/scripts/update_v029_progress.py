from pathlib import Path
import json,re,shutil,os
os.chdir(Path(__file__).resolve().parents[1])
def load(path):return json.loads(path.read_text(encoding='utf-8'))
def write(path,data):path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
p=Path('planning')
evidence=load(Path('reports/v029-final-audit.json'))
assert evidence['passed']
folder=Path('work/v029-baseline-v028/planning')
folder.mkdir(exist_ok=True)
names=['BEDROCK-CHECKLIST.json','BEDROCK-CHECKLIST-SUMMARY.json','BEDROCK-CHECKLIST.html','BEDROCK-CHECKLIST.txt','PARITY-CURRENT.json']
for n in names:
 if not (folder/n).exists():shutil.copy2(p/n,folder/n)
data=load(folder/names[0]);status=data['summary']
notes={'WORLD-002': 'Separate River Wilds district per world. No continuous world expansion.', 'WORLD-008': 'Fixed walk-in gallery with side rooms and a second exit. No general ravine generation.', 'WORLD-011': 'River bridge, three stalls, supply and gallery chests.', 'WORLD-012': 'Three-trader settlement in River Wilds. No raids or breeding.', 'WORLD-018': 'Seeded forests on the river slopes.', 'VILLAGER-003': 'Six trader professions including herbalist.', 'VILLAGER-016': 'Wheat for mint trade tested at river settlement.', 'VILLAGER-019': 'Herbalist profession and progress persisted across district changes.', 'INVENTORY-019': 'Selected stack totals, food points and hints for lens and lantern.'}
html=(folder/names[2]).read_text(encoding='utf-8')
start=html.index('const data=')+len('const data=')
obj,size=json.JSONDecoder().raw_decode(html[start:])
assert len(obj['catalogue'])==8199 and len(data['features'])==559
txt=(folder/names[3]).read_text(encoding='utf-8')
for row in data['features']:
 if row['id'] in notes:
  row.update(implementation='NATIVE_SUBSET',arm64_fixture='NATIVE_SUBSET_PASS',physical_TG4040='NOT TESTED',v029_scope=notes[row['id']])
  row['evidence']=list(dict.fromkeys(row['evidence']+['src/wilds.rs','src/graphics.rs','src/actors.rs','reports/v029-wilds-arm64.json','private/bedrock-v029/field-arm64/result.json','reports/v029-final-audit.json']))
 txt=re.sub(r'(?m)^(\[ \] '+re.escape(row['id'])+r' .*? :: ).*$',lambda m:m[1]+row['implementation'],txt)
assert len([x for x in data['features'] if x['id'] in notes])==len(notes)
status.update(native_baseline=evidence['version'],native_audited_subset_rows=sum(row['implementation']=='NATIVE_SUBSET' for row in data['features']),candidate_status='14 ARM64 groups passed. Physical TG4040 NOT TESTED',native_update_build='0.29.0-ALPHA')
status.pop('native_update_date',None)
assert [row['id'] for row in obj['systems']]==[row['id'] for row in data['features']]
obj.update(summary=status,systems=data['features'])
encoded=json.dumps(obj,ensure_ascii=False).replace('</','<\\/')
new=html[:start]+encoded+html[start+size:]
assert json.JSONDecoder().raw_decode(new[start:])[0]==obj
current=load(folder/names[4])
current.update(baseline_release=evidence['version'],native_elf_sha256=evidence['native_elf_sha256'],v029={'changes':notes,'evidence':'reports/v029-final-audit.json','physical_TG4040':'NOT TESTED'})
assert all(any(line.startswith('[ ] '+row['id']+' ') and line.endswith(' :: '+row['implementation']) for line in txt.splitlines()) for row in data['features'])
write(p/names[0],data);write(p/names[1],status);write(p/names[4],current)
(p/names[2]).write_text(new,encoding='utf-8')
(p/names[3]).write_text(txt,encoding='utf-8')
print('Checklist',len(data['features']),len(obj['catalogue']),status['native_audited_subset_rows'])
