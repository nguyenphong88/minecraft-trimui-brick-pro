"""Evidence tests of the read-only importer, not Bedrock gameplay parity."""
from pathlib import Path
import hashlib,io,json,struct,subprocess,sys,zlib
from PIL import Image
import audit_bedrock_fidelity as a
R=Path(__file__).resolve().parents[1];O=R/'private/bedrock-fidelity-2026-12-05';j=json.loads((O/'audit.json').read_text(encoding='utf-8'));checks={}
assert j['installed_package']['Version']=='1.26.6501.0';checks['installed_version_pinned']=True
# Numeric ordering, not lexicographic (1.21.100 must follow1.21.90).
assert sorted(map(Path,['vanilla_1.21.100','vanilla','vanilla_1.21.90']),key=a.version_key)==list(map(Path,['vanilla','vanilla_1.21.90','vanilla_1.21.100']));checks['numeric_pack_order']=True
for skin in j['skin_imports']:
 source=Image.open(skin['source']).convert('RGBA').tobytes();b=(O/skin['private_output']).read_bytes();assert b[:8]==b'BRKSKN01' and b[16:16400]==source and struct.unpack_from('<I',b,16400)[0]==zlib.crc32(b[:16400]);assert struct.unpack_from('<I',b,12)[0]==int(skin['name']=='Alex')
checks['Steve_Alex_every_RGBA_byte_and_CRC_exact']=True
for model_id,width in [('geometry.humanoid.custom',4),('geometry.humanoid.customSlim',3)]:
 g=next(g for g in j['selected_models'] if g['identifier']==model_id and g['source_entry']=='data/skin_packs/vanilla/geometry.json');bones={b['name']:b for b in g['bones']};assert bones['head']['cubes'][0]['size']==[8,8,8];assert bones['body']['cubes'][0]['size']==[8,12,4];assert bones['leftArm']['cubes'][0]['size']==[width,12,4];assert bones['rightArm']['cubes'][0]['size']==[width,12,4];assert len(bones)==17
checks['actual_player_dimensions_17bones_classic4_slim3']=True
assert len(j['water_texture_metadata']['candidate_merged_terrain_tiles'])>=4 and j['water_texture_metadata']['candidate_merged_flipbooks']['still_water_grey']['value']['ticks_per_frame']==2
for name,size in [('water_still_grey.png',[16,512]),('water_flow_grey.png',[32,1024])]:assert j['selected_textures']['resource_packs/textures/blocks/'+name]['size']==size
checks['sparse_metadata_keeps_water_frames_and_dimensions']=True
# Every exported reference entry is byteexact against its source, not just own hash.
cache={}
for rec in j['selected_entries'].values():
 source,entry=rec['source'].split('::',1) if '::' in rec['source'] else (rec['source'],None)
 if entry:
  if source not in cache:cache[source]=a.read_archive(Path(source))
  data=cache[source][entry]
 else:data=Path(source).read_bytes()
 assert a.digest(data)==rec['sha256']
checks['all_selected_entries_match_original_archive_payloads']=True
for p,rec in j['source_hashes'].items():
 with Path(p).open('rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==rec['sha256']
checks['all820_source_files_still_unchanged']=len(j['source_hashes'])==820
# Candidate resolver must expose uncertainty instead of declaring active engine state.
assert 'NOT OBSERVED' in j['reference_resolution'] and j['original_Bedrock_runtime_comparison']=='NOT TESTED'
assert any(g['external_parents'] for g in j['selected_models']) and any(g['duplicate_bone_names'] for g in j['selected_models'])
checks['inheritance_ambiguity_and_active_stack_not_mislabeled']=True
bad=0
for name in ['../escape.json','/escape.json','x/../../escape.json','x\\escape.json']:
 try:a.Audit(Path('.'),O).put('resource_packs',name,b'{}','test')
 except ValueError:bad+=1
assert bad==4
try:a.normalize({'description':{'identifier':'test'},'bones':[{'name':'a','parent':'b'},{'name':'b','parent':'a'}]})
except ValueError:bad+=1
assert bad==5
for out in [R/'package/leak',R/'outputs/leak',R.parent/'escape']:
 proc=subprocess.run([sys.executable,'-B',str(R/'scripts/audit_bedrock_fidelity.py'),'--out',str(out)],capture_output=True,text=True,timeout=15);assert proc.returncode!=0 and not out.exists()
checks['negative_paths_cycles_and_release_asset_leak_refused']=True
result={'pass':all(checks.values()),'checks':checks,'negative_cases':8,'source_files_checked':len(j['source_hashes']),'native_logic_changed':False,'original_Bedrock_gameplay_parity':'NOT TESTED','scope':'Importer/provenance/data dimensions only; no Minecraft-like claim from these tests'}
(R/'reports/bedrock-fidelity-import-tests.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2));assert result['pass']
