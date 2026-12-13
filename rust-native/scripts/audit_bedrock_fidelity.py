"""Read-only local Bedrock reference resolver. Private results are NOT release assets.
Version-folder ordering is an explicitly unverified candidate, never game-runtime proof.
"""
from pathlib import Path,PurePosixPath
import argparse,hashlib,io,json,re,struct,sys,xml.etree.ElementTree as ET,zlib
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'research/appearance/local-reference'))
from read_brarchive import read_archive
TARGETS=('player','humanoid','villager','zombie','skeleton','creeper','spider','enderman','ghast','bee','witch','slime','sheep','pig','cow','chicken')

def digest(b):return hashlib.sha256(b).hexdigest()
def relevant(n):return any(re.search(r'(^|[./_])'+t+r'([./_]|$)',n.lower()) for t in TARGETS)
def version_key(p):
 if p.name=='vanilla':return (0,)
 return (1,)+tuple(map(int,p.name.removeprefix('vanilla_').split('.')))
def geometries(j):
 if 'minecraft:geometry' in j:return j['minecraft:geometry']
 return [dict(v,description={'identifier':k,'texture_width':v.get('texturewidth',64),'texture_height':v.get('textureheight',32)}) for k,v in j.items() if k.startswith('geometry.') and isinstance(v,dict)]
def normalize(g):
 desc=g.get('description',{});bones=g.get('bones',[]);names=[b['name'] for b in bones]
 duplicates=sorted({n for n in names if names.count(n)>1})
 for b in bones:
  if b.get('parent') and b['parent'] not in names:continue # inherited geometry: retained, never flattened as complete
  ancestors=set();current=b
  while current.get('parent') in names:
   if current['name'] in ancestors:raise ValueError('cyclic bones')
   ancestors.add(current['name']);current=bones[names.index(current['parent'])]
 result={'identifier':desc.get('identifier'),'texture_size':[desc.get('texture_width',g.get('texturewidth')),desc.get('texture_height',g.get('textureheight'))],'duplicate_bone_names':duplicates,'units_per_block':16,'external_parents':sorted({b['parent'] for b in bones if b.get('parent') and b['parent'] not in names}),'inheritance':desc.get('identifier','').split(':')[1:],'bones':[]}
 for b in bones:
  bone={k:b[k] for k in ('name','parent','pivot','rotation','bind_pose_rotation','mirror','neverRender','reset','locators','poly_mesh') if k in b}
  bone['cubes']=[]
  for c in b.get('cubes',[]):
   for k in ('origin','size'):
    if len(c.get(k,[]))!=3 or not all(isinstance(v,(int,float)) for v in c[k]):raise ValueError('cube '+k)
   bone['cubes'].append(dict(c))
  result['bones'].append(bone)
 return result

class Audit:
 def __init__(self,install,out):self.install=install;self.out=out;self.sources={};self.entries={};self.history={};self.packs={};self.archive_count=0;self.loose_count=0;self.texture_metadata_layers=[]
 def read(self,p):
  p=p.resolve();b=p.read_bytes();self.sources[str(p)]={'sha256':digest(b),'bytes':len(b)};return b
 def put(self,kind,name,data,source):
  if '\\' in name or '..' in PurePosixPath(name).parts or PurePosixPath(name).is_absolute():raise ValueError('unsafe resource name')
  if kind=='resource_packs' and name in ('textures/terrain_texture.json','textures/flipbook_textures.json'):
   value=json.loads(data.decode('utf-8-sig'))
   self.texture_metadata_layers.append({'name':name,'source':source,'value':value})
  key=kind+'/'+name;record={'data':data,'source':source,'sha256':digest(data)};self.entries[key]=record;self.history.setdefault(key,[]).append({'source':source,'sha256':record['sha256']})
 def load(self):
  for kind in ('resource_packs','behavior_packs'):
   root=self.install/'data'/kind
   packs=sorted([p for p in root.iterdir() if p.is_dir() and (p.name=='vanilla' or re.fullmatch(r'vanilla_\d+(\.\d+)+',p.name))],key=version_key);self.packs[kind]=[p.name for p in packs]
   for pack in packs:
    for manifest in ('manifest.json','manifest_publish.json'):
     if (pack/manifest).is_file():self.read(pack/manifest)
    archive_root=pack/'__brarchive'
    for arc in sorted(archive_root.rglob('*.brarchive')):
     rel=arc.relative_to(archive_root).as_posix()
     if kind=='resource_packs':
      use=rel in ('models/entity.brarchive','entity.brarchive','animations.brarchive','animation_controllers.brarchive','render_controllers.brarchive','textures.brarchive') or rel.startswith('textures/') and (rel=='textures/blocks.brarchive' or rel.startswith('textures/entity'))
     else:use=rel in ('entities.brarchive','recipes.brarchive','items.brarchive','spawn_rules.brarchive') or rel.startswith('trading')
     if not use:continue
     self.read(arc);items=read_archive(arc);self.archive_count+=1
     # read_archive validates table and payload bounds; no archive paths executed.
     prefix=rel.removesuffix('.brarchive')
     for name,data in items.items():self.put(kind,prefix+'/'+name,data,str(arc)+'::'+name)
    # Loose resources can coexist with archived entries (not assumed empty).
    for pattern in ('models/entity/*.json','entity/*.json','animations/*.json','animation_controllers/*.json','render_controllers/*.json','textures/*.json','textures/blocks/*.png','textures/blocks/*.tga','textures/entity/**/*.png','textures/entity/**/*.tga','entities/*.json','recipes/*.json','items/*.json'):
     for f in pack.glob(pattern):self.put(kind,f.relative_to(pack).as_posix(),self.read(f),str(f));self.loose_count+=1
 def write_private(self,rel,b):
  q=self.out/rel;q.parent.mkdir(parents=True,exist_ok=True)
  if q.exists() and q.read_bytes()!=b:raise FileExistsError('refuse overwrite changed private reference '+str(q))
  if not q.exists():q.write_bytes(b)
 def run(self):
  self.out.mkdir(parents=True,exist_ok=True);identity=ET.fromstring(self.read(self.install/'appxmanifest.xml')).find('{http://schemas.microsoft.com/appx/manifest/foundation/windows10}Identity').attrib
  self.load();selected={};models=[];entities={};behaviors={};recipes={};water={};texture_refs=set();all_queries=set()
  for key,rec in self.entries.items():
   category,name=key.split('/',1)
   if not name.endswith('.json'):continue
   try:j=json.loads(rec['data'].decode('utf-8-sig'))
   except (ValueError,UnicodeDecodeError):continue
   take=False
   if category=='resource_packs' and name.startswith('models/entity/') and relevant(name):
    for g in geometries(j):
     normalized=normalize(g);normalized['source_entry']=key;models.append(normalized)
    take=True
   if name.startswith('entity/') and relevant(name):
    e=j.get('minecraft:client_entity',{}).get('description',{});entities[key]={'identifier':e.get('identifier'),'geometry':e.get('geometry',{}),'textures':e.get('textures',{}),'materials':e.get('materials',{}),'scripts':e.get('scripts',{}),'animations':e.get('animations',{}),'render_controllers':e.get('render_controllers',[])}
    texture_refs.update(v for v in e.get('textures',{}).values() if isinstance(v,str));take=True
   if category=='behavior_packs' and name.startswith('entities/') and relevant(name):
    e=j.get('minecraft:entity',{});components=e.get('components',{});behaviors[key]={'identifier':e.get('description',{}).get('identifier'),'components':components,'component_groups':e.get('component_groups',{}),'events':e.get('events',{})};take=True
   if category=='behavior_packs' and name.startswith('recipes/') and any(s in name for s in ('bed_','chest.','furnace.','furnace_cobblestone','furnace_log','furnace_wood','torch','wooden_door','wooden_pickaxe','stone_pickaxe','stone_axe')):recipes[key]=j;take=True
   if category=='resource_packs' and name in ('textures/terrain_texture.json','textures/flipbook_textures.json'):
    if isinstance(j,list):water[key]=[x for x in j if 'water' in json.dumps(x).lower()]
    else:water[key]={k:v for k,v in j.get('texture_data',{}).items() if any(t in k for t in ('water','grass','dirt','stone','planks'))}
    take=True
   if category=='resource_packs' and name.startswith(('animations/','animation_controllers/','render_controllers/')):
    all_queries.update(re.findall(r'(?:query|q)\.\w+',json.dumps(j)))
    if relevant(name) or any(s in name for s in ('humanoid','quadruped','common')):take=True
   if take:
    selected[key]={'source':rec['source'],'sha256':rec['sha256'],'override_count':len(self.history[key])-1}
    self.write_private('raw/'+key,rec['data'])
  skins=[];skinbase=self.install/'data/skin_packs/vanilla';skininfo=json.loads(self.read(skinbase/'skins.json'));skinmodel=json.loads(self.read(skinbase/'geometry.json'))
  for g in geometries(skinmodel):
   normalized=normalize(g);normalized['source_entry']='data/skin_packs/vanilla/geometry.json';models.append(normalized)
  for skin in skininfo['skins']:
   if skin['localization_name'] not in ('Steve','Alex'):continue
   p=skinbase/skin['texture'];raw=self.read(p);im=Image.open(io.BytesIO(raw)).convert('RGBA');assert im.size==(64,64)
   rgba=im.tobytes();slim=skin['geometry'].endswith('Slim');header=b'BRKSKN01'+struct.pack('<HHI',64,64,int(slim));payload=header+rgba;payload+=struct.pack('<I',zlib.crc32(payload))
   assert len(payload)==16404 and payload[16:16400]==rgba and struct.unpack_from('<I',payload,16400)[0]==zlib.crc32(payload[:16400])
   dest='compatible-skins/data/skins/Bedrock'+skin['localization_name']+'.brskin';self.write_private(dest,payload)
   skins.append({'name':skin['localization_name'],'geometry':skin['geometry'],'source':str(p),'source_sha256':digest(raw),'rgba_sha256':digest(rgba),'private_output':dest,'file_sha256':digest(payload),'pixel_exact':True})
  textures={};missing=[]
  for ref in sorted(texture_refs|{'textures/blocks/water_still_grey','textures/blocks/water_flow_grey','textures/blocks/water_still','textures/blocks/water_flow'}):
   found=next(((k,self.entries[k])for ext in ('.png','.tga') if (k:='resource_packs/'+ref+ext) in self.entries),None)
   if not found:missing.append(ref);continue
   k,rec=found
   try:im=Image.open(io.BytesIO(rec['data']));im.load()
   except Exception as ex:raise ValueError('texture decode '+k) from ex
   textures[k]={'source':rec['source'],'size':list(im.size),'mode':im.mode,'sha256':rec['sha256'],'override_count':len(self.history[k])-1};self.write_private('raw/'+k,rec['data'])
  # These metadata files are sparse across version packs. A last-file-only
  # lookup silently lost vanilla water entries. Preserve every observed layer,
  # and mark per-tile merging as a candidate pending original-runtime checks.
  terrain={};flip={};water_layers=[]
  for layer in self.texture_metadata_layers:
   value=layer['value']
   if layer['name'].endswith('terrain_texture.json'):
    entries={k:v for k,v in value.get('texture_data',{}).items() if 'water' in k}
    for k,v in entries.items():terrain[k]={'value':v,'source':layer['source']}
   else:
    entries=[v for v in value if 'water' in json.dumps(v).lower()]
    for v in entries:flip[v['atlas_tile']]={'value':v,'source':layer['source']}
   if entries:water_layers.append({'name':layer['name'],'source':layer['source'],'entries':entries})
  water={'all_observed_water_metadata_layers':water_layers,'candidate_merged_terrain_tiles':terrain,'candidate_merged_flipbooks':flip,'merge_status':'candidate per-tile override; engine active stack NOT OBSERVED'}
  executable=self.install/'Minecraft.Windows.exe';native={}
  if executable.exists():
   raw=self.read(executable);off=struct.unpack_from('<I',raw,0x3c)[0];assert raw[off:off+4]==b'PE\0\0';machine=struct.unpack_from('<H',raw,off+4)[0];native={'path':str(executable),'sha256':digest(raw),'bytes':len(raw),'pe_machine':hex(machine),'architecture':'x86_64' if machine==0x8664 else 'OTHER','arm64_linux_executable':False,'code_decompiled_or_executed':False}
  unchanged=all(digest(Path(p).read_bytes())==v['sha256'] for p,v in self.sources.items());assert unchanged
  report={'target':'Bedrock per user confirmation 2026-12-05','installed_package':dict(identity),'reference_resolution':'CANDIDATE vanilla then versioned vanilla packs in numeric folder order; active engine pack stack NOT OBSERVED. No claim of exact current render or behavior until in-game comparison. Experimental/education/platform packs excluded.','pack_layers':self.packs,'archives_read':self.archive_count,'loose_entries_read':self.loose_count,'resolved_entry_count':len(self.entries),'selected_entries':selected,'selected_models':models,'client_entities':entities,'entity_behaviors':behaviors,'recipe_reference':recipes,'water_texture_metadata':water,'selected_textures':textures,'missing_texture_references':missing,'queries_seen':sorted(all_queries),'native_executable':native,'source_hashes':self.sources,'all_sources_unchanged':unchanged,'skin_imports':skins,'runtime_changes':'NONE; local reference preparation only','asset_outputs':'PRIVATE LOCAL ONLY; excluded from distributable ZIP and package/','water_simulation':'NOT recovered from resource textures or entity JSON. Source/falling/level/tick/flow/source-regeneration/waterlogging/bucket/current/oxygen tests required in original Bedrock.','physical_Trimui':'NOT TESTED','original_Bedrock_runtime_comparison':'NOT TESTED'}
  (self.out/'audit.json').write_text(json.dumps(report,indent=2),encoding='utf-8',newline='\n')
  print(json.dumps({'package':dict(identity),'sources_unchanged':unchanged,'sources':len(self.sources),'archives':self.archive_count,'models':len(models),'textures':len(textures),'missing_textures':len(missing),'skins_exact':len(skins),'native':native['architecture'],'runtime_changes':'NONE','report':str(self.out/'audit.json')},indent=2))

def main():
 p=argparse.ArgumentParser();p.add_argument('--install',type=Path,default=Path('D:/XboxGames/Minecraft for Windows/Content'));p.add_argument('--out',type=Path,default=ROOT/'private/bedrock-fidelity-2026-12-05');a=p.parse_args();out=a.out.resolve();allowed=ROOT.resolve()
 if not out.is_relative_to(allowed) or out.is_relative_to(allowed/'package') or out.is_relative_to(allowed/'outputs'):raise SystemExit('Private audit must stay inside project and outside package/outputs')
 if not (a.install/'appxmanifest.xml').is_file():raise SystemExit('Bedrock install not found; no outputs generated')
 Audit(a.install,out).run()
if __name__=='__main__':main()
