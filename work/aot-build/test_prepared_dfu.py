"""Measure original DFU graph and validate real schemas with synthetic data."""
from pathlib import Path
import subprocess,hashlib,io,tarfile,zipfile
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
JAVA=Path('C:/Users/phong/AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin')
classes=HERE/'prepared-dfu-classes';classes.mkdir(exist_ok=True)
sdk=ROOT/'work/aot-study/toolchain/nativeimage-sdk-compile-only.jar'
if not sdk.exists():
    archive=ROOT/'work/aot-study/toolchain/graalvm-arm64.tar.gz'
    with archive.open('rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()=='a34be691ce68f0acf4655c7c6c63a9a49ed276a11859d7224fd94fc2f657cd7a'
    with tarfile.open(archive) as source:
        entry=next(m for m in source if m.name.endswith('/jmods/org.graalvm.nativeimage.jmod'))
        with zipfile.ZipFile(io.BytesIO(source.extractfile(entry).read())) as module,zipfile.ZipFile(sdk,'w',compression=zipfile.ZIP_DEFLATED) as output:
            for name in sorted(module.namelist()):
                if name.startswith('classes/') and name.endswith('.class') and name!='classes/module-info.class':
                    info=zipfile.ZipInfo(name[8:],(2026,11,28,0,0,0));output.writestr(info,module.read(name))
classpath=str(HERE/'minecraft-input-r4/jars/*')+';'+str(sdk)
sources=[HERE/'src'/name for name in ['PreparedDfu.java','TargetDataFixers.java','PreparedDfuHostContract.java','MinecraftDfuContractTest.java']]
subprocess.run([JAVA/'javac.exe','--release','17','-cp',classpath,'-d',classes,*sources],check=True)
with (HERE/'prepared-dfu-host.log').open('wb') as log:
    subprocess.run([JAVA/'java.exe','-Xmx1024m','-XX:ActiveProcessorCount=2','-Djava.awt.headless=true','-Dlog4j2.disableJmx=true',
        '-cp',str(classes)+';'+classpath,'brick.tools.PreparedDfuHostContract'],check=True,stdout=log,stderr=subprocess.STDOUT,timeout=180)
text=(HERE/'prepared-dfu-host.log').read_text(errors='replace')
assert 'PREPARED_ORIGINAL_MINECRAFT_DFU_HOST_PASS' in text
print(text)
