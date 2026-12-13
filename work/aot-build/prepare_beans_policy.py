"""Audit JDK21 Beans runtime policy against the actual ARM registry bootstrap."""
import hashlib,io,json,re,struct,tarfile,zipfile
from pathlib import Path
HERE=Path(__file__).resolve().parent

def access_flags(data):
    offset=10;index=1;count=struct.unpack_from('>H',data,8)[0]
    while index<count:
        tag=data[offset];offset+=1
        if tag==1:
            length=struct.unpack_from('>H',data,offset)[0];offset+=2+length
        elif tag in [3,4,9,10,11,12,17,18]:offset+=4
        elif tag in [5,6]:offset+=8;index+=1
        elif tag in [7,8,16,19,20]:offset+=2
        elif tag==15:offset+=3
        else:raise ValueError('Invalid constant pool')
        index+=1
    return struct.unpack_from('>H',data,offset)[0]

def main():
    archive=HERE.parents[1]/'work/aot-study/toolchain/graalvm-arm64.tar.gz'
    with archive.open('rb') as stream:archive_sha=hashlib.file_digest(stream,'sha256').hexdigest()
    assert archive_sha=='a34be691ce68f0acf4655c7c6c63a9a49ed276a11859d7224fd94fc2f657cd7a'
    trace=(HERE/'game-jvm-trace-contract-bootstrap-host-r11-bootstrap-host.log').read_text(encoding='utf-8',errors='replace')
    initialized=sorted(set(n.replace('/','.') for n in re.findall(r"Initializing '(java/beans/[^']+)'",trace)))
    assert initialized==['java.beans.PropertyChangeEvent']
    with tarfile.open(archive) as tar:
        member=next(m for m in tar if m.name.endswith('/jmods/java.desktop.jmod'))
        desktop=tar.extractfile(member).read()
    runtime=[];excluded=[]
    with zipfile.ZipFile(io.BytesIO(desktop)) as jmod:
        for name in jmod.namelist():
            if not name.startswith('classes/java/beans/') or not name.endswith('.class'):continue
            type_name=name[len('classes/'):-6].replace('/','.')
            flags=access_flags(jmod.read(name))
            if type_name in initialized or flags&0x0200:excluded.append(type_name)
            else:runtime.append(type_name)
    assert 'java.beans.Introspector' in runtime and 'java.beans.PropertyChangeEvent' not in runtime
    evidence={'jdk_archive_sha256':archive_sha,'desktop_jmod_sha256':hashlib.sha256(desktop).hexdigest(),
        'actual_ARM_bootstrap_initialized':initialized,'runtime_concrete_beans_classes':sorted(runtime),
        'excluded_data_event_or_interfaces':sorted(excluded),
        'extra_runtime_helpers':['com.sun.beans','javax.swing'],
        'reason':'R14 fails on process-local Beans Introspector. Keep concrete desktop introspection machinery runtime while preserving the sole observed bootstrap data event; no blanket build-time native-state workaround.',
        'physical_TG4040':'NOT TESTED'}
    (HERE/'beans-init-policy-r15.json').write_text(json.dumps(evidence,indent=2))
    print('JDK21_BEANS_RUNTIME_POLICY_AUDITED',len(runtime),'BOOTSTRAP_DATA_EVENT_RETAINED')

if __name__=='__main__':main()
