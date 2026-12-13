"""Build and verify the same-PID launcher adapter; no login or account files."""
from pathlib import Path
import json,subprocess,zipfile

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
JAVA=Path.home()/'AppData/Local/Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime/java-runtime-epsilon/windows-x64/java-runtime-epsilon/bin'


def main():
    classes=HERE/'launcher-classes';classes.mkdir(exist_ok=True)
    sources=sorted((HERE/'launcher-src').rglob('*.java'))
    subprocess.run([JAVA/'javac.exe','--release','17','-cp',ROOT/'work/hmc.jar','-d',classes,*sources],check=True)
    subprocess.run([JAVA/'java.exe','-cp',classes,'brick.launch.NativeLaunchContractTest',HERE/'artifacts/aot-graphics'],check=True)
    jar=HERE/'aot-exec-agent.jar'
    with zipfile.ZipFile(jar,'w',compression=zipfile.ZIP_DEFLATED) as output:
        output.writestr('META-INF/MANIFEST.MF',b'Manifest-Version: 1.0\r\nPremain-Class: brick.launch.ExecAgent\r\n\r\n')
        for path in classes.rglob('*.class'):
            if path.name.startswith('NativeLaunchContractTest'):continue
            output.write(path,path.relative_to(classes).as_posix())
    print('AOT_LAUNCHER_AGENT_BUILT')


if __name__=='__main__':main()
