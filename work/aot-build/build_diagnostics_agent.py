"""One-byte compiler diagnostic transform; no analysis/check/game semantics change."""
from pathlib import Path
import hashlib,json,struct,subprocess
from prepare_spawn_budget import method_code
from stage_r5 import HERE,JAVA

def main():
    folder=HERE/'builder-diagnostics'
    original=(folder/'ObjectScanner.class').read_bytes()
    original_sha=hashlib.sha256(original).hexdigest()
    assert original_sha=='9ff409b12577a73aa68ce6450958a45a427f1b8ffd580e5831b35e2874e0eada'
    major=struct.unpack_from('>H',original,6)[0]
    start,length=method_code(original,'asString','(Lcom/oracle/graal/pointsto/BigBang;Ljdk/vm/ci/meta/JavaConstant;)Ljava/lang/String;',expected_major=major)
    assert length==7 and original[start:start+3]==bytes([0x2a,0x2b,4]) and original[start+6]==0xb0
    modified=bytearray(original);modified[start+2]=3;modified=bytes(modified)
    assert len(original)==len(modified) and sum(a!=b for a,b in zip(original,modified))==1
    modified_sha=hashlib.sha256(modified).hexdigest()
    classes=HERE/'builder-diagnostics-agent-classes';classes.mkdir(exist_ok=True)
    subprocess.run([JAVA/'javac.exe','--release','17','-d',classes,HERE/'src/BuilderDiagnosticsAgent.java'],check=True)
    (classes/'bounded-scanner-rule.txt').write_text(f'{original_sha}|{modified_sha}|{start+2}\n',encoding='ascii',newline='\n')
    manifest=folder/'agent-manifest.txt'
    manifest.write_text('Manifest-Version: 1.0\nPremain-Class: brick.tools.BuilderDiagnosticsAgent\nCan-Redefine-Classes: false\nCan-Retransform-Classes: false\n\n',encoding='ascii',newline='\n')
    output=folder/'brick-builder-diagnostics-agent.jar'
    subprocess.run([JAVA/'jar.exe','--create','--file',output,'--manifest',manifest,'-C',classes,'.'],check=True)
    proof={'scope':'GraalVM compiler diagnostics only; never shipped in the SD app',
        'upstream_archive_sha256':'a34be691ce68f0acf4655c7c6c63a9a49ed276a11859d7224fd94fc2f657cd7a',
        'upstream_class':'com.oracle.graal.pointsto.ObjectScanner','original_class_sha256':original_sha,
        'modified_class_sha256':modified_sha,'class_major':major,'changed_byte_offset':start+2,
        'changed_byte':{'before':4,'after':3,'instruction':'iconst_1 -> iconst_0; default includeContents=false'},
        'reason':'R17 watchdog dump shows all4 workers formatting a registry collection via cej.toString while trying to report an unsupported image-heap field.',
        'retained_diagnostics':'Class name, identity hash and full field path; omit only application toString payload',
        'validation_unchanged':['Strict image-heap checks','Reachability and object scanning','Watchdog threshold','Game source/JAR/signers','Native runtime budgets'],
        'agent_sha256':hashlib.sha256(output.read_bytes()).hexdigest(),
        'provenance':'Original pinned Graal JAR/archive remain unchanged; own agent patches exactly1 byte in the builder VM. No upstream class is included in the agent JAR.'}
    (folder/'provenance.json').write_text(json.dumps(proof,indent=2))
    print('BOUNDED_COMPILER_DIAGNOSTIC_AGENT_BUILT',proof['agent_sha256'],'ONE_BYTE',start+2)

if __name__=='__main__':main()
