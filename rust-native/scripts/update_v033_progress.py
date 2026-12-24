from pathlib import Path
import json,re,shutil,os
os.chdir(Path(__file__).resolve().parents[1])
def load(path):return json.loads(path.read_text(encoding='utf-8'))
def write(path,data):path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
p=Path('planning')
evidence=load(Path('reports/v033-final-audit.json'))
assert evidence['passed']
folder=Path('work/v033-baseline-v032/planning')
folder.mkdir(exist_ok=True)
names=['BEDROCK-CHECKLIST.json','BEDROCK-CHECKLIST-SUMMARY.json','BEDROCK-CHECKLIST.html','BEDROCK-CHECKLIST.txt','PARITY-CURRENT.json']
for n in names:
 if not (folder/n).exists():shutil.copy2(p/n,folder/n)
data=load(folder/names[0]);status=data['summary']
notes={'WORLD-011':'Four directional construction plans with materials and obstruction rejection. New Crossroads supply plot.','AI-038':'Crossroads 25 initial actors, two additional pairs, tested newborn and 32 slot save ceiling.','SAVE-001':'Single 1 KiB page journal, replace by rename, synchronous full commit on exit. Power-loss on SD untested.','SAVE-003':'Far terrain, new buildings, cumulative delta and v26 reopen.','SAVE-014':'Truncated journal rejected. Stray partial file ignored.','SAVE-008':'32 actor state round trip and v26 migration.','EXTENSION-007':'Shared override and optional world-1 through world-3 BRMOD1 priorities with invalid fallback.','EXTENSION-012':'World-selected book and ingredient tables.'}
html=(folder/names[2]).read_text(encoding='utf-8')
start=html.index('const data=')+len('const data=')
obj,size=json.JSONDecoder().raw_decode(html[start:])
assert len(obj['catalogue'])==8199 and len(data['features'])==559
txt=(folder/names[3]).read_text(encoding='utf-8')
for row in data['features']:
 if row['id'] in notes:
  row.update(implementation='NATIVE_SUBSET',arm64_fixture='NATIVE_SUBSET_PASS',physical_TG4040='NOT TESTED',v033_scope=notes[row['id']])
  row['evidence']=list(dict.fromkeys(row['evidence']+['src/settlers.rs','src/delta.rs','src/background_save.rs','src/crossroads.rs','src/addons.rs','src/graphics.rs','src/main.rs','reports/v033-crossroads-arm64.json','private/bedrock-v033/roads-arm64/result.json','reports/v033-final-audit.json']))
 txt=re.sub(r'(?m)^(\[ \] '+re.escape(row['id'])+r' .*? :: ).*$',lambda m:m[1]+row['implementation'],txt)
assert len([x for x in data['features'] if x['id'] in notes])==len(notes)
status.update(native_baseline=evidence['version'],native_audited_subset_rows=sum(row['implementation']=='NATIVE_SUBSET' for row in data['features']),candidate_status='16 ARM64 groups passed. Physical TG4040 NOT TESTED',native_update_build='0.33.0-ALPHA')
status.pop('native_update_date',None)
assert [row['id'] for row in obj['systems']]==[row['id'] for row in data['features']]
obj.update(summary=status,systems=data['features'])
encoded=json.dumps(obj,ensure_ascii=False).replace('</','<\\/')
new=html[:start]+encoded+html[start+size:]
assert json.JSONDecoder().raw_decode(new[start:])[0]==obj
current=load(folder/names[4])
current.update(baseline_release=evidence['version'],native_elf_sha256=evidence['native_elf_sha256'],v033={'changes':notes,'evidence':'reports/v033-final-audit.json','physical_TG4040':'NOT TESTED'})
assert all(any(line.startswith('[ ] '+row['id']+' ') and line.endswith(' :: '+row['implementation']) for line in txt.splitlines()) for row in data['features'])
write(p/names[0],data);write(p/names[1],status);write(p/names[4],current)
(p/names[2]).write_text(new,encoding='utf-8')
(p/names[3]).write_text(txt,encoding='utf-8')
print('Checklist',len(data['features']),len(obj['catalogue']),status['native_audited_subset_rows'])
