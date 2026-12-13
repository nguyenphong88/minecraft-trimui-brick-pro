"""Native image bootstrap registry graph plus immutable vanilla quad sharing."""
import json
from stage_r5 import main,HERE
from arm_fixture import file_hash
audit=json.loads((HERE/'bootstrap-init-audit-r11.json').read_text())
assert audit['init_source']['architecture']=='AArch64 GraalJVM21'
hazards=audit['hazards_requiring_review']
allowed={
    'STATIC_FIELD afm.c Ljava/util/Random;','STATIC_CALL afm -> java/util/Random.<init>',
    'STATIC_FIELD aip.a Ljava/util/Random;','STATIC_CALL aip -> java/util/Random.<init>',
    'STATIC_FIELD blx.h Ljava/util/Random;','STATIC_CALL blx -> java/util/Random.<init>',
    'STATIC_FIELD buo.e Ljava/lang/ThreadLocal;','STATIC_FIELD cuv.e Ljava/lang/ThreadLocal;',
    'STATIC_FIELD vm.a Ljava/io/PrintStream;',
    'STATIC_CALL org.apache.logging.log4j.util.StackLocator -> java/lang/System.getProperty'}
assert len(hazards)==17
assert all(h in allowed or h.startswith('STATIC_FIELD org.apache.logging.log4j.') and h.endswith(' Ljava/lang/ThreadLocal;') for h in hazards)
quad=json.loads((HERE/'quad-bytecode-audit-r11.json').read_text())
assert quad['subclasses']==[] and quad['vertices_field_writes']==['eba.class::<init>([IILgc;Lekc;Z)V']
assert len(quad['get_vertices_callers'])==3 and all(not r['int_array_store_in_method'] and not r['array_calls'] for r in quad['get_vertices_callers'])
assert 'VERTEX_INTERN_BYTES_COLLISION_CONCURRENCY_WEAK_LIFETIME_PASS' in (HERE/'vertex-interner-host.log').read_text()
host=json.loads((HERE/'bootstrap-host-contract-r11.json').read_text())
assert host['game_jar_sha256']=='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
trace=HERE/'traced-metadata-jvm-trace-contract-bootstrap-host-r11-bootstrap-host'
extra={kind:json.loads((trace/('metadata--'+kind+'-config.json')).read_text()) for kind in ['reflect','jni']}
extra['reflect'] += [
    {'name':'gm','fields':[{'name':'Q'},{'name':'T'}]},
    {'name':'buo','fields':[{'name':'m'}]},
    {'name':'vm','fields':[{'name':'b'}],'methods':[{'name':'a','parameterTypes':[]},{'name':'d','parameterTypes':[]}]},
    {'name':'eba','methods':[{'name':'<init>','parameterTypes':['int[]','int','gc','ekc','boolean']},
        *[{'name':n,'parameterTypes':[]} for n in ['a','b','c','d','e','f']]]},
    {'name':'gc','methods':[{'name':'values','parameterTypes':[]}]},
    {'name':'ekc'}]
selected=json.loads((HERE/'bootstrap-init-selection-r11.json').read_text())
for previous in ['dfu-init-class-selection.json','dfu-support-init-selection-r9.json']:
    selected+=json.loads((HERE/previous).read_text())
classes=sorted({r['obfuscated'] for r in selected})
provenance={'revision':'r11','basis':'R10 heap192 native world lowRAM; heap160 allocation error despite exit0; default world did not join',
    'bootstrap':'Execute original vm.a in image construction after prepared DFU, preserving all registry IDs/content',
    'bootstrap_audit':audit,'host_registry_contract':host,
    'runtime_mitigations':{'afm.c,aip.a,blx.h':'Three independent fresh per-process unseeded Random holders; no baked RNG state',
        'buo.e,cuv.e':'Original per-thread shape caches; no background Thread object is stored; keep memoization semantics',
        'log4j_threadlocals':'Per-thread logger caches; runtime reconfigure remains mandatory',
        'StackLocator':'java.version diagnostic; builder and target pinned to the same JDK21',
        'vm.a':'Original process stdout via runtime holder; restore build stdout/stderr and invoke original wrapStreams at runtime'},
    'quad':'Independent weak content interner in the exact original constructor; all five original fields preserved',
    'quad_audit':quad,'quad_audit_sha256':file_hash(HERE/'quad-bytecode-audit-r11.json'),
    'quad_scope':'Only the pinned vanilla game. No subclasses, one constructor write, three read-only getter callers. External transformed mods are not supported.',
    'algorithm_contract':'vertex-interner-host.log: bytes, hash collisions, concurrency and weak lifetime PASS',
    'design_reference':'https://github.com/malte0811/FerriteCore/issues/135; no third-party implementation copied',
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED',
    'commercial_original':'Original game JAR remains byte-for-byte unchanged; substitutions apply only to the native image'}
(HERE/'bootstrap-quad-provenance-r11.json').write_text(json.dumps(provenance,indent=2))
main(revision='r11',source_revision='r10',runtime_blacklist=False,extra_build_classes=classes,
     extra_metadata=extra,prepare_bootstrap=True)
