"""Prepare exact response-model metadata; no accounts, tokens or network calls."""
from pathlib import Path
import hashlib,json,subprocess,zipfile

HERE=Path(__file__).resolve().parent
JAVA=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'


def main():
    jar=HERE/'minecraft-input/jars/authlib-2.1.28.jar'
    assert hashlib.sha256(jar.read_bytes()).hexdigest()=='bae2283ec6afde9806142cd877b786123143ae50686fdd138ddb281b3de81d59'
    classes=HERE/'authlib-fixture-classes';classes.mkdir(exist_ok=True)
    out=HERE/'authlib-json-fixture';out.mkdir(exist_ok=True)
    cp=str(HERE/'minecraft-input/jars/*')
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',cp,'-d',classes,HERE/'src/AuthlibJsonContract.java'],check=True)
    result=subprocess.run([JAVA/'java.exe','-Xmx96m','-cp',str(classes)+';'+cp,'brick.nativegame.AuthlibJsonContract'],
        check=True,capture_output=True,text=True,timeout=30)
    (out/'host-contract.log').write_text(result.stdout+result.stderr)
    with zipfile.ZipFile(jar) as source:
        names=[n[:-6].replace('/','.') for n in source.namelist() if n.startswith('com/mojang/authlib/yggdrasil/response/')
            and n.endswith('.class') and not n.endswith('$Serializer.class')]
    metadata=[{'name':name,'allDeclaredFields':True,'allDeclaredConstructors':True,'unsafeAllocated':True} for name in sorted(names)]
    (out/'reflect-config.json').write_text(json.dumps(metadata,indent=2))
    (out/'report.json').write_text(json.dumps({'test':'Synthetic server response model decoding; flags false and true retained; errors retained',
        'host':'Windows11Pro Java25','host_result':'PASS','native_image_result':'NOT TESTED',
        'real_authentication_tested':False,'network_calls':False,'baseline_r3_has_metadata':False,
        'response_model_source_sha256':hashlib.sha256(jar.read_bytes()).hexdigest(),
        'metadata_classes':len(metadata),'purpose':'Support parsing official responses; no authentication or ownership decisions altered'},indent=2))
    print(result.stdout.strip(),'RESPONSE_MODELS',len(metadata))


if __name__=='__main__':main()
