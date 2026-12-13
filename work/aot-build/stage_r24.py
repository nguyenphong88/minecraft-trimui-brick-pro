"""Narrow TLS runtime initialization without overriding Graal's TLS internals."""
import json
from stage_r5 import HERE, main
from arm_fixture import file_hash

previous=json.loads((HERE/'minecraft-input-r23/revision.json').read_text())
removed={'javax.net.ssl','sun.security.ssl','sun.net.www.protocol.https'}
assert removed <= set(previous['extra_runtime_classes'])
runtime=sorted((set(previous['extra_runtime_classes'])-removed)|{'javax.net.ssl.HttpsURLConnection'})
assert not removed & set(runtime)
provenance={
    'revision':'r24','base':'r23 runtime registries and audited third-party metadata',
    'failure_log_sha256':file_hash(HERE/'build-r23-durable.serial.log'),
    'failure':'Broad sun.security.ssl runtime policy made TrustStoreDescriptor initialization access a Graal-deleted defaultStorePath field; compiler exit1, no ELF.',
    'fix':'Reinitialize only HttpsURLConnection, the observed owner of the captured default SSLSocketFactory; leave TLS internal policies to Graal substitutions.',
    'removed_runtime_packages':sorted(removed),
    'added_runtime_class':'javax.net.ssl.HttpsURLConnection',
    'unchanged':['Original signed game JAR and official authentication','Original runtime game registries','Prepared original DFU rules','spawn25/full49','Weak quad sharing','Strict image-heap validation','Native 1GiB plus32MiB reserve, world movement/save/reload, no OOM and visual gates'],
    'native_runtime':'NOT TESTED at staging','physical_TG4040':'NOT TESTED'}
(HERE/'precise-tls-provenance-r24.json').write_text(json.dumps(provenance,indent=2))
main(revision='r24',source_revision='r23',runtime_blacklist=False,
    extra_build_classes=previous['extra_build_classes'],prepare_bootstrap=False,
    runtime_registry=True,extra_runtime_classes=runtime,builder_headless=True,
    builder_agent=HERE/'spawn-budget-v2/brick-spawn-transform-agent.jar',
    builder_diagnostics_agent=HERE/'builder-diagnostics/brick-builder-diagnostics-agent.jar',
    extra_image_args=previous['extra_image_args'])
