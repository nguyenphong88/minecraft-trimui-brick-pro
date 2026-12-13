"""Collect dependency notices and their public-source provenance for the local package."""
from pathlib import Path
import concurrent.futures,hashlib,json,urllib.request,zipfile

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
OUT=HERE/'dependency-notices'
SOURCES={
    'LWJGL3-3.3.3.txt':'https://raw.githubusercontent.com/LWJGL/lwjgl3/3.3.3/LICENSE.md',
    'OpenAL-Soft-1.23.1-COPYING.txt':'https://raw.githubusercontent.com/kcat/openal-soft/1.23.1/COPYING',
    'DataFixerUpper-MIT.txt':'https://raw.githubusercontent.com/Mojang/DataFixerUpper/master/LICENSE',
}


def main():
    OUT.mkdir(exist_ok=True)
    def fetch(item):
        name,url=item;path=OUT/name
        data=path.read_bytes() if path.exists() else urllib.request.urlopen(url,timeout=30).read()
        path.write_bytes(data)
        return {'name':name,'url':url,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
    records=[]
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        jobs={pool.submit(fetch,item):item for item in SOURCES.items()}
        for job in concurrent.futures.as_completed(jobs):
            try:records.append(job.result())
            except Exception as error:raise RuntimeError('Notice fetch failed '+str(jobs[job])) from error
    jars=HERE/'minecraft-input-r3/jars'
    for jar in jars.glob('*.jar'):
        if jar.name=='1.16.5.jar':continue
        with zipfile.ZipFile(jar) as source:
            for name in source.namelist():
                if name.endswith('/') or not any(word in Path(name).name.upper() for word in ['LICENSE','NOTICE','COPYING']):continue
                if source.getinfo(name).file_size>2_000_000:continue
                output=OUT/(jar.stem+'--'+name.replace('/','_'))
                data=source.read(name);output.write_bytes(data)
                records.append({'name':output.name,'source_jar':jar.name,'entry':name,'sha256':hashlib.sha256(data).hexdigest()})
    (OUT/'provenance.json').write_text(json.dumps(records,indent=2))
    print('DEPENDENCY_NOTICES_COLLECTED',len(records))


if __name__=='__main__':main()
