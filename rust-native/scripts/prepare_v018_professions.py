"""Compile private, pinned installed trade references. No runtime fallback for unknown MCB."""
from pathlib import Path
import hashlib,json,sys
R=Path(__file__).resolve().parents[1];O=R/'private/bedrock-v018/reference'
MAP={'minecraft:coal:0':14,'minecraft:emerald':39,'minecraft:stone_axe':242,'minecraft:stone_pickaxe':241,'minecraft:iron_ingot':37,'minecraft:stick':15,'minecraft:arrow':36,'minecraft:white_wool':29,'minecraft:stone':3,'minecraft:glass':None}
JOBS={'tool_smith':'smithing_table','weapon_smith':'grindstone','armorer':'blast_furnace','fletcher':'fletching_table','shepherd':'loom','farmer':'composter','fisherman':'barrel','librarian':'lectern','cartographer':'cartography_table','leather_worker':'cauldron','stone_mason':'stonecutter','cleric':'brewing_stand','butcher':'smoker'}
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def version(name):return ()if name=='vanilla'else tuple(map(int,name.removeprefix('vanilla_').split('.')))
def compile_rows(doc):
 out=[]
 for ti,t in enumerate(doc['tiers']):
  groups=t.get('groups',[{'num_to_select':-1,'trades':t.get('trades',[])}])
  for gi,g in enumerate(groups):
   for oi,o in enumerate(g['trades']):
    # Preserve multi-input/choice/random quantity/functions explicitly. Never flatten into invented recipes.
    row={'tier_index':ti,'group_index':gi,'option_index':oi,'num_to_select':g.get('num_to_select',-1),'unlock_xp':t.get('total_exp_required',0),'wants':o['wants'],'gives':o['gives'],'trader_exp':o.get('trader_exp',1),'max_uses':o.get('max_uses',12),'reward_exp':o.get('reward_exp',True)}
    supported=all('item'in x and MAP.get(x['item'])is not None and isinstance(x.get('quantity',1),int)and not x.get('functions')for x in o['wants']+o['gives'])
    row['current_native_direct_mapping']=supported
    if supported:
     row['native_inputs']=[{'id':MAP[x['item']],'count':x.get('quantity',1)}for x in o['wants']]
     row['native_outputs']=[{'id':MAP[x['item']],'count':x.get('quantity',1)}for x in o['gives']]
    out.append(row)
 return out
entries=json.loads((O/'catalogue.json').read_text(encoding='utf-8'));tables={}
for e in entries:
 if e['member'].endswith('_trades.json'):tables.setdefault(e['member'],[]).append(e)
result={};blocked={}
for name,layers in tables.items():
 e=max(layers,key=lambda x:version(x['pack']))
 if e['encoding']!='JSONC':blocked[name]={'layer':e['pack'],'reason':'Latest installed candidate is MCB; no silent fallback','sha256':e['sha256']};continue
 p=R/e['copy'];doc=json.loads(p.read_text(encoding='utf-8'));rows=compile_rows(doc);profession=name.removesuffix('_trades.json')
 result[profession]={'candidate_layer':e['pack'],'source_archive':e['archive'],'source_entry_sha256':e['sha256'],'parsed_copy_sha256':sha(p),'jobsite':JOBS.get(profession),'rows':rows,'active_runtime_stack':'NOT VERIFIED'}
assert result['tool_smith']['candidate_layer']=='vanilla_1.16'
coal=next(r for r in result['tool_smith']['rows']if r['wants']==[{'item':'minecraft:coal:0','quantity':15,'price_multiplier':0.05}]);assert(coal['max_uses'],coal['trader_exp'])==(16,2)
assert any(r.get('native_inputs')==[{'id':15,'count':32}]and r.get('native_outputs')==[{'id':39,'count':1}]for r in result['fletcher']['rows'])
assert any(any('choice'in x for x in r['wants'])for r in result['shepherd']['rows'])
entity=max((e for e in entries if e['member']=='villager_v2.json'),key=lambda x:version(x['pack']));assert entity['encoding']=='JSONC';doc=json.loads((R/entity['copy']).read_text(encoding='utf-8'));en=doc['minecraft:entity'];components={}
for name,g in en.get('component_groups',{}).items():
 for key,value in g.items():
  if any(k in key for k in ['work','trade','scheduler','dweller']):components.setdefault(name,{})[key]=value
(O/'professions-normalized.json').write_text(json.dumps({'professions':result,'blocked_latest_MCB':blocked},indent=2),encoding='utf-8')
(O/'villager-work-components.json').write_text(json.dumps({'layer':entity['pack'],'source_sha256':entity['sha256'],'component_groups':components,'resupply_events':{k:v for k,v in en.get('events',{}).items()if any(s in k for s in ['work','resupply','profession'])}},indent=2),encoding='utf-8')
report={'pass':True,'scope':'Reference compilation only, NOT engine implementation/build/runtime acceptance','professions_compiled':list(result),'blocked_latest_MCB':blocked,'rows':sum(len(x['rows'])for x in result.values()),'directly_mappable_rows':sum(r['current_native_direct_mapping']for x in result.values()for r in x['rows']),'native_mapping_is_not_complete_trade_selection':True,'latest_layer_is_candidate_not_observed_runtime':True,'stock_XP_v017_discrepancy_confirmed':True,'entity_layer':entity['pack'],'normalized_sha256':sha(O/'professions-normalized.json'),'work_components_sha256':sha(O/'villager-work-components.json'),'physical_v018':'NOT TESTED','build_v018':'NOT STARTED'}
(R/'reports/v018-profession-preparation.json').write_text(json.dumps(report,indent=2),encoding='utf-8');print(json.dumps(report,indent=2))
