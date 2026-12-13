"""Read-only source catalogue, not a runtime registry or proof of active pack order.
Only vanilla pack definitions and the package manifest are read. No worlds/accounts.
MCB header rules: https://github.com/LPaicen/brarchive-extractor/blob/main/docs/mcb-format.md
Independent bounded header implementation; no external code or schema bundled.
"""
from pathlib import Path, PurePosixPath
import hashlib, json, re, struct, sys, xml.etree.ElementTree as ET
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'research/appearance/local-reference'))
from read_brarchive import read_archive
INSTALL=Path('D:/XboxGames/Minecraft for Windows/Content')
OUT=ROOT/'private/reference-catalogue-v013'

def sha(data): return hashlib.sha256(data).hexdigest()
def jsonc(data):
    s=data.decode('utf-8-sig'); out=list(s); i=0; quoted=False
    while i<len(s):
        c=s[i]
        if quoted:
            if c=='\\': i+=2; continue
            if c=='"': quoted=False
        elif c=='"': quoted=True
        elif s[i:i+2]=='//':
            end=s.find('\n',i); end=len(s) if end<0 else end
            out[i:end]=' '*(end-i); i=end; continue
        elif s[i:i+2]=='/*':
            end=s.find('*/',i+2)
            if end<0: raise ValueError('unterminated comment')
            end+=2
            for n in range(i,end):
                if s[n] not in '\r\n': out[n]=' '
            i=end; continue
        i+=1
    s=''.join(out); out=list(s); i=0; quoted=False
    while i<len(s):
        if quoted:
            if s[i]=='\\': i+=2; continue
            if s[i]=='"': quoted=False
        elif s[i]=='"': quoted=True
        elif s[i]==',':
            j=i+1
            while j<len(s) and s[j].isspace(): j+=1
            if j<len(s) and s[j] in ']}': out[i]=' '
        i+=1
    def pairs(kv):
        d={}
        for k,v in kv:
            if k in d: raise ValueError('duplicate JSON key: '+k)
            d[k]=v
        return d
    return json.loads(''.join(out),object_pairs_hook=pairs,
                      parse_constant=lambda x: (_ for _ in ()).throw(ValueError('nonfinite '+x)))

def mcb_header(data):
    if len(data)<10 or data[:4]!=b'\x7fMCB': raise ValueError('invalid MCB header')
    version=struct.unpack_from('<HHH',data,4); pos=10
    def string():
        nonlocal pos
        n=0
        for i in range(5):
            if pos>=len(data): raise ValueError('truncated varuint')
            b=data[pos];pos+=1
            if i==4 and b>15: raise ValueError('varuint32 overflow')
            n|=(b&127)<<(7*i)
            if not b&128: break
        else: raise ValueError('unterminated varuint')
        if n>1048576 or n>len(data)-pos: raise ValueError('string bounds')
        v=data[pos:pos+n].decode('utf-8'); pos+=n; return v
    pre=string(); build=string(); key=string()
    if not key or pos>=len(data): raise ValueError('empty MCB payload/key')
    return dict(version=list(version),pre_release=pre,build_meta=build,payload_key=key,
                header_bytes=pos,payload_bytes=len(data)-pos,decode='HEADER ONLY / SCHEMA REQUIRED')

def declarations(j):
    out=[]
    def walk(v,path):
        if isinstance(v,dict):
            if isinstance(v.get('identifier'),str):out.append({'kind':'identifier_field','id':v['identifier'],'pointer':path+'/identifier'})
            for k,x in v.items():walk(x,path+'/'+k.replace('~','~0').replace('/','~1'))
        elif isinstance(v,list):
            for i,x in enumerate(v):walk(x,path+'/'+str(i))
    walk(j,'')
    if isinstance(j,dict):
        for group in ('animations','animation_controllers','render_controllers'):
            if isinstance(j.get(group),dict):out.extend({'kind':group,'id':k,'pointer':'/'+group+'/'+k}for k in j[group])
        out.extend({'kind':'legacy_geometry','id':k,'pointer':'/'+k}for k in j if k.startswith('geometry.'))
    return out

def main():
    OUT.mkdir(parents=True,exist_ok=True); sources={}; entries=[]; skips=[]
    def source(p):
        rel=p.relative_to(INSTALL).as_posix()
        with p.open('rb') as f: h=hashlib.file_digest(f,'sha256').hexdigest()
        sources[rel]={'bytes':p.stat().st_size,'sha256':h};return rel
    manifest=INSTALL/'AppxManifest.xml'; source(manifest)
    identity=next(x for x in ET.parse(manifest).getroot() if x.tag.split('}')[-1]=='Identity')
    def record(kind,pack,name,data,origin):
        path=PurePosixPath(name)
        if path.is_absolute() or '..' in path.parts or '\\' in name or '\x00' in name:raise ValueError('unsafe archive member')
        if not name.lower().endswith(('.json','.material')):return
        v={'kind':kind,'pack':pack,'name':name,'source':origin,'bytes':len(data),'sha256':sha(data)}
        try:
            if len(data)==0:v.update(encoding='EMPTY',note='Zero-byte source placeholder; not a decoded material')
            elif data[:4]==b'\x7fMCB':v.update(encoding='MCB',header=mcb_header(data))
            else:
                j=jsonc(data);v.update(encoding='JSONC',declarations=declarations(j))
                if name=='blocks.json' and isinstance(j,dict):v['visual_block_keys']=[k for k in j if k!='format_version']
        except (ValueError,UnicodeError,struct.error) as e:v.update(encoding='UNRESOLVED',error=str(e))
        entries.append(v)
    for kind in ('resource_packs','behavior_packs'):
        root=INSTALL/'data'/kind
        packs=sorted(p for p in root.iterdir() if p.is_dir() and re.fullmatch(r'vanilla(?:_\d+(?:\.\d+)+)?',p.name))
        for pack in packs:
            for p in sorted(pack.rglob('*.brarchive')):
                origin=source(p)
                if p.stat().st_size>32*1024*1024:
                    skips.append({'source':origin,'reason':'archive >32MiB bounded reader; media not registry input'});continue
                prefix=p.relative_to(pack/'__brarchive').as_posix().removesuffix('.brarchive')
                for name,data in read_archive(p).items():record(kind,pack.name,prefix+'/'+name,data,origin+'::'+name)
            for p in sorted(pack.rglob('*.json')):
                origin=source(p);record(kind,pack.name,p.relative_to(pack).as_posix(),p.read_bytes(),origin)
    # Re-read selected sources to detect concurrent update; originals are never written.
    changed=[]
    for rel,pin in sources.items():
        with (INSTALL/rel).open('rb') as f:h=hashlib.file_digest(f,'sha256').hexdigest()
        if h!=pin['sha256']:changed.append(rel)
    fingerprint=sha(json.dumps(sources,sort_keys=True,separators=(',',':')).encode())
    counts={k:sum(x['encoding']==k for x in entries)for k in ('JSONC','MCB','EMPTY','UNRESOLVED')}
    mcb_keys={k:sum(x.get('header',{}).get('payload_key')==k for x in entries)for k in sorted({x['header']['payload_key']for x in entries if 'header' in x})}
    report={'scope':'Installed vanilla pack source catalogue ONLY; no runtime resolution',
      'package_version':identity.attrib['Version'],'package_architecture':identity.attrib.get('ProcessorArchitecture'),
      'source_files':len(sources),'source_fingerprint_sha256':fingerprint,'sources_changed':changed,
      'entry_count':len(entries),'encodings':counts,'MCB_payload_keys':mcb_keys,'skipped_archives':skips,
      'runtime_active_stack':'NOT TESTED','built_in_block_item_state_registry':'NOT EXPORTED',
      'full_reference_catalogue_complete':False,'physical_TG4040':'NOT TESTED',
      'gaps':['MCB schemas must match and consume exact bytes before decoding is trusted',
              'Vanilla JSON is not the complete built-in block/item/state registry',
              'Pack precedence/experiments and behavior must be measured in isolated reference runtime'],
      'method_reference':'https://github.com/LPaicen/brarchive-extractor/blob/main/docs/mcb-format.md'}
    (OUT/'sources.json').write_text(json.dumps(sources,indent=2),encoding='utf-8')
    (OUT/'entries.json').write_text(json.dumps(entries,indent=2,ensure_ascii=True),encoding='utf-8')
    (ROOT/'reports/v013-reference-catalogue.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
    print(json.dumps(report,ensure_ascii=True,indent=2))
    if changed:raise SystemExit('Source changed during read')

if __name__=='__main__':main()
