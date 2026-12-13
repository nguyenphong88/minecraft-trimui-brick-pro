"""Pinned build-only GNU compiler files. No runtime/package installation."""
from pathlib import Path
import hashlib,io,json,tarfile
from build_guest import ROOT,STOCK_LIBS,DIR,LINK,FILE
D=ROOT/"work/aot-study/gnu23"
COMPILER='#!/bin/sh\nexport PATH=/usr/bin:/bin\nexport LD_LIBRARY_PATH=/usr/lib/aarch64-linux-gnu:/lib/aarch64-linux-gnu:/usr/lib:/lib\nexec /usr/bin/gcc-10 -mcpu=cortex-a53 -I/zlib -L/output/lib "$@"\n'

def add_gnu(c):
 seen=set()
 for rec in json.loads((D/'provenance.json').read_text())['packages']:
  data=(D/(rec['Package']+'.deb')).read_bytes();assert hashlib.sha256(data).hexdigest()==rec['SHA256']
  pos=8
  while pos<len(data):
   size=int(data[pos+48:pos+58]);name=data[pos:pos+16].decode().strip().rstrip('/')
   if name.startswith('data.tar'):payload=data[pos+60:pos+60+size];break
   pos+=60+size+(size%2)
  else:raise ValueError('No data.tar')
  with tarfile.open(fileobj=io.BytesIO(payload)) as t:
   for e in t:
    n=e.name.removeprefix('./').rstrip('/')
    if not n or n in seen or not n.startswith(('usr/bin/','usr/lib/','usr/libexec/','usr/include/','lib/')):continue
    if '..' in Path(n).parts:raise ValueError('Unsafe')
    seen.add(n)
    if e.isdir():c.put(n,DIR)
    elif e.issym():c.put(n,LINK,e.linkname.encode())
    elif e.isfile() or e.islnk():c.put(n,FILE,t.extractfile(e).read())
 for name in ['as','ld']:
  c.put('usr/bin/'+name,LINK,('aarch64-linux-gnu-'+name).encode())
 for n in STOCK_LIBS:
  if n.startswith(('lib/','usr/lib/')):
   alias='lib/aarch64-linux-gnu/'+Path(n).name
   if alias not in seen:c.put(alias,LINK,('/'+n).encode())
