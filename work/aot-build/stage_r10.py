"""Fix measured Netty reflection failure using pinned bytecode and ARM64 trace."""
import json
from stage_r5 import main,HERE
from arm_fixture import file_hash

trace=HERE/'traced-metadata-jvm-trace-contract-netty-local-r10-fulltrace'
result=HERE/'game-jvm-trace-contract-netty-local-r10-fulltrace-result.json'
test=json.loads(result.read_text())
assert test['completed'] and test['game_exit']==['0']
assert 'NATIVE_NETTY_LOCAL_BIND_CONNECT_BUFFER_ECHO_SHUTDOWN_PASS' in (HERE/'game-jvm-trace-contract-netty-local-r10-fulltrace.log').read_text()
source=HERE/'minecraft-input-r9'
records=json.loads((source/'manifest.json').read_text())
for record in records:assert file_hash(source/'jars'/record['name'])==record['sha256']
netty=next(r for r in records if r['name']=='netty-all-4.1.25.Final.jar')
audit=json.loads((HERE/'netty-reflection-audit-r10.json').read_text())
targets=sorted({r['class'] for r in audit['leak_exclusion_calls']})
assert targets==['io.netty.buffer.AbstractByteBufAllocator','io.netty.buffer.AdvancedLeakAwareByteBuf','io.netty.util.ReferenceCountUtil']
extra={kind:json.loads((trace/('metadata--'+kind+'-config.json')).read_text()) for kind in ['reflect','jni']}
extra['reflect'] += [{'name':name,'queryAllDeclaredMethods':True} for name in targets]
selected=json.loads((HERE/'dfu-init-class-selection.json').read_text())+json.loads((HERE/'dfu-support-init-selection-r9.json').read_text())
classes=sorted({r['obfuscated'] for r in selected})
provenance={'revision':'r10','reason':'r9 native LocalServerChannel init fails in ResourceLeakDetector.addExclusions: missing toLeakAwareBuffer method-query metadata',
    'netty':netty,'audit_sha256':file_hash(HERE/'netty-reflection-audit-r10.json'),
    'queried_classes':targets,'trace_result':result.name,'trace_result_sha256':file_hash(result),
    'trace_metadata':{p.name:file_hash(p) for p in trace.glob('metadata--*.json')},
    'contract_source_sha256':file_hash(HERE/'src/NativeNettyContract.java'),
    'contract':'local factory, bind, connect, pooled direct-buffer echo, PARANOID leak detector, close and event-loop termination',
    'runtime_native':'NOT YET TESTED','physical_device':'NOT TESTED',
    'official_metadata_reference':'https://www.graalvm.org/jdk21/reference-manual/native-image/metadata/',
    'unchanged':'Original game JAR, Netty JAR, leak detection semantics, DFU rules and runtime memory policy'}
(HERE/'netty-metadata-provenance-r10.json').write_text(json.dumps(provenance,indent=2))
main(revision='r10',source_revision='r9',runtime_blacklist=False,extra_build_classes=classes,extra_metadata=extra)
