"""Package only verified native prototype files; no Minecraft/SDK/VM inputs."""
from pathlib import Path
import gzip,hashlib,json,shutil,stat,struct,zipfile
R=Path(__file__).resolve().parents[1];P=R/'package';APP=P/'Apps/BrickRust';OUT=R/'outputs';OUT.mkdir(exist_ok=True)
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
build=json.loads((R/'reports/build.json').read_text());test=json.loads((R/'reports/arm64/result.json').read_text());launcher=json.loads((R/'reports/launcher-arm64.json').read_text());visual=json.loads((R/'reports/visual-review.json').read_text());elf=R/'build/brickrust';elfsha=sha(elf)
objects=json.loads((R/'reports/objects-v08/result.json').read_text());pose=json.loads((R/'reports/pose-v08/result.json').read_text());assert objects['pass'] and pose['pass'] and all(v['native_elf_sha256']==elfsha for v in [objects,pose]) and objects['actual_v4_to_v5_bytebackup_state_preserved'] and objects['actual_virtual_Dpad_emote_no_move'] and objects['actual_leftanalog_move']
appearance=json.loads((R/'reports/appearance-arm64/result.json').read_text());assert appearance['pass'] and appearance['native_elf_sha256']==elfsha and appearance['actual_custom_rgba_file_rendered'] and appearance['actual_skin_select_reload_badfallback'] and appearance['actual_villager_trade_save_reopen_noduplicate'] and appearance['gallery_species_2to6'] and appearance['real_v3_backup_unchanged_oldstate_new12actors']
feedback=json.loads((R/'reports/feedback-arm64/result.json').read_text());assert feedback['pass'] and feedback['native_elf_sha256']==elfsha and feedback['actual_menu_wood_sticks_three_tools'] and feedback['sand16_inventory_hotbar_state']
core=json.loads((R/'reports/core-arm64.json').read_text());ui=json.loads((R/'reports/ui-arm64/result.json').read_text());assert core['pass'] and ui['pass'] and core['native_elf_sha256']==elfsha and ui['native_elf_sha256']==elfsha and ui['v1_backup_byte_identical'] and ui['terrain_preserved'] and ui['v2_backup_state_preserved'] and ui['actual_combat_game_loop'] and ui['actual_slot_menu_switch'] and ui['actual_quick_heal_game_loop'] and ui['actual_tour_menu_clear_view'] and ui['actual_settings_menu_persist'] and ui['far192_save_reload_rain_view128'] and ui['audio_demo_pcm_pass'] and ui['v3_size96_backup_and_state_preserved'] and ui['oom_kill_samples']==['0','0']
assert test['pass'] and launcher['pass'] and all(x['native_elf_sha256']==elfsha for x in [test,launcher,visual]) and build['elf_sha256']==elfsha
assert build['abi']['max_glibc']<=[2,33] and test['stock_virtual_gamepad']=='PASS' and test['supervisor_duplicate_term_no_orphan']=='PASS'
assert '--fix-cortex-a53-843419' in (R/'reports/build.log').read_text()
for n in ['first','reload']:assert sha(R/('reports/arm64/'+n+'.png'))==visual[n+'_frame_sha256']
for name in ['inventory','craft','pause','worlds','settings','creature','migrated','options','far','far-reload','tour']:assert sha(R/'reports/ui-arm64'/(name+'.png'))==visual['ui_frames_sha256'][name]
for name in ['sandbag','sandbar','tools','hit','defeat']:assert sha(R/'reports/feedback-arm64'/(name+'.png'))==visual['feedback_frames_sha256'][name]
for name in ['skin','skin-reload','gallery','trade','trade-screen','custom']:assert sha(R/'reports/appearance-arm64'/(name+'.png'))==visual['appearance_frames_sha256'][name]
for name in objects['frames']:assert sha(R/'reports/objects-v08'/(name+'.png'))==visual['object_frames_sha256'][name]
for name in pose['frames']:assert sha(R/'reports/pose-v08'/(name+'.png'))==visual['pose_frames_sha256'][name]
# Match the shipped supervisor against the exact guard embedded in the tested initramfs.
with gzip.open(R/'build/arm64-test.cpio.gz','rb') as f:
 while True:
  header=f.read(110);assert header[:6]==b'070701';fields=[int(header[6+i*8:14+i*8],16) for i in range(13)];size=fields[6];namesize=fields[11];name=f.read(namesize).rstrip(b'\0').decode();f.read((-(110+namesize))%4)
  if name=='guard':assert hashlib.sha256(f.read(size)).hexdigest()==sha(R/'build/brickrust-supervisor');break
  if name=='TRAILER!!!':raise RuntimeError('Guard not found in tested archive')
  f.read(size);f.read((-size)%4)
for n in ['brickrust','brickrust-supervisor']:shutil.copyfile(R/'build'/n,APP/'bin'/n)
# No world, runtime log, compiler, renderer shared library or original game data is shipped.
for d in [APP/'data',APP/'logs']:
 assert not any(p.is_file() for p in d.rglob('*'))
source=P/'Source';source.mkdir(exist_ok=True)
for folder in ['src','scripts']:
 for p in (R/folder).glob('*'):
  if p.is_file() and p.suffix in ['.rs','.c','.h','.py','.ps1']:
   q=source/folder/p.name;q.parent.mkdir(exist_ok=True);shutil.copyfile(p,q)
for n in ['Cargo.toml','Cargo.lock','LICENSE','BUILD.txt','SAVE-FORMAT.txt','PROJECT_STATUS.txt']:shutil.copyfile(R/n,source/n)
for p in [R/'tools/provenance.json',R/'reference/mojang-latest.json']:
 q=source/'Provenance'/p.name;q.parent.mkdir(exist_ok=True);shutil.copyfile(p,q)
report={'package':'BrickRust-TG4040-0.8.0-ALPHA','client_date':'2026-12-04','status':'NATIVE PROTOTYPE FOR HARDWARE TEST; not a complete Minecraft port','target_model':'Trimui Brick Pro TG4040','firmware_reference':'Stockv1.1.1-20260717 Linux4.9.191 glibc2.33; installed firmware not verified','boot_path':'/mnt/SDCARD/Apps/BrickRust/launch.sh','engine':'Original Rust voxel engine, GLES2 renderer, SDL2 runtime; C process supervisor','mojang_code_or_assets_reused':False,'latest_minecraft_reference':json.loads((R/'reference/mojang-latest.json').read_text()),'features':['functionalchest/furnace/bed/twoblockdoor/torch','cutoutgrass/flower/saplinggrowth/statictransparentwater/buoyancy','inventory32/show24/newstableIDs/save5objecttable128records96bytes','Dpadcardinalemotes/analog-onlymovement/3Dskinarmfist/3Davatarposes','originalCopperSlimandcharacterfacehairoutfitdetail','4originalClassicSlimskins/preview/cutout/volumetricfirstpersonarm/PNGconverter','villager3atomictrades/friendlyprotection','nightwalker/sheep/pig/chicken/texturedcuboidrig/actualmovegait/flee','species7/cap12/save5migratev1v2v3v4withbackup/persistyawwalk','CreatureTour','swing/hitflash/defeatparticles','texturedhotbaricons/sharedcount/selectedlabel','craftingredientowned-required/benchstatus','quieterlowcontrasttextures','world192/forest/desert/rockyregion/testtour','128KiBsharedblock/player/NPCatlas;originalart','view32/48/80/128 and coordinates/chunkHUD','8voicecallbackmixer/footsteps/materialSFX/ambient/music/rain/volumecontrols','sprintLplusR/settingspersist/weather','playeractorhorizontalcollision/legacyoverlapescape/AIaxissliding','quickherbalhealinginbag/exactlootmessages','12boundedentities/7species/melee/legacyloot/nightaggression/respawn','herbalhealing','threeworldslots','finite192x48x192 world; old96 square preserved and version3 backup before expansion','22placeabletypes/24visibleinventoryitems;nofoodwoolnewitems','hotbar/inventory/19recipes/workbench/woodpick/stonepick/axe/durability','Survivalbasicresources/health/falldamage/respawn and Creative','coloredproceduraltextures/daynight/mixedPCMaudio','walk/jump/holdmine/place','gamepad and keyboard/mouse','atomic checksummed save+reload','offline original prototype without account requirement'],'not_implemented':['fullMinecraftmobroster;twolegacySproutStoneGuardmodelsremainstylizedprototypes','fullvillagerjobs/reputation/stockeconomy/breeding/food/wool/eggs/shearing/thirdpersoncamera','arbitraryBedrockgeometry/Molangruntime/importedJavaorBedrockNPCassets','hunger/waterflow/buckets/redstone/multiplayer/dynamiclightpropagation/fullpathfinding','Minecraft world/seed/protocol compatibility','Forge/Fabric/Bedrock mods'],'windows_host':json.loads((R/'reports/environment.json').read_text(encoding='utf-8-sig')),'build':build,'arm64_fixture':test,'stock_launcher':launcher,'visual_review':visual,'physical_TG4040':'NOT TESTED','physical_PowerVR_gamepad_sound_SD_save_Home':'NOT TESTED','performance':'Fixture RAM/FPS are not device RAM/FPS. Cap30fps is a setting, not measured device performance.','supervisor_sha256':sha(R/'build/brickrust-supervisor'),'supervisor_policy':'Single instance via flock; process group/subreaper/pdeath; availableRAM<96MiB2s sendsTERM thenKILLafter3s; actual device Home/driver recovery not tested','runtime_dependency_provenance':'Stock SDL2 and glibc supplied by device, not bundled; Rust std notices included','source_license':'Original project MIT; Rust std component notices in Apps/BrickRust/licenses','core_gameplay_audio_contract':core,'menus_and_real_v1_migration':ui,'save_format':'v5 oldmetadata64+actor481+extra16inventoryu16+objectcountu16+96byteobjectrecords<=128;v1..4read/bytebackup;0.7rollbackrequiresv4backup'}
originals=json.loads((R/'reports/original-reference-final-v08.json').read_text());assert originals['all_unchanged'] and originals['files_checked']==18
skinhost=json.loads((R/'reports/skin-import-v08/result.json').read_text());assert skinhost['pass'] and skinhost['negative_cases']==8
report['original_reference_final_check']=originals
report['skin_import_host_test']=skinhost
report['objects_and_gamepad']=objects
report['volumetric_hand_emotes']=pose
report['current_user_scope']=json.loads((R/'reports/user-scope-v08.json').read_text())
report['visual_reference_criteria']=json.loads((R/'reports/user-reference-visual-v08.json').read_text())
report['appearance_integration']=appearance
report['feedback_regression']=feedback
report['device_v05_readback']=json.loads((R/'reports/device-v05-inspection.json').read_text())
report['latest_user_feedback']=json.loads((R/'reports/device-user-feedback-latest.json').read_text(encoding='utf-8'))
report['r01_device_evidence']=json.loads((R/'reports/device-r01-2026-12-03/assessment.json').read_text())
report['prior_user_device_confirmation']=json.loads((R/'reports/device-user-confirmation-v020.json').read_text())
report['camera_fix']={'version':'0.8.0','right_stick_raw_axes':[3,4],'excluded_trigger_axes':[2,5],'old_layout_migration':'exact legacy2/3 only on TRIMUI6axes; in RAM, config file unchanged','regression':'Sixaxis idle triggers=-32768, pressed triggers, real rightstick motion/release, legacy config and custom profile preservation','device_retest':'User reports camera working on previous build; new0.8 NOT TESTED'}
(P/'KIEM-THU.txt').write_text('BRICKRUST 0.8.0 ALPHA - KIEM THU VA GIOI HAN\nTarget: Trimui Brick Pro TG4040 Stock OS reference v1.1.1-20260717,\nLinux4.9.191/glibc2.33; /mnt/SDCARD/Apps/BrickRust/launch.sh.\nNative ELF SHA256: '+elfsha+'\nPASS build AArch64/glibc<=2.33/Cortex-A53 erratum843419.\nPASS ARM64 core: save5/inventory32/objecttable<=128, fullbag/linkedplacement/\ninvalidsave rollback, chest transfer, timed furnace reload, doorcollision,\nbednight/safespawn, saplinggrowth, waterbuoyancy/fall, exact save/load.\nPASS actual SDL game-loop: chest sand put/take/save/reopen; furnace timed\nsmelt/collect; linked door open; bed sleep; leftanalog moves; virtualDpad\nselects emote without walking or camera drift. Triggers excluded from look.\nPASS real v4 migration: byteidentical v4backup, terrain/player/metadata/\n12actor records preserved, v5 extra inventory/object table initialized.\nPASS real v1/v2/v3 migrations, legacy96square preserved, far192 edit/reopen.\nPASS actual skins/customRGBA/slim/CRC/fallback, Villagertrade save/reopen;\n7species,12actors, AI10min boundarysimulation (not fullgame soak).\nPASS actual SDL crafting/tools, 16sand bag+hotbar, combat/heal/slots/settings,\nfar/rain/view128, 8voice mixer/PCM/dummycallback and clean supervisor exit.\nPASS final image review and per-entry CRC/SHA256 verified in packaging.\nSee BAO-CAO.json and Evidence for individual gates and exact ELF/image hashes.\n\nFixture only: QEMU TCG CortexA53x2,256/768MiB, finite420s timeouts;\nDebian6.1 plus >=291 ENOSYS filter; StockSDL/glibc logic, SDLdummy audio;\nfixtureSDL/Mesa softpipe GLES2. These FPS/RAM values are NOT device results.\n\nNOT TESTED: physical0.8 TG4040/PowerVR/gamepad/speaker/SD/Home/longplay.\nEarlier0.5 device results do not establish0.8 performance. User has NOT\nreported testing0.7. New physical acceptance requires this0.8 build test.\nNo original Minecraft code, textures, commercial content, accounts or worlds\nbundled. Original game references read-only; source SHA checked unchanged.\nCharacter rigs use original pixel art and classic/slim cuboids; emote preview\nis not a thirdpersoncamera. No full villagerjobs/economy/breeding/food/wool/\neggs/shearing/Molang. Water is static, torch not propagated dynamic light.\nFinite192x48x192 world; no Minecraft saves/protocol/mod compatibility.\nSavev5 backup required:0.7 cannot read v5; rollback only using v4backup.\nSee HUONG-DAN.txt, TEST-MOT-LUOT.txt, Tools/README.txt and SAVE-FORMAT.txt.\n',encoding='utf-8',newline='\n')
shutil.copyfile(R/'reports/ui-arm64/audio-demo.wav',P/'Evidence/audio-demo.wav')
(P/'BAO-CAO.json').write_text(json.dumps(report,indent=2),encoding='utf-8',newline='\n')
(APP/'build-info.json').write_text(json.dumps({'version':'0.8.0-ALPHA','native_elf_sha256':elfsha,'supervisor_sha256':report['supervisor_sha256'],'physical_TG4040':'NOT TESTED'},indent=2),newline='\n')
for name in ['first','reload']:
 q=P/'Evidence'/(name+'.png');q.parent.mkdir(exist_ok=True);shutil.copyfile(R/'reports/arm64'/(name+'.png'),q)
for name in ['inventory','craft','pause','worlds','settings','creature','migrated','options','far','far-reload','tour']:
 q=P/'Evidence'/(name+'.png');shutil.copyfile(R/'reports/ui-arm64'/(name+'.png'),q)
for name in ['sandbag','sandbar','tools','hit','defeat']:shutil.copyfile(R/'reports/feedback-arm64'/(name+'.png'),P/'Evidence'/(name+'.png'))
for name in ['skin','skin-reload','gallery','trade','trade-screen','custom']:shutil.copyfile(R/'reports/appearance-arm64'/(name+'.png'),P/'Evidence'/(name+'.png'))
for name in objects['frames']:shutil.copyfile(R/'reports/objects-v08'/(name+'.png'),P/'Evidence'/('object-'+name+'.png'))
for name in pose['frames']:shutil.copyfile(R/'reports/pose-v08'/(name+'.png'),P/'Evidence'/('pose-'+name+'.png'))
files=[p for p in sorted(P.rglob('*')) if p.is_file() and p.name!='MANIFEST-SHA256.json']
for p in files:
 rel=p.relative_to(P).as_posix();assert not rel.endswith(('.raw','.qcow2','.cpio','.cpio.gz','.rlib','.jar','.tar.xz'))
 if rel.endswith('.sh'):assert b'\r' not in p.read_bytes() and not p.read_bytes().startswith(b'\xef\xbb\xbf')
assert not any(p.suffix in ['.so','.dll'] for p in files)
manifest={p.relative_to(P).as_posix():{'sha256':sha(p),'bytes':p.stat().st_size} for p in files};(P/'MANIFEST-SHA256.json').write_text(json.dumps(manifest,indent=2),newline='\n');files.append(P/'MANIFEST-SHA256.json')
target=OUT/'BrickRust-TG4040-0.8.0-ALPHA.zip';assert not target.exists(),'Refuse overwrite existing hardware-test ZIP';partial=target.with_suffix('.zip.partial')
with zipfile.ZipFile(partial,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=6) as z:
 for p in files:
  name=p.relative_to(P).as_posix();item=zipfile.ZipInfo(name);item.create_system=3;mode=0o755 if name.endswith('.sh') or name.startswith('Apps/BrickRust/bin/') else 0o644;item.external_attr=(stat.S_IFREG|mode)<<16;item.compress_type=zipfile.ZIP_DEFLATED;z.writestr(item,p.read_bytes())
with zipfile.ZipFile(partial) as z:
 assert z.testzip() is None;assert set(z.namelist())==set(manifest)|{'MANIFEST-SHA256.json'}
 for n,rec in manifest.items():assert len(z.read(n))==rec['bytes'] and hashlib.sha256(z.read(n)).hexdigest()==rec['sha256']
 assert hashlib.sha256(z.read('Apps/BrickRust/bin/brickrust')).hexdigest()==test['native_elf_sha256']
partial.replace(target);digest=sha(target);target.with_suffix('.zip.sha256').write_text(digest+'  '+target.name+'\n')
summary={'zip':str(target),'zip_bytes':target.stat().st_size,'zip_sha256':digest,'native_elf_sha256':elfsha,'entries':len(files),'all_entries_crc_sha256_verified':True,'no_vm_game_data_accounts_worlds':True,'physical_TG4040':'NOT TESTED'};(R/'reports/package.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
