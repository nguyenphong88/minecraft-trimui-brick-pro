"""Offline negative tests; synthetic fixtures are not commercial game content."""
import hashlib,json,struct,sys
from pathlib import Path
from catalogue_bedrock import ROOT,INSTALL,jsonc,mcb_header,read_archive
from mcb_reference import decode

def rejected(fn,data):
    try:fn(data)
    except (ValueError,UnicodeError,struct.error):return
    raise AssertionError('malformed data accepted')

def header(key):
    b=key.encode();return b'\x7fMCB'+struct.pack('<HHH',1,21,110)+b'\0\0'+bytes([len(b)])+b

def text(s):
    b=s.encode();assert len(b)<128;return bytes([len(b)])+b

assert jsonc(b'{"url":"https://x//y",/*x*/"v":[1,2,],"quoted":"\\\"",}')=={'url':'https://x//y','v':[1,2],'quoted':'"'}
for b in [b'{"x":1,"x":2}',b'{/* broken',b'{"x":NaN}']:rejected(jsonc,b)
shape=header('minecraft:voxel_shape')+text('minecraft:test')+b'\1'+struct.pack('<6f',0,0,0,1,.5,1)
assert decode(shape)['value']=={'identifier':'minecraft:test','boxes':[{'min':[0.,0.,0.],'max':[1.,.5,1.]}]}
catalogue=header('minecraft:crafting_items_catalog')+b'\1'+text('construction')+b'\1\1'+text('itemGroup.name.test')+b'\1'+text('minecraft:stone')+b'\2'+text('minecraft:stone')+text('minecraft:brown_mushroom_block:14')
assert decode(catalogue)['value']=={'categories':[{'category':'construction','groups':[{'group':{'name':'itemGroup.name.test','icon':'minecraft:stone'},'items':['minecraft:stone','minecraft:brown_mushroom_block:14']}]}]}
for sample in [shape,catalogue]:
    for n in range(len(sample)):rejected(decode,sample[:n])
    rejected(decode,sample+b'\0')
for b in [shape[:-24]+struct.pack('<6f',1,0,0,0,1,1),shape[:-24]+struct.pack('<6f',float('nan'),0,0,1,1,1),header('minecraft:voxel_shape')+text('minecraft:test')+b'\xff\xff\xff\xff\x10',header('minecraft:voxel_shape')+text('minecraft:test')+b'\0',header('minecraft:crafting_items_catalog')+b'\1'+text('x')+b'\1\2']:
    rejected(decode,b)
# Selected installed records: exact EOF plus reject trailing and truncated records.
records=json.loads((ROOT/'private/reference-catalogue-v013/mcb-shapes-catalogues.json').read_text())
cache={};checked=0
for x in records:
    path,member=x['source'].split('::',1)
    if path not in cache:cache={path:read_archive(INSTALL/path)}
    data=cache[path][member];assert hashlib.sha256(data).hexdigest()==x['sha256']
    assert decode(data)=={k:v for k,v in x.items()if k not in ('source','sha256','pack')}
    rejected(decode,data[:-1]);rejected(decode,data+b'\0');checked+=1
assert checked==242
report={'pass':True,'installed_records_checked':checked,
 'synthetic':'JSONC comment/escape/trailingcomma; duplicate/nonfinite rejected; known shape and grouped catalogue with aux14',
 'negative':'all synthetic truncation offsets; installed last-byte truncation/trailing-byte; invalid bool/count/NaN/inverted box',
 'schema_validation':'NOT TESTED','runtime_parity':'NOT TESTED','physical_TG4040':'NOT TESTED'}
(ROOT/'reports/v013-reference-tests.json').write_text(json.dumps(report,indent=2),encoding='utf-8');print(json.dumps(report,indent=2))
