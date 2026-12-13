from pathlib import Path
import urllib.request,hashlib,json,zipfile
root=Path('work/aot-study/log4j2261');root.mkdir(exist_ok=True)
records=[]
for module in ['log4j-api','log4j-core']:
 name=f'{module}-2.26.1.jar';url=f'https://repo.maven.apache.org/maven2/org/apache/logging/log4j/{module}/2.26.1/{name}'
 data=urllib.request.urlopen(url,timeout=40).read();expected=urllib.request.urlopen(url+'.sha1',timeout=30).read().decode().split()[0]
 assert hashlib.sha1(data).hexdigest()==expected
 (root/name).write_bytes(data)
 with zipfile.ZipFile(root/name) as z: native=[n for n in z.namelist() if n.startswith('META-INF/native-image/')]
 records.append({'name':name,'url':url,'published_sha1':expected,'sha256':hashlib.sha256(data).hexdigest(),'size':len(data),'native_image_metadata':native})
 print('VERIFIED_LOG4J',name,len(data),'native_metadata',len(native))
(root/'provenance.json').write_text(json.dumps({'version':'2.26.1','primary_docs':['https://logging.apache.org/log4j/2.x/download.html','https://logging.apache.org/log4j/2.x/manual/installation.html'],'artifacts':records},indent=2))
