"""Import personal 64x64 PNG skins or a normal skin pack export into a separate BrickRust overlay."""
from pathlib import Path
import argparse, hashlib, io, json, re, struct, zipfile, zlib
from PIL import Image
from import_skin import decode
MODELS={'geometry.humanoid.custom':'classic','geometry.humanoid.customSlim':'slim'}
MAX=1024*1024
def ensure(ok,msg):
    if not ok: raise ValueError(msg)
def entry(name):
    return bool(re.fullmatch(r'[A-Za-z0-9_ -][A-Za-z0-9_ ().-]{0,127}\.png',name,re.I))
def skin(raw,model):
    ensure(len(raw)<=MAX and model in MODELS.values(),'PNG >1 MiB or bad model')
    with Image.open(io.BytesIO(raw),formats=['PNG']) as im:
        ensure(im.size==(64,64) and getattr(im,'n_frames',1)==1,'Need a static 64x64 PNG')
        rgba=im.convert('RGBA').tobytes()
    data=b'BRKSKN01'+struct.pack('<HHI',64,64,model=='slim')+rgba
    data+=struct.pack('<I',zlib.crc32(data)&0xffffffff)
    ensure(decode(data)['model']==model,'Bad skin payload')
    return data
def skins(path):
    ensure(not path.is_symlink() and path.is_file(),'Not a regular file')
    if path.suffix.lower()=='.png':
        ensure(path.stat().st_size<=MAX,'PNG too large')
        yield path.stem, 'slim' if path.stem.lower().endswith('_slim') else 'classic',path.read_bytes()
        return
    ensure(path.suffix.lower()=='.mcpack' and path.stat().st_size<=32*MAX,'Need a PNG or a .mcpack up to 32 MiB')
    with zipfile.ZipFile(path) as pack:
        files=pack.infolist()
        ensure(len(files)<=1024 and sum(f.file_size for f in files)<=64*MAX,'Pack too large')
        ensure(len({f.filename.casefold() for f in files})==len(files),'Duplicate pack paths')
        for f in files:
            ensure(not f.flag_bits&1 and not f.filename.startswith('/') and not set(f.filename.split('/'))&{'..','.'} and not any(c in f.filename for c in (':','\\')),'Unsupported archive')
            ensure(f.filename.split('/')[-1].lower() not in ('contents.json','contentkey.json'),'Only ordinary personal exports supported')
        def get(name):
            info=pack.getinfo(name)
            ensure(info.file_size<=MAX and not info.is_dir(),'Bad pack entry')
            return pack.read(info)
        m=json.loads(get('manifest.json').decode('utf-8-sig'))
        ensure([o['type'] for o in m['modules']]==['skin_pack'],'Need a skin-only pack')
        rows=json.loads(get('skins.json').decode('utf-8-sig'))['skins']
        ensure(isinstance(rows,list) and 0<len(rows)<=128,'Bad skin list')
        for row in rows:
            name=row['texture']
            ensure(entry(name) and row.get('type','free')=='free' and row.get('geometry') in MODELS,'Unsupported skin type, model or filename')
            yield Path(name).stem,MODELS[row['geometry']],get(name)
def build(inputs,out):
    ensure(not out.exists() and not out.is_symlink(),'Use a new output folder')
    unique={}
    for path in inputs:
        for name,model,raw in skins(path):
            data=skin(raw,model)
            h=hashlib.sha256(data).hexdigest()
            prefix=re.sub('[^A-Za-z0-9_-]','',name)[:12] or 'Custom'
            unique.setdefault(h,('My_'+prefix+'_'+h[:8]+'.brskin',model,data))
    ensure(len(unique)>0,'No skins to import')
    ensure(len({n.casefold() for n,_,_ in unique.values()})==len(unique),'Name collision')
    out.mkdir(parents=True,exist_ok=False)
    report=[]
    for idx,(h,(name,model,data)) in enumerate(unique.items()):
        page=1+idx//10
        dst=out/f'Batch-{page:02d}'/'Apps/BrickRust/data/skins'/name
        dst.parent.mkdir(parents=True,exist_ok=True)
        with dst.open('xb')as f:f.write(data)
        ensure(decode(dst.read_bytes())['sha256']==h,'Readback failed')
        report.append(dict(batch=page,file=name,model=model,sha256=h))
    (out/'index.json').write_text(json.dumps(report,indent=2),encoding='utf8')
    return report
if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('source',type=Path)
    ap.add_argument('--out',type=Path,required=True)
    ap.add_argument('--personal',action='store_true',required=True,help='I created these files or have permission to adapt them')
    args=ap.parse_args()
    p=args.source.resolve()
    ensure('premium_cache' not in {x.lower() for x in p.parts},'Do not use marketplace cache')
    files=sorted(f for f in p.iterdir() if f.suffix.lower() in ['.png','.mcpack']) if p.is_dir() else [p]
    try:
        result=build(files,args.out)
        print('Verified skins:',len(result),'batches:',result[-1]['batch'])
    except (OSError,ValueError,TypeError,KeyError,AttributeError,zipfile.BadZipFile,RuntimeError) as e:
        ap.error(str(e))
