"""BrickRust0.9 skin importer:64x64PNG Classic/Slim -> native .brskin.
PNG decoded on Windows with existing Pillow; proposed native payload needs no PNG library.
"""
from pathlib import Path
import argparse,hashlib,json,struct,sys,zlib
MAGIC=b'BRKSKN01'
SIZE=64*64*4

def encode(source:Path,model:str)->bytes:
    from PIL import Image
    if model not in ['classic','slim']:raise ValueError('model must be classic or slim')
    if source.stat().st_size>1024*1024:raise ValueError('PNG larger than1MiB rejected')
    with Image.open(source) as im:
        if im.format!='PNG' or im.size!=(64,64):raise ValueError('prototype accepts64x64 PNG only; legacy/HD require explicit conversion')
        if getattr(im,'n_frames',1)!=1:raise ValueError('animated PNG unsupported')
        rgba=im.convert('RGBA').tobytes()
    flags=1 if model=='slim' else 0
    header=MAGIC+struct.pack('<HHI',64,64,flags)
    data=header+rgba
    return data+struct.pack('<I',zlib.crc32(data)&0xffffffff)

def decode(data:bytes)->dict:
    if len(data)!=16+SIZE+4:raise ValueError('wrong fixed-size skin payload')
    if data[:8]!=MAGIC:raise ValueError('wrong magic')
    w,h,flags=struct.unpack_from('<HHI',data,8)
    if (w,h)!=(64,64) or flags not in [0,1]:raise ValueError('invalid dimensions/model')
    if struct.unpack_from('<I',data,len(data)-4)[0]!=zlib.crc32(data[:-4])&0xffffffff:raise ValueError('checksum mismatch')
    return {'width':w,'height':h,'model':'slim'if flags else'classic','texture_bytes':SIZE,'file_bytes':len(data),'transparent_pixels':sum(a<255 for a in data[19:-4:4]),'sha256':hashlib.sha256(data).hexdigest(),'runtime':'BrickRust0.9 native skin format'}

def convert(source:Path,target:Path,model:str)->dict:
    if source.resolve()==target.resolve():raise ValueError('refuse overwrite source')
    if target.exists():raise FileExistsError('refuse overwrite existing output')
    data=encode(source,model);result=decode(data)
    target.parent.mkdir(parents=True,exist_ok=True)
    with target.open('xb')as f:f.write(data)
    if target.read_bytes()!=data:raise IOError('readback mismatch')
    return result

def self_test(folder:Path)->dict:
    from PIL import Image
    folder.mkdir(parents=True,exist_ok=True)
    source=folder/'original-uv-checker.png'
    if source.exists():raise FileExistsError('selftest requires fresh output directory')
    im=Image.new('RGBA',(64,64));im.putdata([((x//8)*31,(y//8)*31,120,0 if y>=48 else 255)for y in range(64)for x in range(64)]);im.save(source)
    before=source.read_bytes()
    results=[convert(source,folder/(m+'.brskin'),m)for m in ['classic','slim']]
    assert source.read_bytes()==before and all(j['transparent_pixels']==1024 for j in results)
    errors=0
    for invalid in [b'',b'wrong',encode(source,'classic')[:-1],encode(source,'classic')+b'x']:
        try:decode(invalid)
        except ValueError:errors+=1
    broken=bytearray(encode(source,'classic'));broken[20]^=1
    try:decode(broken)
    except ValueError:errors+=1
    bad=folder/'wrong-size.png';Image.new('RGBA',(128,128)).save(bad)
    try:encode(bad,'classic')
    except ValueError:errors+=1
    try:convert(source,source,'classic')
    except ValueError:errors+=1
    try:convert(source,folder/'classic.brskin','classic')
    except FileExistsError:errors+=1
    assert errors==8
    result={'pass':True,'platform':'Windows host/Pillow only','source_unchanged':True,'classic_and_slim_flags':True,'rgba_alpha_preserved':True,'negative_cases':errors,'skin_payloads':results,'ARM64_loader':'See release appearance-arm64 report','skin_UV_rendering':'See release visualreview; usercustomskin requires device test','physical_TG4040':'NOT TESTED'}
    (folder/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');return result

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--self-test',type=Path);p.add_argument('source',nargs='?',type=Path);p.add_argument('target',nargs='?',type=Path);p.add_argument('--model',choices=['classic','slim'],default='classic');a=p.parse_args()
    try:
        if a.self_test:r=self_test(a.self_test)
        elif a.source and a.target:r=convert(a.source,a.target,a.model)
        else:p.error('provide source.png target.brskin or --self-test directory')
        print(json.dumps(r,indent=2))
    except (ValueError,OSError)as e:print(str(e),file=sys.stderr);raise SystemExit(1)

