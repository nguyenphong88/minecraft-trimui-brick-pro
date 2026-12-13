from pathlib import Path
import json,hashlib,xml.etree.ElementTree as ET
R=Path(__file__).resolve().parents[1];I=Path('D:/XboxGames/Minecraft for Windows/Content')
def sha(p):
 with Path(p).open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
a=json.loads((R/'private/bedrock-fidelity-2026-12-05/audit.json').read_text())['source_hashes'];b=json.loads((R/'private/reference-catalogue-v013/sources.json').read_text());pins={Path(p).resolve():v for p,v in a.items()};pins.update({(I/p).resolve():v for p,v in b.items()});matched=0;missing=[];changed=[]
for p,v in pins.items():
 if not p.is_file():missing.append(p.relative_to(I).as_posix());continue
 if sha(p)==v['sha256']and p.stat().st_size==v['bytes']:matched+=1
 else:changed.append(p.relative_to(I).as_posix())
used=json.loads((R/'reports/v024-expansion-textures.json').read_text())['sources_sha256'];bad=[p for p,h in used.items()if not Path(p).is_file()or sha(p)!=h];expected=json.loads((R/'reports/v023-fixture-inputs.json').read_text())['expected_inputs'];resources={'basepack':sha(R/'private/bedrock-v012/pack/bedrock.brpack')==expected['tmp/pack.brpack'],'expansion':sha(R/'private/bedrock-v024/expansion/expansion.brtex')==expected['tmp/expansion.brtex']};fog=json.loads((R/'reports/v024-fog-reference.json').read_text());fog_path=I/fog['source'].split('::')[0];resources['fog_source']=sha(fog_path)==fog['archive_sha256']
version=ET.parse(I/'appxmanifest.xml').find('.//{*}Identity').get('Version')
report={'pass':not bad and all(resources.values()),'gate_scope':'Pinned private resource snapshot and actually used archive integrity; not whole current install identity','reference_package':'1.26.6501.0 snapshot retained','current_installed_package':version,'historical_install_matches_reference':not missing and not changed,'historical_pinned_files':len(pins),'matched':matched,'missing':missing,'changed':changed,'used_asset_archives':len(used),'used_asset_sources_bad':bad,'pinned_resource_checks':resources,'original_write_operations':'NONE; read-only checks, no repair attempted','personal_account_world_data':'Not read/copied','source_policy':'Do not silently retarget baseline after external installed-package change','physical_TG4040':'NOT TESTED'};(R/'reports/v024-installed-source-integrity.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if k not in ['missing','changed']},indent=2));assert report['pass']
