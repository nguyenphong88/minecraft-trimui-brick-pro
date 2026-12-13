from pathlib import Path
import concurrent.futures,hashlib,json,lzma,urllib.request
P=Path('work/aot-study/gnu23');P.mkdir(exist_ok=True)
idx=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work/debian-bullseye-arm64-index.xz')
names=set('gcc-10 cpp-10 gcc-10-base libgcc-10-dev libc6-dev linux-libc-dev binutils-aarch64-linux-gnu binutils-common libbinutils libctf0 libctf-nobfd0 libisl23 libmpc3 libmpfr6 libgmp10 libzstd1 libstdc++6 libgcc-s1 zlib1g'.split())
records=[]
for block in lzma.decompress(idx.read_bytes()).decode().split('\n\n'):
 f=dict(l.split(': ',1) for l in block.splitlines() if ': ' in l and not l.startswith(' '))
 if f.get('Package') in names:records.append({k:f[k] for k in ['Package','Version','Filename','SHA256','Size']})
assert len(records)==len(names)
def fetch(r):
 out=P/(r['Package']+'.deb');data=out.read_bytes() if out.exists() else None
 if data is None:
  for base in ['https://deb.debian.org/debian/','https://archive.debian.org/debian/']:
   try:
    with urllib.request.urlopen(base+r['Filename'],timeout=45) as src:data=src.read()
    r['url']=base+r['Filename'];break
   except Exception:pass
 assert data is not None and hashlib.sha256(data).hexdigest()==r['SHA256'],r['Package']
 out.write_bytes(data);print('VERIFIED',r['Package'],len(data),flush=True);return r
with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:rows=list(pool.map(fetch,records))
(P/'provenance.json').write_text(json.dumps({'role':'build-only GNU compiler/linker compatibility study; NOT in app','index_sha256':hashlib.sha256(idx.read_bytes()).hexdigest(),'packages':rows},indent=2));print('GNU23_DOWNLOAD_PASS')
