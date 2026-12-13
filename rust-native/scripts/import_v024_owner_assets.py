from pathlib import Path
import argparse,hashlib,json,sys,io,struct
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'research/appearance/local-reference'));from read_brarchive import read_archive
p=argparse.ArgumentParser(description='Owner-only tools atlas update; installed Bedrock read-only; no accounts/world data.');p.add_argument('--base',type=Path,required=True);p.add_argument('--output',type=Path,default=R/'private/bedrock-v024/imported/expansion.brtex');a=p.parse_args();out=a.output.resolve();assert out.is_relative_to(R.resolve()),'Output must remain inside this project';assert not out.exists(),'Refuse overwrite';old=a.base.read_bytes();assert len(old)==180240 and old[:8]==b'BRKEXP01';h=0xcbf29ce484222325
for b in old[16:]:h=((h^b)*0x100000001b3)&0xffffffffffffffff
assert struct.unpack_from('<Q',old,8)[0]==h
ref=json.loads((R/'reports/v024-tools-reference.json').read_text());payload=bytearray(old[16:]);cache={};pins={}
for key,pin in ref['entry_pins'].items():
 if not key.startswith('texture/'):continue
 path,name=pin['source'].split('::',1);path=Path(path);assert path.resolve().is_relative_to(Path('D:/XboxGames/Minecraft for Windows/Content').resolve())
 if path not in cache:
  assert hashlib.sha256(path.read_bytes()).hexdigest()==ref['sources_sha256'][str(path)];cache[path]=read_archive(path)
 raw=cache[path][name];assert hashlib.sha256(raw).hexdigest()==pin['sha256'];im=Image.open(io.BytesIO(raw)).convert('RGBA');assert im.size==(16,16);slot=pin['slot'];pixels=im.tobytes()
 for y in range(16):off=(slot//16*16+y)*256*4+slot%16*16*4;payload[off:off+64]=pixels[y*64:y*64+64]
 pins[key]=pin
h=0xcbf29ce484222325
for b in payload:h=((h^b)*0x100000001b3)&0xffffffffffffffff
out.parent.mkdir(parents=True,exist_ok=True);out.write_bytes(b'BRKEXP01'+struct.pack('<Q',h)+payload);assert hashlib.sha256(out.read_bytes()).hexdigest()==ref['sha256'];print('OWNER_ASSET_IMPORT_SHA_PASS',out)
