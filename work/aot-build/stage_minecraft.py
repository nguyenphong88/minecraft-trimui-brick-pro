"""Stage only pinned game/library artifacts for a private AOT build. No profiles or saves."""
from pathlib import Path
import hashlib,json,shutil

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
SOURCE=ROOT/'work/private/TG4040-SD/Apps/MinecraftJava/data/minecraft'
DEST=HERE/'minecraft-input'

def sha(path):
    with path.open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()

def main():
    game=SOURCE/'versions/1.16.5/1.16.5.jar'
    assert sha(game)=='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
    version=json.loads((SOURCE/'versions/1.16.5/1.16.5.json').read_text(encoding='utf-8'))
    sources=[game]
    for library in version['libraries']:
        if library['name'].startswith('org.lwjgl:'):continue
        artifact=library.get('downloads',{}).get('artifact')
        if not artifact:continue
        path=SOURCE/'libraries'/artifact['path']
        assert path.is_file()
        if artifact.get('sha1'):assert hashlib.sha1(path.read_bytes()).hexdigest()==artifact['sha1']
        sources.append(path)
    sources.extend(sorted((ROOT/'work/aot-study/lwjgl333').glob('*.jar')))
    DEST.mkdir(exist_ok=True)
    jars=DEST/'jars';jars.mkdir(exist_ok=True)
    manifest=[];names={}
    for path in sources:
        if path.name in names:
            assert names[path.name]==sha(path), 'Conflicting classpath basename '+path.name
            continue
        names[path.name]=sha(path)
        output=jars/path.name
        if not output.exists() or sha(output)!=sha(path):shutil.copyfile(path,output)
        manifest.append({'name':path.name,'source':str(path),'size':path.stat().st_size,'sha256':sha(output)})
    (DEST/'manifest.json').write_text(json.dumps(manifest,indent=2),encoding='utf-8')
    metadata=DEST/'metadata';metadata.mkdir(exist_ok=True)
    resources={'resources':{'includes':[{'pattern':p} for p in [r'(assets|data)/.*',r'.*\.so',r'\Qversion.json\E',r'\Qlog4j2.xml\E',r'META-INF/services/.*',r'\Qyggdrasil_session_pubkey.der\E']]}}
    (metadata/'resource-config.json').write_text(json.dumps(resources,indent=2),encoding='utf-8')
    flags=['--no-fallback','-march=compatibility','--parallelism=4','--native-compiler-path=/bin/aot-cc',
           '-H:+ReportExceptionStackTraces','-H:ConfigurationFileDirectories=/minecraft/metadata',
           '--initialize-at-run-time=org.lwjgl','--enable-url-protocols=http,https',
           '-Djava.awt.headless=true','-Dlog4j2.disableJmx=true','-Dlog4j2.formatMsgNoLookups=true',
           '-cp','/minecraft/jars/*','net.minecraft.client.main.Main','/output/minecraft-native']
    (DEST/'native-image.args').write_text('\n'.join(flags)+'\n',encoding='utf-8')
    print('MINECRAFT_AOT_INPUT_VERIFIED',len(manifest),'jars',sum(x['size'] for x in manifest),'bytes')
    print('Only game and public library artifacts staged; no accounts, launcher data or worlds.')

if __name__=='__main__':main()
