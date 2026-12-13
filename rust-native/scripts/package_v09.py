"""Build public engineZIP and PRIVATE ready-to-copy app separately, strictsameELFgates."""
from pathlib import Path
import hashlib,json,shutil,stat,zipfile
R=Path(__file__).resolve().parents[1];P=R/'package-v09';APP=P/'Apps/BrickRust';OUT=R/'outputs';PRIVATE=R/'private/ready-to-copy-v09';REF=R/'private/bedrock-fidelity-2026-12-05'
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(p.read_text(encoding='utf-8-sig'))
elf=sha(R/'build/brickrust');build=read(R/'reports/build.json');assert build['elf_sha256']==elf and build['abi']['max_glibc']<=[2,33]
gates={}
for n,p in {'core':R/'reports/core-arm64.json','objects':R/'reports/objects-v08/result.json','appearance':R/'reports/appearance-arm64/result.json','ui':R/'reports/ui-arm64/result.json','feedback':R/'reports/feedback-arm64/result.json','launcher':R/'reports/launcher-arm64.json','private_gameplay':REF/'arm64-play-v09/result.json'}.items():
 j=read(p);assert j['pass'] and j['native_elf_sha256']==elf,n;gates[n]=j
reference=read(REF/'arm64-v09/result.json');assert reference['loader_render_smoke_pass'] and reference['actual_v5_backup_to_v6_exact_state'] and reference['native_elf_sha256']==elf;gates['reference']=reference
held=read(REF/'arm64-held-light-v09/result.json');assert held['loader_render_smoke_pass'] and held['native_elf_sha256']==elf and held['placed_torch_lamp_furnace_brighter'] and held['actual_B_place_torch_lamp'] and held['actual_X_remove_torch'];gates['held_light']=held
assert gates['private_gameplay']['supervisor_duplicate_term_no_orphan']=='PASS'
assert all(j.get('oom_kill_samples',['0','0'])==['0','0'] for j in gates.values())
assert gates['ui']['qemu_exit']==0 and not gates['ui']['postprocess_recovery']
assert gates['objects']['actual_v4_to_v6_bytebackup_state_preserved']
visual=read(R/'reports/visual-review-v09.json');assert visual['native_elf_sha256']==elf and visual['all_frames_viewed']
for rel,h in visual['frame_sha256'].items():assert sha(R/rel)==h
pack=REF/'pack/bedrock.brpack';packmeta=read(REF/'pack/manifest.json');assert sha(pack)==packmeta['pack_sha256'] and packmeta['sources_unchanged']
assert reference.get('private_pack_sha256')==sha(pack) and gates['private_gameplay'].get('private_pack_sha256')==sha(pack) and held.get('private_pack_sha256')==sha(pack), 'Privatepackmustmatchtestedarchive'
# Explicitmanifest,nevercopyoldstageddata/worlds/logs/obsoleteevidence.
for d in ['bin','data','logs','licenses']:(APP/d).mkdir(parents=True,exist_ok=True)
old=R/'package/Apps/BrickRust'
for n in ['launch.sh','input.cfg','icon.png','LICENSE']:shutil.copy2(old/n,APP/n)
for p in (old/'licenses').rglob('*'):
 if p.is_file():q=APP/'licenses'/p.relative_to(old/'licenses');q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for n in ['brickrust','brickrust-supervisor']:shutil.copy2(R/'build'/n,APP/'bin'/n)
(APP/'config.json').write_text(json.dumps({'package':'local.brickrust.voxel.alpha','label':'BrickRust 0.9','icontop':'icon.png','icon':'','launch':'launch.sh','description':'Native ARM64 consolidated test: reference models, fluid, camera, crafting. Stock TG4040.'},indent=2),encoding='utf-8',newline='\n')
(APP/'THIRD-PARTY.txt').write_text('Original Rust engine MIT. Ruststd MIT/Apache2/componentnotices inlicenses. StockSDL2/glibc/EGL/GLES supplied bydevice,not bundled. No JVM/emulator ondevice. PublicengineZIP contains noMojangcode/assets/accounts/worlds. Optionalexternal bedrock.brpack and importedBedrockskins in PRIVATElocalapp come from userownedinstalledBedrock, remain proprietary and are not covered by engineMIT. Do not redistribute those private resources. Source/tool origins andhashes inBAO-CAO.json/Source/Provenance.\n',encoding='utf-8')
info={'version':'0.9.0-ALPHA','native_elf_sha256':elf,'supervisor_sha256':sha(R/'build/brickrust-supervisor'),'physical_TG4040':'NOT TESTED','reference_pack':'optional local userowned assets,not inpublicengineZIP'};(APP/'build-info.json').write_text(json.dumps(info,indent=2),encoding='utf-8',newline='\n')
for p in (R/'release-v09-docs').glob('*.txt'):shutil.copy2(p,P/p.name)
source=P/'Source'
for d in ['src','scripts']:
 for p in (R/d).iterdir():
  if p.is_file()and p.suffix in ['.rs','.py','.c','.h','.ps1']:q=source/d/p.name;q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for n in ['Cargo.toml','Cargo.lock','LICENSE','BUILD.txt','SAVE-FORMAT.txt','PROJECT_STATUS.txt']:shutil.copy2(R/n,source/n)
(source/'research/appearance/local-reference').mkdir(parents=True,exist_ok=True);shutil.copy2(R/'research/appearance/local-reference/read_brarchive.py',source/'research/appearance/local-reference/read_brarchive.py')
(source/'Provenance').mkdir(exist_ok=True);shutil.copy2(R/'tools/provenance.json',source/'Provenance/rust-toolchain.json')
(P/'Tools').mkdir(exist_ok=True);shutil.copy2(R/'scripts/import_skin.py',P/'Tools/import_skin.py');shutil.copy2(R/'package/Tools/README.txt',P/'Tools/README.txt')
(P/'Evidence').mkdir(exist_ok=True)
# Publicevidenceonlynativeengineownart;privateBedrockscreenshotsremainprivate.
for rel,h in visual['frame_sha256'].items():
 p=R/rel
 if not rel.startswith('private/'):
  dest=P/'Evidence'/(p.parent.name+'-'+p.name);shutil.copy2(p,dest)
shutil.copy2(R/'reports/ui-arm64/audio-demo.wav',P/'Evidence/audio-demo.wav')
report={'package':'BrickRust-TG4040-0.9.0-ALPHA','client_date':'2026-12-05','target':'Trimui Brick Pro TG4040 StockOS','firmware_reference':'Stockv1.1.1-20260717 Linux4.9.191/glibc2.33; currentdeviceNOTVERIFIED','boot_path':'/mnt/SDCARD/Apps/BrickRust/launch.sh','windows_host':read(R/'reports/environment.json'),'native_elf_sha256':elf,'build':build,'gates':gates,'visual':visual,'private_pack_metadata':packmeta,'save_version':6,'physical_TG4040':'NOT TESTED','actual_Bedrock_runtime_parity':'NOT TESTED','full_Bedrock_parity':False,'features':['Bedrockfirstpersonvisibility/emptyhandoriginalpose/noarmoverordinaryitems/manualtoolcarry/1st3rditemscale','4nearestplacedtorchglowstonefurnacelights/BplaceXremove/lightoff/furnacefacingfire','sourcegeometry9/playerclassic-slim7mobs/privateatlas/UV/hierarchy/posematrixcache','originalterraintextures/animatedwatertextures/privatepack','thirdpersonplaycamera/wallray/settings','source/flowlevels/falling/retraction/2sourceregeneration/connectedcorners/damdisplacement/boundedupdates','oxygen/drowning/recovery/savedtimers','wool/animalrawmeatdrops/bed3planks3wool/door3/furnace10s8items','existingaudio/music/weather/crafting/tools/chest/furnace/bed/door/torch/plants/growth/3slots/gamepad/emotes/skins'],'limits':['lighting4nearest/noocclusionthroughwalls;noheldtorchworldlight;noWalltorch','nativeheldpose notexactBedrockattachable','notfullMinecraftengine;finite192world/customseed','nativeanimationMolangsubset/defaultadulttextures/Villagerunemployedplains','CreeperSkeletonvisuals uselegacyAI:noexplosion/arrows','inventoryaggregate notslotstack;rawmeatnotconsumable','noactualbuckets/waterlogging/lava/currents/underwaterfog/fullpathfinding/foodhunger/breeding/armor/redstone/MP/dimensions','fluidqueue rebuilt fromsavedcells afterload;fractionalclockpreserved','noMinecraftworld/protocol/modcompatibility'],'artifact_policy':'PublicZIP contains onlyengine/source/originalart andfixtureevidence. FullprivateAppfolder has userowned localreferencepack;doNOTredistribute. Noaccount/world data used.','performance':'QEMU/Mesa RAM/FPS are not PowerVR/TG4040 numbers. Cap30setting not measureddeviceFPS.'}
report['fixture_timeout_investigation']=read(R/'reports/v09-ui-timeout-investigation.json')
report['bedrock_parity_acceptance']=read(R/'research/bedrock-fidelity/PARITY-ACCEPTANCE.json')
(P/'BAO-CAO.json').write_text(json.dumps(report,indent=2),encoding='utf-8',newline='\n')
(P/'KIEM-THU.txt').write_text((R/'release-v09-docs/KIEM-THU.txt').read_text(encoding='utf-8')+'\nELF SHA256: '+elf+'\n',encoding='utf-8',newline='\n')
assert not any(p.is_file() for p in (APP/'data').rglob('*'));assert not any(p.is_file()for p in (APP/'logs').rglob('*'))
files=[p for p in sorted(P.rglob('*'))if p.is_file()and p.name!='MANIFEST-SHA256.json']
for p in files:
 assert p.suffix not in ['.brpack','.brskin','.dll','.so','.raw','.qcow2','.jar'];assert not p.name.endswith('.cpio.gz')
 if p.suffix=='.sh':assert b'\r'not in p.read_bytes()and not p.read_bytes().startswith(b'\xef\xbb\xbf')
manifest={p.relative_to(P).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in files};(P/'MANIFEST-SHA256.json').write_text(json.dumps(manifest,indent=2),encoding='utf-8');files.append(P/'MANIFEST-SHA256.json')
target=OUT/'BrickRust-TG4040-0.9.0-ALPHA.zip';assert not target.exists(),'Refuse overwriteexistingrelease';partial=target.with_suffix('.zip.partial')
with zipfile.ZipFile(partial,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=6)as z:
 for p in files:
  name=p.relative_to(P).as_posix();zi=zipfile.ZipInfo(name);zi.create_system=3;zi.external_attr=(stat.S_IFREG|(0o755 if name.endswith('.sh')or name.startswith('Apps/BrickRust/bin/')else 0o644))<<16;zi.compress_type=zipfile.ZIP_DEFLATED;z.writestr(zi,p.read_bytes())
with zipfile.ZipFile(partial)as z:
 assert z.testzip()is None and set(z.namelist())==set(manifest)|{'MANIFEST-SHA256.json'}
 for n,m in manifest.items():assert len(z.read(n))==m['bytes']and hashlib.sha256(z.read(n)).hexdigest()==m['sha256']
partial.replace(target);target.with_suffix('.zip.sha256').write_text(sha(target)+'  '+target.name+'\n')
# LocalpersonalApp,NOTZIPredistribution. Neverincludeuserworld/testsave/logs.
privateapp=PRIVATE/'Apps/BrickRust';assert not privateapp.exists(),'Refuse overwritepersonalapp';shutil.copytree(APP,privateapp)
shutil.copy2(pack,privateapp/'data/bedrock.brpack');(privateapp/'data/skins').mkdir()
for p in (REF/'compatible-skins/data/skins').glob('*.brskin'):shutil.copy2(p,privateapp/'data/skins'/p.name)
# Newinstallhasnoselectionfile;catalogprefersBedrockAlex. Existingselectionpreservedonupdate.
for n in ['README.txt','HUONG-DAN.txt','TEST-MOT-LUOT.txt','BAO-CAO.json','KIEM-THU.txt']:shutil.copy2(P/n,PRIVATE/n)
(PRIVATE/'Evidence-PRIVATE').mkdir()
for name in reference['frames']:shutil.copy2(REF/'arm64-v09'/(name+'.png'),PRIVATE/'Evidence-PRIVATE'/('reference-'+name+'.png'))
for name in held['frames']:shutil.copy2(REF/'arm64-held-light-v09'/(name+'.png'),PRIVATE/'Evidence-PRIVATE'/('held-'+name+'.png'))
private_manifest={p.relative_to(PRIVATE).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in PRIVATE.rglob('*')if p.is_file()};(PRIVATE/'MANIFEST-SHA256.json').write_text(json.dumps(private_manifest,indent=2),encoding='utf-8')
for rel,rec in private_manifest.items():assert sha(PRIVATE/rel)==rec['sha256']
assert not list(privateapp.rglob('world*.bin')) and not any(p.is_file()for p in (privateapp/'logs').rglob('*'))
summary={'zip':str(target),'zip_bytes':target.stat().st_size,'zip_sha256':sha(target),'engine_zip_entries':len(files),'public_assets':'NoMinecraftassets','personal_ready_to_copy':str(PRIVATE/'Apps'),'personal_files':len(private_manifest),'personalpack_sha256':sha(privateapp/'data/bedrock.brpack'),'native_elf_sha256':elf,'all_entries_crc_sha256_verified':True,'all_personal_files_SHA_verified':True,'no_worlds_accounts_logs':True,'physical_TG4040':'NOT TESTED'};(R/'reports/package-v09.json').write_text(json.dumps(summary,indent=2),encoding='utf-8');print(json.dumps(summary,indent=2))
