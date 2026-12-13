from pathlib import Path
import urllib.request,tomllib,json,hashlib,tarfile,concurrent.futures
root=Path(__file__).resolve().parents[1];tools=root/'tools';tools.mkdir(parents=True,exist_ok=True)
url='https://static.rust-lang.org/dist/channel-rust-stable.toml'
if (tools/'channel-rust-stable.toml').exists():data=(tools/'channel-rust-stable.toml').read_bytes()
else:
 with urllib.request.urlopen(url,timeout=45) as r:data=r.read()
(tools/'channel-rust-stable.toml').write_bytes(data);m=tomllib.loads(data.decode());print('RUST_CHANNEL',m['date'],m['pkg']['rust']['version'],flush=True)
choices=[('rustc','x86_64-pc-windows-msvc'),('rust-std','aarch64-unknown-linux-gnu'),('rust-std','x86_64-pc-windows-gnu'),('cargo','x86_64-pc-windows-msvc')]
def get(pair):
 pkg,target=pair;r=m['pkg'][pkg]['target'][target];u=r['xz_url'];sha=r['xz_hash'];out=tools/u.rsplit('/',1)[1]
 if not out.exists():
  with urllib.request.urlopen(u,timeout=90) as stream,out.open('wb') as f:
   while chunk:=stream.read(1048576):f.write(chunk)
 assert hashlib.file_digest(out.open('rb'),'sha256').hexdigest()==sha
 dest=tools/'unpacked';dest.mkdir(exist_ok=True)
 with tarfile.open(out) as t:t.extractall(dest,filter='data')
 print('VERIFIED',pkg,target,out.stat().st_size,flush=True);return {'package':pkg,'target':target,'url':u,'sha256':sha,'archive':str(out)}
with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:records=list(pool.map(get,choices))
(tools/'provenance.json').write_text(json.dumps({'channel_url':url,'channel_sha256':hashlib.sha256(data).hexdigest(),'date':m['date'],'rust_version':m['pkg']['rust']['version'],'components':records},indent=2))
with urllib.request.urlopen('https://piston-meta.mojang.com/mc/game/version_manifest_v2.json',timeout=45) as r:manifest=json.load(r)
latest=manifest['latest'];selected=[v for v in manifest['versions'] if v['id'] in latest.values()]
(root/'reference').mkdir(exist_ok=True);(root/'reference/mojang-latest.json').write_text(json.dumps({'manifest_url':'https://piston-meta.mojang.com/mc/game/version_manifest_v2.json','latest':latest,'entries':selected,'purpose':'Official release metadata reference only; no Mojang source/assets copied into Rust implementation'},indent=2))
print('MOJANG_LATEST',latest,flush=True)

import shutil
toolchain=tools/'toolchain';toolchain.mkdir(exist_ok=True)
for rec in records:
 base=tools/'unpacked'/Path(rec['archive']).name.removesuffix('.tar.xz')
 component=rec['package']+'-'+rec['target'] if rec['package']=='rust-std' else rec['package']
 shutil.copytree(base/component,toolchain,dirs_exist_ok=True)
print('RUST_TOOLCHAIN_INSTALLED_UNDER_E_PROJECT')
