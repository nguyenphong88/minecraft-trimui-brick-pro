
from pathlib import Path
import hashlib,json,shutil,zipfile
R=Path(__file__).resolve().parents[1];P=R/'package-v024';PRIVATE=R/'private/ready-to-copy-v024';APP=P/'Apps/BrickRust'
def sha(p):
 with Path(p).open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(Path(p).read_text(encoding='utf-8-sig'))
elf=sha(R/'build/brickrust');build=read(R/'reports/build.json');assert build['elf_sha256']==elf and build['abi']['max_glibc']<=[2,33]
paths={'async-save':R/'reports/v024-async-save-arm64.json','foliage':R/'reports/v024-foliage-arm64.json','save-mainloop':R/'private/bedrock-v024/save-mainloop-arm64/result.json','environment':R/'private/bedrock-v024/environment-arm64/result.json','tools':R/'private/bedrock-v024/tools-arm64/result.json','modules':R/'reports/v024-legacy-modules-arm64.json','mainloop':R/'private/bedrock-v024/mainloop-arm64/result.json','production':R/'private/bedrock-v024/production-arm64/result.json','containers':R/'private/bedrock-v024/containers-arm64/result.json','stress':R/'private/bedrock-v024/stress-arm64/result.json','wide':R/'private/bedrock-v024/wide-arm64/result.json','launcher':R/'reports/v024-launcher-arm64.json','performance':R/'private/bedrock-v024/performance-arm64/result.json','core':R/'reports/v024-core-arm64.json'}
gates={}
for n,p in paths.items():
 j=read(p);assert j['pass']and j['native_elf_sha256']==elf and j['oom_kill_samples']==['0','0'],n
 if 'checks'in j:assert all(j['checks'].values()),n
 gates[n]=j
assert gates['wide']['checks']['play_save_reopen']and gates['mainloop']['checks']['travel350_save_reopen']
assert read(R/'reports/v024-installed-source-integrity.json')['pass']
assert read(R/'reports/v024-production-contract.json')['pass']
assert read(R/'reports/v024-tools-contract.json')['pass_contract']
assert read(R/'reports/v024-checklist-validation.json')['pass']
assert read(R/'reports/v024-fixture-inputs.json')['pass']
tex=read(R/'reports/v024-expansion-textures.json');assert tex['originals_unchanged']and sha(tex['output'])==tex['sha256']
for p,h in tex['sources_sha256'].items():assert sha(p)==h
visual=read(R/'reports/v024-visual-review.json');assert visual['pass']and visual['native_elf_sha256']==elf
for rel,h in visual['files_sha256'].items():assert sha(R/rel)==h
assert not P.exists()and not PRIVATE.exists(),'Refuse overwrite previous artifact'
APP.mkdir(parents=True);template=R/'package/Apps/BrickRust'
for p in template.rglob('*'):
 if p.is_file()and'data'not in p.relative_to(template).parts and'logs'not in p.relative_to(template).parts:
  q=APP/p.relative_to(template);q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for n in ['brickrust','brickrust-supervisor']:shutil.copy2(R/'build'/n,APP/'bin'/n)
for n in ['data','logs']:(APP/n).mkdir(exist_ok=True)
p=APP/'launch.sh';p.write_text(p.read_text(encoding='utf-8').replace('0.10.0','0.24.0'),encoding='utf-8',newline='\n')
(APP/'config.json').write_text(json.dumps({'package':'local.brickrust.voxel.alpha','label':'BrickRust 0.24','icontop':'icon.png','icon':'','launch':'launch.sh','description':'Creative / Survival voxel sandbox; background autosave, underwater fog, leaf decay, interaction and tools.'},indent=2))
(APP/'build-info.json').write_text(json.dumps({'version':'0.24.0-ALPHA','native_elf_sha256':elf,'save_version':19,'world':[384,48,384],'physical_TG4040':'NOT TESTED','full_Bedrock_parity':False},indent=2))
for p in (R/'release-v024-docs').glob('*.txt'):shutil.copy2(p,P/p.name)
checkdir=P/'Checklist';checkdir.mkdir()
for name in ['BEDROCK-CHECKLIST.html','BEDROCK-CHECKLIST.json','BEDROCK-CONTENT-CHECKLIST.json','BEDROCK-CHECKLIST.txt','BEDROCK-CHECKLIST-SUMMARY.json']:shutil.copy2(R/'planning'/name,checkdir/name)
shutil.copy2(R/'research/bedrock-checklist/reference-mojang-15701fa/LICENSE.md',checkdir/'Reference-Mojang-LICENSE.txt')
shutil.copy2(R/'research/bedrock-checklist/reference-mojang-15701fa/PROVENANCE.json',checkdir/'Reference-Mojang-PROVENANCE.json')
source=P/'Source'
for folder in ['src','scripts']:
 for p in(R/folder).iterdir():
  if p.is_file()and p.suffix in ['.rs','.py','.c','.h','.ps1']:
   q=source/folder/p.name;q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for n in ['Cargo.toml','Cargo.lock','LICENSE','BUILD.txt','SAVE-FORMAT.txt','PROJECT_STATUS.txt']:shutil.copy2(R/n,source/n)
(source/'reports').mkdir()
for name in ['v024-tools-reference.json','v024-tools-contract.json','v024-checklist-validation.json','v024-fog-reference.json']:shutil.copy2(R/'reports'/name,source/'reports'/name)
(source/'Provenance').mkdir();shutil.copy2(R/'tools/provenance.json',source/'Provenance/rust-toolchain.json')
(source/'research/appearance/local-reference').mkdir(parents=True);shutil.copy2(R/'research/appearance/local-reference/read_brarchive.py',source/'research/appearance/local-reference/read_brarchive.py')
report={'version':'0.24.0-ALPHA','client_date':'2026-12-09','target':'Trimui Brick Pro TG4040 Stock OS','firmware_reference':'TG4040Stock1.1.1-20260717 Linux4.9.191/glibc2.33; currentdevice NOTVERIFIED','boot_path':'/mnt/SDCARD/Apps/BrickRust/launch.sh','windows_host':read(R/'reports/environment-v024.json'),'build':build,'native_elf_sha256':elf,'same_ELF_gates':gates,'visual':visual,'source_integrity':read(R/'reports/v024-installed-source-integrity.json'),'expansion_textures':tex,'scope':read(R/'planning/V024-BROAD-BUNDLE.json'),'source_analysis':read(R/'reports/v024-source-analysis.json'),'save_version':19,'world':[384,48,384],'runtime_logic':'Stockglibc2.33/SDL2; fixture Debian6.1 + >=291ENOSYS filter','graphics':'FixtureupstreamSDL/Mesa softpipeGLES2, NOT StockPowerVR','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False,'commercial_assets':'Public engine/source ZIP excludes proprietary game data. Private local bundle for owner only, do not redistribute.'}
(P/'BAO-CAO.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
files=[p for p in P.rglob('*')if p.is_file()];assert not any(p.suffix.lower()in['.brtex','.brpack','.brskin','.bin','.iso','.apk','.jar','.raw','.qcow2','.gz']for p in files)
m={p.relative_to(P).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in files};(P/'MANIFEST-SHA256.json').write_text(json.dumps(m,indent=2));files.append(P/'MANIFEST-SHA256.json')
target=R/'outputs/BrickRust-TG4040-0.24.0-ALPHA.zip';assert not target.exists();partial=target.with_suffix('.zip.partial')
with zipfile.ZipFile(partial,'w',zipfile.ZIP_DEFLATED,compresslevel=9)as z:
 for p in files:z.write(p,p.relative_to(P).as_posix())
with zipfile.ZipFile(partial)as z:
 assert z.testzip()is None and set(z.namelist())==set(m)|{'MANIFEST-SHA256.json'}
 for n,pin in m.items():assert hashlib.sha256(z.read(n)).hexdigest()==pin['sha256']and len(z.read(n))==pin['bytes']
partial.rename(target);privateapp=PRIVATE/'Apps/BrickRust';shutil.copytree(APP,privateapp)
shutil.copy2(R/'private/bedrock-v012/pack/bedrock.brpack',privateapp/'data/bedrock.brpack');shutil.copy2(tex['output'],privateapp/'data/expansion.brtex');(privateapp/'data/skins').mkdir()
for p in(R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins').glob('*.brskin'):shutil.copy2(p,privateapp/'data/skins'/p.name)
for p in P.glob('*.txt'):shutil.copy2(p,PRIVATE/p.name)
shutil.copytree(P/'Checklist',PRIVATE/'Checklist');shutil.copy2(P/'BAO-CAO.json',PRIVATE/'BAO-CAO.json');e=PRIVATE/'Evidence-PRIVATE';e.mkdir()
for group in ['environment','save-mainloop','tools','mainloop','production','containers','stress','wide','performance']:
 for n in gates[group]['frames_sha256']:shutil.copy2(R/('private/bedrock-v024/'+group+'-arm64')/(n+'.png'),e/(group+'-'+n+'.png'))

pm={p.relative_to(PRIVATE).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in PRIVATE.rglob('*')if p.is_file()};(PRIVATE/'MANIFEST-SHA256.json').write_text(json.dumps(pm,indent=2))
for rel,pin in pm.items():assert sha(PRIVATE/rel)==pin['sha256']
assert not list(privateapp.rglob('world*.bin'))and not any(p.is_file()for p in(privateapp/'logs').rglob('*'))
result={'zip':str(target),'zip_bytes':target.stat().st_size,'zip_sha256':sha(target),'engine_zip_entries':len(files),'personal_ready_to_copy':str(privateapp),'personal_files':len(pm),'native_elf_sha256':elf,'all_entries_crc_sha256_verified':True,'all_personal_files_SHA_verified':True,'no_worlds_accounts_logs':True,'physical_TG4040':'NOT TESTED'};(R/'reports/package-v024.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))

