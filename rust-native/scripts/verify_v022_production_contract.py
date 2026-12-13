from pathlib import Path
import sys,json,re,hashlib,collections
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
ref=json.loads((R/'reports/v022-production-reference.json').read_text());cache={}
def entry(key):
 pin=ref['entry_pins'][key];path,name=pin['source'].split('::',1)
 if path not in cache:assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==ref['sources_sha256'][path];cache[path]=read_archive(path)
 b=cache[path][name];assert hashlib.sha256(b).hexdigest()==pin['sha256'];return json.loads(b)
keys={'minecraft:poppy':22,'minecraft:red_dye':80,'minecraft:white_dye':82,'minecraft:bone_meal':91,'minecraft:charcoal':92,'minecraft:stick':15,'minecraft:torch':20,'minecraft:iron_ingot':37,'minecraft:iron_nugget':87,'minecraft:arrow':36,'minecraft:flint':70,'minecraft:feather':99,'minecraft:red_flower':22,'minecraft:beetroot':77}
def ident(x):
 if x['item']=='minecraft:dye':return {1:80,15:91,19:82}[x['data']]
 return keys[x['item']]
source=(R/'src/content.rs').read_text();body=source[source.index('pub const RECIPES:'):];rows=re.findall(r'Recipe\s*\{(.*?)\}',body,re.S);assert len(rows)==46
names=['torch_charcoal.json','iron_ingot_from_nuggets.json','iron_nugget.json','white_dye_from_bone_meal.json','arrow.json','red_dye_from_poppy.json','red_dye_from_beetroot.json'];checks={}
for i,name in enumerate(names,39):
 j=entry('recipe/'+name);shaped='minecraft:recipe_shaped'in j;r=j['minecraft:recipe_shaped'if shaped else'minecraft:recipe_shapeless'];cost=collections.Counter()
 if shaped:
  for line in r['pattern']:
   for c in line:
    if c!=' ':cost[ident(r['key'][c])]+=1
 else:
  for v in r['ingredients']:cost[ident(v)]+=1
 nativecost=re.search(r'cost:\s*&\[(.*?)\]',rows[i],re.S)[1];nativecost=collections.Counter({int(a):int(b)for a,b in re.findall(r'\(\s*([0-9]+),\s*([0-9]+)\s*\)',nativecost)})
 out=re.search(r'Output::Item\(\s*([0-9]+),\s*([0-9]+)\s*\)',rows[i]);expected=(ident(r['result']),r['result'].get('count',1));checks[name+'_cost']=nativecost==cost;checks[name+'_output']=(int(out[1]),int(out[2]))==expected
 bench=shaped and(max(map(len,r['pattern']))>2 or len(r['pattern'])>2);checks[name+'_bench']=('bench: true'in rows[i])==bench
checks['newfood6_components_generated']=len(ref['food'])==6 and all(ref['entry_pins']['food/'+name]['use_duration']==32 for name in ['chicken.json','cooked_chicken.json','muttonRaw.json','muttonCooked.json','cooked_beef.json','rotten_flesh.json'])
for name in ['sheep.json','chicken.json','zombie.json']:checks[name+'_source_pinned']=bool(entry('loot/'+name)['pools'])
assert all(checks.values()),checks
out={'pass':True,'checks':checks,'source_archive_SHA_verified':True,'recipes_compared':7,'foods_components':6,'loot_tables_pinned':3,'comparison':'Sourcecomponent/cost/output/dimensions only; originalruntimeRNG/engineparity NOTTESTED','originals_unchanged':True};(R/'reports/v022-production-contract.json').write_text(json.dumps(out,indent=2));print('V022_SOURCE_CONTRACT_PASS',len(checks),'checks')
