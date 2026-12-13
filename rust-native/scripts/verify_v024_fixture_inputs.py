from pathlib import Path
import gzip,hashlib,json
R=Path(__file__).resolve().parents[1]
def sha(p):
 with Path(p).open('rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
elf=sha(R/'build/brickrust');expected={'brickrust':elf,'mnt/SDCARD/Apps/BrickRust/bin/brickrust':elf,'tmp/pack.brpack':sha(R/'private/bedrock-v012/pack/bedrock.brpack'),'tmp/expansion.brtex':sha(R/'private/bedrock-v024/expansion/expansion.brtex')};archives={}
for p in sorted((R/'build').glob('v024-*.cpio.gz')):
 verified={}
 with gzip.open(p,'rb')as f:
  while True:
   h=f.read(110);assert len(h)==110 and h[:6]==b'070701',p
   fields=[int(h[6+i*8:14+i*8],16)for i in range(13)];size=fields[6];namesize=fields[11];name=f.read(namesize).rstrip(b'\0').decode();f.read((-110-namesize)%4)
   if name=='TRAILER!!!':break
   digest=hashlib.sha256();remaining=size
   while remaining:
    b=f.read(min(remaining,1024*1024));assert b;remaining-=len(b)
    if name in expected:digest.update(b)
   f.read((-size)%4)
   if name in expected:assert digest.hexdigest()==expected[name],(p,name);verified[name]=digest.hexdigest()
 assert elf in verified.values(),p
 if any(n in p.name for n in ['mainloop','production','tools','containers','stress','wide','performance']):assert verified.get('tmp/pack.brpack')==expected['tmp/pack.brpack']and verified.get('tmp/expansion.brtex')==expected['tmp/expansion.brtex'],p
 archives[p.name]=dict(archive_sha256=sha(p),verified_embedded_inputs=verified)
assert len(archives)==14,len(archives)
out={'pass':True,'native_elf_sha256':elf,'expected_inputs':expected,'archives':archives,'streaming_hash_chunk_bytes':1048576,'physical_TG4040':'NOT TESTED'};(R/'reports/v024-fixture-inputs.json').write_text(json.dumps(out,indent=2));print('TEN_ACTUAL_INITRDS_INPUT_HASH_PASS')
