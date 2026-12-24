from pathlib import Path
import re, json, subprocess, base64, html, hashlib, os
os.chdir(Path(__file__).resolve().parents[1])
pkg=Path('package-v037')
gallery=[]
for key in ['gateview/copy', 'gateview/ready', 'gateview/deposit', 'gateview/eggs', 'gateview/tag', 'gateview/rainbow', 'lobby/home', 'lobby/setup']:
 group,scene=key.split('/')
 d=Path('private/bedrock-v037')/(group+'-arm64')
 j=json.loads((d/'result.json').read_bytes())
 assert j['pass'] and j['native_elf_sha256']==hashlib.sha256(Path('build/brickrust').read_bytes()).hexdigest()
 b=(d/(scene+'.png')).read_bytes()
 assert hashlib.sha256(b).hexdigest()==j['frames_sha256'][scene]
 gallery.append('<img width="512" height="384" alt="BrickRust ARM64 / '+scene+'" src="data:image/png;base64,'+base64.b64encode(b).decode()+'">')
def pack(path):
 return [l.split('|') for l in path.read_text().splitlines() if '|' in l and not l.startswith('#')]
mod=pack(pkg/'Apps/BrickRust/mods/Trail.brmod')
snow=pack(pkg/'Snow-Stag.brmod')
assert len(mod)==len(snow)==9
reg=re.findall(r'id:\s*ItemId\((\d+)\),\s*key:\s*"brickrust:([^"]+)",\s*stack_limit:\s*\d+,\s*max_wear:\s*(\d+)',Path('src/registry.rs').read_text(encoding="utf8"),re.S)
assert len(reg)==214,len(reg)
allowed={int(i):k.replace('_',' ').upper() for i,k,w in reg if int(i)<214 and int(w)==0}
page=Path('scripts/guide_v037.html').read_text(encoding='utf8')
for k,v in dict(IMAGES=''.join(gallery),GUIDE=html.escape((pkg/'HUONG-DAN-0.37.txt').read_text(encoding='utf8')),MOD=json.dumps(mod),ALLOWED=json.dumps(list(allowed)),IDS=' · '.join(str(i)+' '+k for i,k in allowed.items())).items():
 assert page.count('__'+k+'__')==1
 page=page.replace('__'+k+'__',v)
assert 'CREATURES' in page and page.count('<img ')==8
source=page.split('<script>')[1].split('</script>')[0]
test="new Function("+json.dumps(source)+");\n"+source[source.index("const original="):source.index("function form(")]+ "\nconst snow="+json.dumps(snow)+";\n"+r"""
const assert=require('assert/strict');
for(const rows of [original,snow]){
 const data=compilePack(rows);
 assert.equal(data,"BRMOD1\n"+rows.map(r=>r.join('|')).join('\n')+'\n');
 assert(Buffer.byteLength(data)<4096);
}
for(const edit of [r=>r[1][1]=r[0][1],r=>r[0][6]='222',r=>r[0][6]='215'&&(r[1][6]='214','215'),r=>r[0][6]=r[1][6],r=>r[8][5]='91',r=>r[8][6]='49',r=>r[1][2]='XYZ',r=>r[0][6]='218,'+'0'.repeat(4200)+'8']){
 const r=structuredClone(original);edit(r);assert.throws(()=>compilePack(r));
}
"""
pad_test="""const assert=require('assert/strict');
let mock={};
for(const [id,n] of [['layouts',3],['brickkeys',16],['padkey',0],['padaction',0]]) mock[id]={children:Array.from({length:n},()=>({setAttribute(){}}))};
const el=id=>mock[id];
"""+source[source.index("const padrows="):source.index("const original=")]+"""
for(let g=0;g<3;++g){el('layouts').children[g].onclick();for(let i=0;i<16;++i){el('brickkeys').children[i].onclick();assert.equal(el('padaction').textContent,padrows[i][g+1]);assert.equal(el('padkey').textContent,padrows[i][0]);assert.ok(el('padaction').textContent.length>0)}}
"""
subprocess.run(['node','-'],input=pad_test.encode(),check=True,timeout=10)
subprocess.run(['node','-'],input=test.encode(),check=True,timeout=10)
for out in [pkg,Path('outputs')]:
 (out/'BrickRust-0.37-test.html').write_bytes(page.encode())
print('Ready, preview and editor checks OK',len(page.encode()),len(allowed))
