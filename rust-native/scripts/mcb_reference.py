"""Independent bounded research decoder for TWO documented MCB layouts only.
Method is pinned in research/mcb-format-provenance/method-pin.json.
EOF validates layout consumption, not runtime semantics or full schema compatibility.
Decoded commercial data must remain under private/. No fallback/guessing.
"""
import math,re,struct
from catalogue_bedrock import mcb_header
class Reader:
    def __init__(self,data,pos):self.data=data;self.pos=pos
    def take(self,n):
        if n<0 or n>len(self.data)-self.pos:raise ValueError('truncated MCB payload')
        b=self.data[self.pos:self.pos+n];self.pos+=n;return b
    def count(self,limit=100000):
        n=0
        for i in range(5):
            b=self.take(1)[0]
            if i==4 and b>15:raise ValueError('varuint overflow')
            n|=(b&127)<<(7*i)
            if not b&128:
                if n>limit:raise ValueError('collection bound')
                return n
        raise ValueError('unterminated varuint')
    def text(self):return self.take(self.count(1048576)).decode('utf-8')
    def boolean(self):
        b=self.take(1)[0]
        if b>1:raise ValueError('invalid boolean')
        return bool(b)
    def vec3(self):
        v=struct.unpack('<3f',self.take(12))
        if any(not math.isfinite(x) or abs(x)>4096 for x in v):raise ValueError('nonfinite/out of bounds box')
        return list(v)
    def item_descriptor(self):
        # Legacy catalogue entries may carry an explicit auxiliary value, e.g. :14.
        s=self.text()
        if not re.fullmatch(r'[a-z0-9_.-]+:[a-zA-Z0-9_./-]+(?::-?[0-9]+)?',s):
            raise ValueError('invalid item descriptor at '+str(self.pos)+': '+repr(s[:120]))
        return s
    def identifier(self):
        s=self.text()
        if not re.fullmatch(r'[a-z0-9_.-]+:[a-zA-Z0-9_./-]+',s):raise ValueError('invalid namespaced identifier at '+str(self.pos)+': '+repr(s[:120]))
        return s

def decode(data):
    h=mcb_header(data);r=Reader(data,h['header_bytes']);key=h['payload_key']
    if key=='minecraft:voxel_shape':
        name=r.identifier();boxes=[]
        n=r.count(32)
        if n==0:raise ValueError('empty voxel shape')
        for _ in range(n):
            lo=r.vec3();hi=r.vec3()
            if any(a>b for a,b in zip(lo,hi)):raise ValueError('inverted box')
            boxes.append({'min':lo,'max':hi})
        value={'identifier':name,'boxes':boxes}
    elif key=='minecraft:crafting_items_catalog':
        categories=[]
        for _ in range(r.count(128)):
            name=r.text();groups=[]
            if not name or len(name)>256:raise ValueError('invalid category')
            for _ in range(r.count(10000)):
                group=None
                if r.boolean():
                    group={'name':r.text(),'icon':r.item_descriptor() if r.boolean() else None}
                    if not group['name']:raise ValueError('empty group name')
                groups.append({'group':group,'items':[r.item_descriptor() for _ in range(r.count(100000))]})
            categories.append({'category':name,'groups':groups})
        value={'categories':categories}
    else:raise ValueError('unsupported MCB payload; schema required')
    if r.pos!=len(data):raise ValueError('trailing MCB payload bytes')
    return {'header':h,'value':value,'bytes_consumed':r.pos,
            'layout_validation':'EXACT EOF / DOCUMENTED NARROW PROFILE',
            'schema_validation':'NOT TESTED','runtime_semantics':'NOT TESTED'}

if __name__=='__main__':
    import hashlib,json,sys
    from pathlib import Path
    from catalogue_bedrock import ROOT,INSTALL
    sys.path.insert(0,str(ROOT/'research/appearance/local-reference'))
    from read_brarchive import read_archive
    source=json.loads((ROOT/'private/reference-catalogue-v013/entries.json').read_text())
    results=[];errors=[];cache={}
    for e in source:
        if e.get('header',{}).get('payload_key') not in ('minecraft:voxel_shape','minecraft:crafting_items_catalog'):continue
        path,member=e['source'].split('::',1)
        if path not in cache:
            cache={path:read_archive(INSTALL/path)}
        data=cache[path][member]
        assert hashlib.sha256(data).hexdigest()==e['sha256'],'changed source'
        try:
            out=decode(data);out.update(source=e['source'],sha256=e['sha256'],pack=e['pack']);results.append(out)
        except ValueError as ex:errors.append({'source':e['source'],'error':str(ex)})
    p=ROOT/'private/reference-catalogue-v013/mcb-shapes-catalogues.json'
    p.write_text(json.dumps(results,indent=2),encoding='utf-8')
    counts={k:sum(x['header']['payload_key']==k for x in results)for k in ('minecraft:voxel_shape','minecraft:crafting_items_catalog')}
    report={'decoded':counts,'failed':errors,'decoded_data_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),
      'all_selected_consumed_exactly':not errors,'schema_validation':'NOT TESTED',
      'runtime_semantics':'NOT TESTED','physical_TG4040':'NOT TESTED',
      'provenance':'research/mcb-format-provenance/method-pin.json',
      'not_a_full_Bedrock_registry':True,'decoded_commercial_data':'PRIVATE ONLY'}
    (ROOT/'reports/v013-mcb-reference.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
    print(json.dumps(report,indent=2));assert not errors
