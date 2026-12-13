from pathlib import Path
import json,subprocess
from stage_r5 import JAVA,HERE,ROOT
from arm_fixture import file_hash
p=HERE/'minecraft-input-r28';records=json.loads((p/'manifest.json').read_text())
for r in records:assert file_hash(p/'jars'/r['name'])==r['sha256']
assert file_hash(p/'jars/1.16.5.jar')=='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
args=(p/'native-image.args').read_text().splitlines();assert args.count('-H:+CompactingOldGen')==1 and '--strict-image-heap' not in args
rev=json.loads((p/'revision.json').read_text());assert rev['builder_diagnostics_agent_sha256'] is None;assert file_hash(ROOT/rev['graal_toolchain_archive'])==rev['graal_toolchain_archive_sha256']
asm=ROOT/'build/tools/REAStatic/runtime/ghidra_12.1.4_PUBLIC/Ghidra/Framework/Emulation/lib/asm-9.7.1.jar'
# ROOT is Minecraft workspace; shared tools belong to its parent.
asm=ROOT.parent/'build/tools/REAStatic/runtime/ghidra_12.1.4_PUBLIC/Ghidra/Framework/Emulation/lib/asm-9.7.1.jar';assert asm.is_file()
cp=str(HERE/'init-hierarchy-audit-classes')+';'+str(p/'jars/*')+';'+str(asm)
subprocess.run([JAVA/'java.exe','-cp',cp,'brick.tools.InitHierarchyAudit',p,HERE/'r28-class-init-hierarchy-audit.json'],check=True,timeout=60)
proof=json.loads((HERE/'r28-class-init-hierarchy-audit.json').read_text());assert not proof['runtime_ancestor_conflicts']
evidence={'revision':'r28','input_jars_verified':len(records),'original_signed_game_sha256':file_hash(p/'jars/1.16.5.jar'),'archive_sha256':file_hash(HERE/'build-r28.cpio.gz'),'audit_asm_jar':str(asm),'audit_asm_sha256':file_hash(asm),'compacting_flag_once':True,'old_diagnostics_agent_active':False,'obsolete_strict_flag':False,'hierarchy':proof,'native_build':'NOT TESTED','world_save_reload':'NOT TESTED','physical_TG4040':'NOT TESTED'}
(HERE/'r28-staged-input-audit.json').write_text(json.dumps(evidence,indent=2));print(json.dumps(evidence,indent=2))
