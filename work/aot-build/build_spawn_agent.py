"""Build own agent/rules; never modify/remove signatures from the game JAR."""
from pathlib import Path
import hashlib,json,subprocess,zipfile
from stage_r5 import HERE,JAVA

def main():
    experiment=HERE/'spawn-budget-v2';proof=json.loads((experiment/'provenance.json').read_text())
    assert proof['total_changed_bytes']==6
    source=HERE/'minecraft-input-r14/jars/1.16.5.jar'
    with source.open('rb') as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==proof['source_game_sha256']
    rows=[]
    with zipfile.ZipFile(source) as jar:
        for name,expected in [('net/minecraft/server/MinecraftServer.class',proof['output_class_sha256']),('aag.class',proof['server_level_spawn_move']['output_class_sha256'])]:
            original=jar.read(name);modified=(experiment/'overrides'/name).read_bytes()
            assert len(original)==len(modified) and hashlib.sha256(modified).hexdigest()==expected
            edits=','.join(f'{i}:{a}:{b}' for i,(a,b) in enumerate(zip(original,modified)) if a!=b)
            rows.append('|'.join([name[:-6],hashlib.sha256(original).hexdigest(),expected,edits]))
    classes=HERE/'spawn-agent-classes';classes.mkdir(exist_ok=True)
    subprocess.run([JAVA/'javac.exe','--release','17','-d',classes,HERE/'src/SpawnTransformAgent.java'],check=True)
    (classes/'spawn-patches.txt').write_text('\n'.join(rows)+'\n',encoding='ascii')
    manifest=experiment/'agent-manifest.txt'
    manifest.write_text('Manifest-Version: 1.0\nPremain-Class: brick.tools.SpawnTransformAgent\nCan-Redefine-Classes: false\nCan-Retransform-Classes: false\n\n',encoding='ascii')
    output=experiment/'brick-spawn-transform-agent.jar'
    subprocess.run([JAVA/'jar.exe','--create','--file',output,'--manifest',manifest,'-C',classes,'.'],check=True)
    proof['agent_sha256']=hashlib.sha256(output.read_bytes()).hexdigest()
    proof['transform_origin']='Own Java instrumentation agent, exact input/output hashes and six byte edits, original signed JAR is verified by JVM before class definition'
    (experiment/'provenance.json').write_text(json.dumps(proof,indent=2))
    print('PINNED_SPAWN_AGENT_BUILT',proof['agent_sha256'])

if __name__=='__main__':main()
