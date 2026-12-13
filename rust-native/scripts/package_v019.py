# Strict release builder: all runtime gates must refer to the same final ELF.
from pathlib import Path
import hashlib,json,shutil,stat,zipfile
R=Path(__file__).resolve().parents[1];P=R/'package-v019';APP=P/'Apps/BrickRust';PRIVATE_FINAL=R/'private/ready-to-copy-v019';PRIVATE=R/'private/.ready-to-copy-v019.staging';OUT=R/'outputs';REF=R/'private/bedrock-v012';SKINS=R/'private/bedrock-fidelity-2026-12-05/compatible-skins/data/skins'
RUNREF=R/'private/bedrock-v019/wide-arm64'

def sha(p):
 with p.open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(p):return json.loads(p.read_text(encoding='utf-8-sig'))
elf=sha(R/'build/brickrust');build=read(R/'reports/build.json');assert build['elf_sha256']==elf and build['abi']['max_glibc']<=[2,33]
gates={}
for name,path in {'core':R/'reports/v019-core-arm64.json','launcher':R/'reports/v019-launcher-arm64.json','objects':R/'reports/v019-objects/result.json','integrated':RUNREF/'result.json','newlogic':R/'private/bedrock-v019/newlogic-arm64/result.json','containers':R/'private/bedrock-v019/containers-arm64/result.json','migration':R/'private/bedrock-v019/migration-arm64/result.json','economy':R/'private/bedrock-v019/economy-arm64/result.json','feedback':R/'private/bedrock-v019/feedback-arm64/result.json','review':R/'private/bedrock-v019/review-arm64/result.json','content':R/'private/bedrock-v019/content-arm64/result.json','migration13':R/'private/bedrock-v019/migration13-arm64/result.json','newhands':R/'private/bedrock-v019/newhands-arm64/result.json','hands':R/'private/bedrock-v019/hands-arm64/result.json','life':R/'private/bedrock-v019/life-arm64/result.json','stress':R/'private/bedrock-v019/stress-arm64/result.json'}.items():
 j=read(path);assert j['pass'] and j['native_elf_sha256']==elf,(name,'gate failed or stale ELF');assert j['oom_kill_samples']==['0','0'],name;gates[name]=j
assert gates['integrated']['checks']['play_save_reopen']and gates['integrated']['checks']['supervisor_no_orphan']
assert gates['integrated']['checks']['new_contracts']
assert all(gates['review']['checks'].values()) and all(gates['content']['checks'].values()) and all(gates['migration13']['checks'].values())
assert gates['content']['expansion_sha256']==sha(R/'private/bedrock-v019/expansion/expansion.brtex')
assert read(R/'reports/v019-expansion-source-integrity.json')['pass']
assert read(R/'reports/v019-recipe-reference.json')['pass']
assert sum(len(g.get('frames_sha256',{})) for g in gates.values())==121
assert all(gates['containers']['checks'].values())
assert all(gates['migration']['checks'].values())
assert all(gates['economy']['checks'].values()) and all(gates['feedback']['checks'].values())
for key in ['grid2_realbuttons_workbench','grid_pending_save_reopen','grid3_pick_cost_consumed','grid_full_rollback','B_sleep_beduse0','B_sleep_beduse1','B_sleep_beduse2','B_sleep_beduse3','water_replaces_torch','villager_source_pose']:assert gates['newlogic']['checks'][key]
for key in ['eat_held_one_item_food_not_direct_heal','eat_save_reopen','eat_cancel_no_consumption','eat_full_no_consumption','bench_before_food','craft_chain_source_counts','craft_full_rollback']:assert gates['integrated']['checks'][key]
for key in ['quickmove_button_save','collect_button_save','catalog_page2_give_axe','damaged_tools_wear_retained']:assert gates['integrated']['checks'][key]
assert read(R/'reports/v019-installed-source-integrity.json')['pass']
atlas=read(R/'reports/v012-item-atlas.json');assert atlas['pass'] and atlas['pack_sha256']==sha(REF/'pack/bedrock.brpack')
contract=read(R/'reports/v019-source-contract.json');assert contract['pass']and contract['pack_sha256']==atlas['pack_sha256']
assert gates['integrated']['private_pack_sha256']==atlas['pack_sha256'];assert read(REF/'pack/manifest.json')['sources_unchanged']
visual=read(R/'reports/v019-visual-review.json');assert visual['pass']and visual['native_elf_sha256']==elf
for path,h in visual['files_sha256'].items():assert sha(R/path)==h
assert gates['integrated']['checks']['actual_inventory_input']
assert not P.exists()and not PRIVATE.exists()and not PRIVATE_FINAL.exists(),'Refuse overwrite prior package'
APP.mkdir(parents=True)
# Only the fixed app template; generated/private input data never copied through it.
for p in (R/'package/Apps/BrickRust').rglob('*'):
 if p.is_file()and'data'not in p.relative_to(R/'package/Apps/BrickRust').parts and'logs'not in p.relative_to(R/'package/Apps/BrickRust').parts:
  q=APP/p.relative_to(R/'package/Apps/BrickRust');q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for name in ['brickrust','brickrust-supervisor']:shutil.copy2(R/'build'/name,APP/'bin'/name)
for name in ['data','logs']:(APP/name).mkdir(exist_ok=True)
p=APP/'launch.sh';p.write_text(p.read_text(encoding='utf-8').replace('0.10.0','0.19.0'),encoding='utf-8',newline='\n')
(APP/'config.json').write_text(json.dumps({'package':'local.brickrust.voxel.alpha','label':'BrickRust 0.19','icontop':'icon.png','icon':'','launch':'launch.sh','description':'Native TG4040: hand-tool swings,loose items,pickup/drop/death-respawn,farming3crops/hoe/fertilizer/bread/bakedpotato,shapelessbook,save15; retains0.18base.'},indent=2),encoding='utf-8',newline='\n')
(APP/'build-info.json').write_text(json.dumps({'version':'0.19.0-ALPHA','native_elf_sha256':elf,'supervisor_sha256':sha(R/'build/brickrust-supervisor'),'save_version':15,'reported_defect_analysis':read(R/'reports/v019-analysis.json'),'physical_TG4040':'NOT TESTED','full_Bedrock_parity':False,'private_reference_pack_sha256':atlas['pack_sha256']},indent=2),encoding='utf-8',newline='\n')
(APP/'THIRD-PARTY.txt').write_text('Original BrickRust engine MIT. Ruststd MIT/Apache2/componentnotices in licenses. StockSDL2/glibc/EGL/GLES are supplied by device. No JVM/emulator on device. Public engine/source ZIP contains no Minecraft game code/assets/accounts/worlds/OS images. Optional private bedrock.brpack, expansion.brtex and Steve/Alex skins are user-local proprietary assets, NOT MIT and NOT for redistribution. Rebuild/import them only from your own lawful installed Bedrock. Source provenance and exact test environments in BAO-CAO.json.\n',encoding='utf-8')
for p in (R/'release-v019-docs').glob('*.txt'):shutil.copy2(p,P/p.name)
source=P/'Source'
for folder in ['src','scripts']:
 for p in (R/folder).iterdir():
  if p.is_file()and p.suffix in ['.rs','.py','.c','.h','.ps1']:
   q=source/folder/p.name;q.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,q)
for n in ['Cargo.toml','Cargo.lock','LICENSE','BUILD.txt','SAVE-FORMAT.txt','PROJECT_STATUS.txt']:shutil.copy2(R/n,source/n)
(source/'Provenance').mkdir();shutil.copy2(R/'tools/provenance.json',source/'Provenance/rust-toolchain.json')
(source/'research/appearance/local-reference').mkdir(parents=True);shutil.copy2(R/'research/appearance/local-reference/read_brarchive.py',source/'research/appearance/local-reference/read_brarchive.py')
(source/'research/mcb-format-provenance').mkdir(parents=True);shutil.copy2(R/'research/mcb-format-provenance/method-pin.json',source/'research/mcb-format-provenance/method-pin.json')
report={'package':'BrickRust-TG4040-0.19.0-ALPHA','client_date':'2026-12-06','target':'Trimui Brick Pro TG4040 Stock OS','firmware_reference':'Stockv1.1.1-20260717 Linux4.9.191/glibc2.33; current device NOT VERIFIED','boot_path':'/mnt/SDCARD/Apps/BrickRust/launch.sh','windows_host':read(R/'reports/environment.json'),'build':build,'native_elf_sha256':elf,'same_ELF_gates':gates,'visual':visual,'item_atlas_RGBA':atlas,'animal_pose_bed_source_contract':contract,'save_version':15,'reported_defect_analysis':read(R/'reports/v019-analysis.json'),'physical_TG4040':'NOT TESTED','actual_Bedrock_runtime_parity':'NOT TESTED','full_Bedrock_parity':False,'limits_file':'GIOI-HAN.txt','prior_attempts':['Fixed top-layer farmland save and Creative cap-placement rollback before final ELF; reran all acceptance gates','Updated auxiliary Store parsers for save15 and reparsed unchanged scene logs','Historical v018 fixture preload overfills new registry; switched affected inventory/held views to real pinned0.18 disposable saves and supported real catalogA replay; original failure logs preserved, normal runtime unchanged'],'recipe_reference':read(R/'reports/v019-recipe-reference.json'),'expansion_textures':read(R/'reports/v019-expansion-textures.json'),'expansion_source_integrity':read(R/'reports/v019-expansion-source-integrity.json'),'native_profession_reference':read(R/'reports/v018-profession-preparation.json'),'farm_reference':read(R/'reports/v019-farm-source-analysis.json'),'hand_reference':read(R/'reports/v019-hand-source-analysis.json'),'official_references':['https://learn.microsoft.com/en-us/minecraft/creator/reference/content/entityreference/examples/entitygoals/minecraftbehavior_work?view=minecraft-bedrock-stable','https://learn.microsoft.com/en-us/minecraft/creator/documents/createtradetable?view=minecraft-bedrock-stable','https://www.minecraft.net/en-us/article/how-survive-your-first-night-minecraft','https://learn.microsoft.com/en-us/minecraft/creator/reference/content/itemreference/examples/itemcomponents/minecraft_food','https://learn.microsoft.com/en-us/minecraft/creator/reference/content/itemreference/examples/itemcomponents/minecraft_max_stack_size?view=minecraft-bedrock-stable','https://learn.microsoft.com/en-us/minecraft/creator/reference/content/entityreference/examples/entitycomponents/minecraftcomponent_explode?view=minecraft-bedrock-stable','https://github.com/Mojang/bedrock-samples/blob/main/behavior_pack/entities/creeper.json'],'private_asset_origin':'Local installed Bedrock1.26.6501.0; numeric pack ordering remains unverified active-stack candidate; source originals unchanged; no accounts or user worlds accessed'}
(P/'BAO-CAO.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
(P/'KIEM-THU.txt').write_text('PASS16sameELF ARM64 gates: core256MiB; graphics768MiB;121finalframes+112handphaseframes+11legacyobjectcases. Real B/X input farm3crops,hoe wear,fertilizer,harvest,pickup,L+Xdrop,fall death/respawn,save15reopen checked. Source archives unchanged. NoOOM in accepted runs,supervisor no orphan. CPUQEMU CortexA53x2/kernelDebian6.1+syscallfilter/Stockglibc2.33; graphicsMesa softpipe GLES2. PhysicalTG4040Stock4.9/PowerVR/ALSA/FPS/RAM NOTTESTED. FullBedrockparityFALSE. See BAO-CAO.json and GIOI-HAN.txt.\n',encoding='utf-8')
# Public package contains engine code and metadata, never local commercial resources or test saves.
files=sorted(p for p in P.rglob('*')if p.is_file())
assert not any(p.suffix in ['.brtex','.brpack','.brskin','.bin','.qcow2','.raw','.cpio','.gz','.jar','.apk','.iso']for p in files)
assert not any('private'in p.relative_to(P).parts or'world.bin'in p.name.lower()for p in files)
manifest={p.relative_to(P).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in files};(P/'MANIFEST-SHA256.json').write_text(json.dumps(manifest,indent=2),encoding='utf-8');files.append(P/'MANIFEST-SHA256.json')
target=OUT/'BrickRust-TG4040-0.19.0-ALPHA.zip';assert not target.exists();partial=target.with_suffix('.zip.partial')
with zipfile.ZipFile(partial,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=6)as z:
 for p in files:
  n=p.relative_to(P).as_posix();zi=zipfile.ZipInfo(n);zi.create_system=3;zi.external_attr=(stat.S_IFREG|(0o755 if n.endswith('.sh')or n.startswith('Apps/BrickRust/bin/')else 0o644))<<16;zi.compress_type=zipfile.ZIP_DEFLATED;z.writestr(zi,p.read_bytes())
with zipfile.ZipFile(partial)as z:
 assert z.testzip()is None and set(z.namelist())==set(manifest)|{'MANIFEST-SHA256.json'}
 for n,m in manifest.items():assert len(z.read(n))==m['bytes']and hashlib.sha256(z.read(n)).hexdigest()==m['sha256']
partial.replace(target);target.with_suffix('.zip.sha256').write_text(sha(target)+'  '+target.name+'\n',encoding='utf-8')
# Private personal folder for the user's own SD; never a redistribution ZIP.
privateapp=PRIVATE/'Apps/BrickRust';shutil.copytree(APP,privateapp);shutil.copy2(REF/'pack/bedrock.brpack',privateapp/'data/bedrock.brpack');shutil.copy2(R/'private/bedrock-v019/expansion/expansion.brtex',privateapp/'data/expansion.brtex');(privateapp/'data/skins').mkdir()
for p in SKINS.glob('*.brskin'):shutil.copy2(p,privateapp/'data/skins'/p.name)
for p in P.glob('*.txt'):shutil.copy2(p,PRIVATE/p.name)
shutil.copy2(P/'BAO-CAO.json',PRIVATE/'BAO-CAO.json');(PRIVATE/'Evidence-PRIVATE').mkdir()
for n in gates['integrated']['frames_sha256']:shutil.copy2(RUNREF/(n+'.png'),PRIVATE/'Evidence-PRIVATE'/(n+'.png'))
for n in gates['newlogic']['frames_sha256']:shutil.copy2(R/'private/bedrock-v019/newlogic-arm64'/(n+'.png'),PRIVATE/'Evidence-PRIVATE'/('new-'+n+'.png'))
for n in gates['containers']['frames_sha256']:shutil.copy2(R/'private/bedrock-v019/containers-arm64'/(n+'.png'),PRIVATE/'Evidence-PRIVATE'/('container-'+n+'.png'))
for n in gates['migration']['frames_sha256']:shutil.copy2(R/'private/bedrock-v019/migration-arm64'/(n+'.png'),PRIVATE/'Evidence-PRIVATE'/('migration-'+n+'.png'))
for group in ['economy','feedback','review','content','migration13','newhands','life','hands','stress']:
 for n in gates[group]['frames_sha256']:shutil.copy2(R/('private/bedrock-v019/'+group+'-arm64')/(n+'.png'),PRIVATE/'Evidence-PRIVATE'/(group+'-'+n+'.png'))
for clip in (R/'private/bedrock-v019/hands-arm64').glob('*.gif'):shutil.copy2(clip,PRIVATE/'Evidence-PRIVATE'/('hand-'+clip.name))
pm={p.relative_to(PRIVATE).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size}for p in PRIVATE.rglob('*')if p.is_file()};(PRIVATE/'MANIFEST-SHA256.json').write_text(json.dumps(pm,indent=2),encoding='utf-8')
for rel,m in pm.items():assert sha(PRIVATE/rel)==m['sha256']
assert not list(privateapp.rglob('world*.bin'))and not any(p.is_file()for p in(privateapp/'logs').rglob('*'))
assert PRIVATE.resolve().parent==(R/'private').resolve() and PRIVATE_FINAL.resolve().parent==(R/'private').resolve()
PRIVATE.rename(PRIVATE_FINAL);privateapp=PRIVATE_FINAL/'Apps/BrickRust'
result={'zip':str(target),'zip_bytes':target.stat().st_size,'zip_sha256':sha(target),'engine_zip_entries':len(files),'public_assets':'NoMinecraftassets','personal_ready_to_copy':str(privateapp),'personal_files':len(pm),'personal_expansion_sha256':sha(privateapp/'data/expansion.brtex'),'personal_pack_sha256':atlas['pack_sha256'],'native_elf_sha256':elf,'all_entries_crc_sha256_verified':True,'all_personal_files_SHA_verified':True,'no_worlds_accounts_logs':True,'physical_TG4040':'NOT TESTED'};(R/'reports/package-v019.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2))