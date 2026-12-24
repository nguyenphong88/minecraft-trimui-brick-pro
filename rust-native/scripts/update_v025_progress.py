from pathlib import Path
import json,re,shutil,os
os.chdir(Path(__file__).resolve().parents[1])
def load(path):return json.loads(path.read_text(encoding='utf-8'))
def write(path,data):path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
p=Path('planning')
evidence=load(Path('reports/v025-final-audit.json'))
assert evidence['passed']
folder=Path('work/v025-baseline-v024/planning')
folder.mkdir(exist_ok=True)
names=['BEDROCK-CHECKLIST.json','BEDROCK-CHECKLIST-SUMMARY.json','BEDROCK-CHECKLIST.html','BEDROCK-CHECKLIST.txt','PARITY-CURRENT.json']
for n in names:
 if not (folder/n).exists():shutil.copy2(p/n,folder/n)
data=load(folder/names[0]);status=data['summary']
notes={'WORLD-010':'Fresh worlds have seeded gold and gem veins. Loaded terrain is preserved.','CRAFT-012':'Repair by combining two worn tools of the same ID. Cursor, blocked output, saved wear and hidden cells checked.','BLOCK-009':'Tier checks, active slot wear, break on last use and drop transaction rollback. Legacy maximum wear preserved.','FARM-019':'B with axe peels logs, which still support leaves.','FARM-020':'B with shovel makes a trail when headroom is clear. Hoe can till it.','PLATFORM-013':'20 Hz world systems with bounded catch-up. Tested 15/20/30/60/120 Hz inputs. Camera and player remain frame-based.','CRAFT-024':'Raw gold takes 200 furnace ticks per ingot. Three ingots used for a crafted pick.'}
html=(folder/names[2]).read_text(encoding='utf-8')
start=html.index('const data=')+len('const data=')
obj,size=json.JSONDecoder().raw_decode(html[start:])
assert len(obj['catalogue'])==8199 and len(data['features'])==559
txt=(folder/names[3]).read_text(encoding='utf-8')
for row in data['features']:
 if row['id'] in notes:
  row.update(implementation='NATIVE_SUBSET',arm64_fixture='NATIVE_SUBSET_PASS',physical_TG4040='NOT TESTED',v025_scope=notes[row['id']])
  row['evidence']=list(dict.fromkeys(row['evidence']+['src/frontier.rs','reports/v025-quarry-arm64.json','reports/v025-final-audit.json']))
 txt=re.sub(r'(?m)^(\[ \] '+re.escape(row['id'])+r' .*? :: ).*$',lambda m:m[1]+row['implementation'],txt)
assert len([x for x in data['features'] if x['id'] in notes])==len(notes)
status.update(native_baseline=evidence['version'],native_audited_subset_rows=sum(row['implementation']=='NATIVE_SUBSET' for row in data['features']),candidate_status='13 ARM64 groups passed. Physical TG4040 NOT TESTED',native_update_build='0.25.0-ALPHA')
status.pop('native_update_date',None)
assert [row['id'] for row in obj['systems']]==[row['id'] for row in data['features']]
obj.update(summary=status,systems=data['features'])
encoded=json.dumps(obj,ensure_ascii=False).replace('</','<\\/')
new=html[:start]+encoded+html[start+size:]
assert json.JSONDecoder().raw_decode(new[start:])[0]==obj
current=load(folder/names[4])
current.update(baseline_release=evidence['version'],native_elf_sha256=evidence['native_elf_sha256'],v025={'changes':notes,'evidence':'reports/v025-final-audit.json','physical_TG4040':'NOT TESTED'})
assert all(any(line.startswith('[ ] '+row['id']+' ') and line.endswith(' :: '+row['implementation']) for line in txt.splitlines()) for row in data['features'])
write(p/names[0],data);write(p/names[1],status);write(p/names[4],current)
(p/names[2]).write_text(new,encoding='utf-8')
(p/names[3]).write_text(txt,encoding='utf-8')
print('Checklist',len(data['features']),len(obj['catalogue']),status['native_audited_subset_rows'])
