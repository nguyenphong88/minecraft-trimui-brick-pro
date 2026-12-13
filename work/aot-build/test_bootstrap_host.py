"""Compare original bootstrap order/content with and without prepared DFU."""
import json,re,subprocess
from stage_r5 import HERE,ROOT,JAVA
from arm_fixture import file_hash
source=HERE/'minecraft-input-r10'
for record in json.loads((source/'manifest.json').read_text()):assert file_hash(source/'jars'/record['name'])==record['sha256']
classes=HERE/'bootstrap-contract-classes'
subprocess.run([JAVA/'javac.exe','--release','17','-d',classes,HERE/'src/BootstrapHostMeasure.java'],check=True)
cp=str(classes)+';'+str(source/'jars/*')+';'+str(ROOT/'work/aot-study/toolchain/nativeimage-sdk-compile-only.jar')
results={}
for mode in ['vanilla-order','prepared-order']:
    log=HERE/('bootstrap-'+mode+'.log')
    command=[JAVA/'java.exe','-Xmx1024m','-XX:+UseSerialGC','-XX:ActiveProcessorCount=2','-Dlog4j2.disableJmx=true',
        '-Dlog4j.configurationFile='+(source/'build-log4j.xml').as_uri(),'-Duser.home='+str(HERE/'bootstrap-scratch')]
    if mode=='prepared-order':command+=['-Xlog:class+init=info:file=work/aot-build/bootstrap-host-init.log']
    command+=['-cp',cp,'brick.tools.BootstrapHostMeasure']+(['--vanilla'] if mode=='vanilla-order' else [])
    with log.open('wb') as stream:subprocess.run(command,check=True,stdout=stream,stderr=subprocess.STDOUT,timeout=120)
    text=log.read_text(encoding='utf-8',errors='replace')
    assert 'ORIGINAL_BOOTSTRAP_HOST_MEASURE_PASS' in text
    counts=dict((k,int(v)) for k,v in re.findall(r'(blocks|items|states)=(\d+)(?=\s|$)',text))
    hashes=dict(re.findall(r'(blocks|items|states)=([a-f0-9]{64})',text))
    assert counts=={'blocks':763,'items':976,'states':17112}
    assert len(hashes)==3
    results[mode]={'counts':counts,'ordered_content_sha256':hashes,'log':log.name,'log_sha256':file_hash(log)}
assert results['vanilla-order']['ordered_content_sha256']==results['prepared-order']['ordered_content_sha256']
record={'game_jar_sha256':file_hash(source/'jars/1.16.5.jar'),'results':results,
    'scope':'Original vm.a bootstrap bytecode with the same pinned dependencies; only initialization ordering differs. No account/world/graphics.',
    'physical_device':'NOT TESTED'}
(HERE/'bootstrap-host-contract-r11.json').write_text(json.dumps(record,indent=2))
print('ORIGINAL_BOOTSTRAP_DFU_ORDER_REGISTRY_ID_CONTENT_HASH_MATCH_PASS')
print(json.dumps(results['vanilla-order']))
