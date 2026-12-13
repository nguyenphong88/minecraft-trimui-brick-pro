from pathlib import Path
import json,hashlib,sys,collections
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
P=Path('D:/XboxGames/Minecraft for Windows/Content/data/behavior_packs/vanilla/__brarchive/recipes.brarchive');before=hashlib.sha256(P.read_bytes()).hexdigest();entries=read_archive(P)
# Explicit base-layer reference, not a fallback silently presented as latest.
contracts={
'smithing_table':({'iron_ingot':2,'planks':4},'smithing_table',1),
'fletching_table':({'flint':2,'planks':4},'fletching_table',1),
'loom':({'string':2,'planks':2},'loom',1),
'bookshelf':({'planks':6,'book':3},'bookshelf',1),
'stonebrick':({'stone':4},'stonebrick',4),
'iron_block':({'iron_ingot':9},'iron_block',1),
'gold_block':({'gold_ingot':9},'gold_block',1),
'coal_block':({'coal':9},'coal_block',1),
'string_to_wool':({'string':4},'wool',1),
'book':({'paper':3,'leather':1},'book',1),
'bread':({'wheat':3},'bread',1),
'iron_ingot_from_block':({'iron_block':1},'iron_ingot',9),
'gold_ingot_from_block':({'gold_block':1},'gold_ingot',9),
'coal':({'coal_block':1},'coal',9)}
O=R/'private/bedrock-v018/reference/recipes-baseline';O.mkdir(parents=True,exist_ok=True);pins={}
for n,(cost,out,count)in contracts.items():
 raw=entries[n+'.json'];j=json.loads(raw);kind=next(k for k in j if k.startswith('minecraft:recipe_'));q=j[kind];got=collections.Counter()
 if kind.endswith('shaped'):
  for row in q['pattern']:
   for c in row:
    if c!=' ':got[q['key'][c]['item'].removeprefix('minecraft:')]+=1
 else:
  for x in q['ingredients']:got[x['item'].removeprefix('minecraft:')]+=x.get('count',1)
 result=q['result'];result=result[0]if isinstance(result,list)else result
 assert dict(got)==cost and result['item'].removeprefix('minecraft:')==out and result.get('count',1)==count,(n,dict(got),result)
 (O/(n+'.json')).write_bytes(raw);pins[n]={'sha256':hashlib.sha256(raw).hexdigest(),'kind':kind,'native_cost_count_output_match':True,'grid_shapeless_permutations':'NOT FULLY IMPLEMENTED'if kind.endswith('shapeless')else'Native shaped subset'}
for n,inp,out in [('furnace_sand','sand','glass'),('furnace_clay_ball','clay_ball','brick'),('furnace_porkchop','porkchop','cooked_porkchop')]:
 raw=entries[n+'.json'];q=json.loads(raw)['minecraft:recipe_furnace'];assert q['input'].removeprefix('minecraft:')==inp and q['output'].removeprefix('minecraft:')==out
 (O/(n+'.json')).write_bytes(raw);pins[n]={'sha256':hashlib.sha256(raw).hexdigest(),'input_output_match':True}
assert hashlib.sha256(P.read_bytes()).hexdigest()==before
r={'pass':True,'source_archive':str(P),'source_sha256':before,'source_layer':'Explicit vanilla BASE, not verified latest active stack','craft_contracts':14,'furnace_contracts':3,'unverified_original_recipe_entries':['red wool recolor','blue wool recolor'],'pins':pins,'original_unchanged':True,'full_latest_recipe_parity':False}
(R/'reports/v019-recipe-reference.json').write_text(json.dumps(r,indent=2),encoding='utf-8');print({k:v for k,v in r.items()if k!='pins'})
