
from pathlib import Path
import json,hashlib,zipfile,shutil
R=Path(__file__).resolve().parents[1]
def read(p):return json.loads((R/p).read_text(encoding='utf-8-sig'))
def sha(p):
 with Path(p).open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
pkg=read('reports/package-v020.json');elf=pkg['native_elf_sha256'];report=read('package-v020/BAO-CAO.json');gates=report['same_ELF_gates'];assert len(gates)==7
for name,j in gates.items():assert j['pass']and j['native_elf_sha256']==elf and j['oom_kill_samples']==['0','0'],name
assert sum(len(g.get('frames_sha256',{}))for g in gates.values())==64
assert sum(len(c['frames_sha256'])for c in gates['hands']['clips'].values())==112
assert all(gates['mainloop']['checks'].values())and all(gates['stress']['checks'].values())
with zipfile.ZipFile(pkg['zip'])as z:
 assert z.testzip()is None and sha(pkg['zip'])==pkg['zip_sha256'];m=json.loads(z.read('MANIFEST-SHA256.json'));assert set(z.namelist())==set(m)|{'MANIFEST-SHA256.json'}
 for rel,pin in m.items():
  b=z.read(rel);assert len(b)==pin['bytes']and hashlib.sha256(b).hexdigest()==pin['sha256']
private=R/'private/ready-to-copy-v020';pm=json.loads((private/'MANIFEST-SHA256.json').read_text())
for rel,pin in pm.items():assert sha(private/rel)==pin['sha256']and(private/rel).stat().st_size==pin['bytes']
previous={}
for v in range(12,20):
 name=f'v0{v}';old=read('reports/package-'+name+'.json');assert sha(old['zip'])==old['zip_sha256'];root=R/'private'/('ready-to-copy-'+name)
 for rel,pin in json.loads((root/'MANIFEST-SHA256.json').read_text()).items():assert sha(root/rel)==pin['sha256']
 previous[name]=old['zip_sha256']
assert read('reports/v020-owned-processes.json')['owned_qemu_count']==0
assert not list((private/'Apps/BrickRust').rglob('world*.bin'))and not any(p.is_file()for p in(private/'Apps/BrickRust/logs').rglob('*'))
assert sha(R/'build/brickrust')==elf
out={'pass':True,'native_elf_sha256':elf,'runtime_gates':7,'captured_final_frames':64,'hand_phase_frames':112,'legacy_module_cases':27,'all_gates_OOM0_to0':True,'previous_releases_immutable':previous,'private_manifest_files':len(pm),'archive_all_SHA_CRC':True,'owned_QEMU_remaining':0,'physical_TG4040':'NOT TESTED','full_Bedrock_parity':False}
(R/'reports/v020-final-audit.json').write_text(json.dumps(out,indent=2))
checkpoint={'status':'V020_READY_WIDE_HARDWARE_TEST_PENDING','client_date':'2026-12-07','workspace':str(R),'release':pkg,'save_version':16,'same_ELF_runtime_gates':7,'captured_frames':64,'hand_phase_frames':112,'legacy_module_cases':27,'core_guest_MiB':512,'graphics_guest_MiB':768,'OOM_all':['0','0'],'firmware_reference':'TG4040Stockv1.1.1-20260717 Linux4.9.191/glibc2.33; currentdevice NOTVERIFIED','boot_path':'/mnt/SDCARD/Apps/BrickRust/launch.sh','physical_TG4040':'NOT TESTED','full_Bedrock_parity':False,'owned_QEMU_remaining':0,'command_sessions_remaining':0,'previous_releases_immutable':True,'SD_writes':'See reports/v020-sd-install.json if subsequently installed','final_audit':'reports/v020-final-audit.json'}
for name in ['CHECKPOINT-v020-READY.json','CHECKPOINT.json']:(R/name).write_text(json.dumps(checkpoint,indent=2))
(R/'CHECKPOINT-v020-WORKING.json').write_text(json.dumps({'status':'COMPLETE_V020_PACKAGED','ready':'CHECKPOINT-v020-READY.json','owned_QEMU_remaining':0,'command_sessions_remaining':0,'next':'User physical test; broad0.21 roadmap after user feedback','physical_TG4040':'NOT TESTED'},indent=2))
e=R/'work/v020-release-evidence';e.mkdir(exist_ok=True)
for p in (R/'reports').glob('v020*.json'):shutil.copy2(p,e/p.name)
shutil.copy2(R/'CHECKPOINT-v020-READY.json',e/'CHECKPOINT-v020-READY.json')
(R/'NEXT-TASK.txt').write_text('0.20 READY: CHECKPOINT-v020-READY.json, private/ready-to-copy-v020/Apps/BrickRust, outputs/BrickRust-TG4040-0.20.0-ALPHA.zip.7sameELFgateGroups PASS,64final+112phaseframes,stress128drops/128fields/128crops,OOM0->0,no ownedQEMU. PhysicalTG4040 NOTTESTED. Preserve saves; save16backup migration. Do not rerun build/tests without new changes/failure. Await hardware feedback/next broadroadmap. Allbuilds E only. Check livequota before any nextlongwork; stopbeforeeither10%.\n')
print(json.dumps(out,indent=2))
