from pathlib import Path
import json,sys,os,hashlib,collections,re,io,zipfile,tempfile
sys.path.insert(0,'scripts')
from import_personal_skins import build,Image
from import_skin import encode
def png(i,size=64):
    b=io.BytesIO()
    im=Image.new('RGBA',(size,size),(i,124,80,255))
    im.putpixel((0,0),(20,40,160,0))
    im.save(b,format='PNG')
    return b.getvalue()
def mcpack(p,model='geometry.humanoid.customSlim',name='Cool.png',protected=False,typ='free'):
    with zipfile.ZipFile(p,'w')as z:
        z.writestr('manifest.json',json.dumps({'modules':[{'type':'skin_pack'}]}))
        z.writestr('skins.json',json.dumps({'skins':[dict(texture=name,geometry=model,type=typ)]}))
        if protected:z.writestr('contents.json','{}')
        z.writestr('Cool.png',png(13))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(dir=Path('work').resolve(),prefix='skin-qa-')as d:
    q=Path(d)
    fs=[]
    for i in range(11):
        p=q/(str(i)+('_slim' if i==2 else '')+'.png');p.write_bytes(png(i));fs.append(p)
    pack=q/'test.mcpack';mcpack(pack);fs.append(pack)
    before=list(map(sha,fs))
    a=build(fs+[fs[0]],q/'out')
    assert len(a)==12 and a[-1]['batch']==2 and a[-1]['model']==a[2]['model']=='slim'
    assert list(map(sha,fs))==before
    tmp=q/'synthetic.png';tmp.write_bytes(png(13))
    for i,info in enumerate(a):
        b=q/'out'/('Batch-%02d'%info['batch'])/'Apps/BrickRust/data/skins'/info['file']
        assert len(b.stem)<=24 and b.read_bytes()==encode(tmp if i==11 else fs[i],info['model'])
    fail=[]
    for case in ('unsupported','protected','path','paid','hd','existing','invalid'):
        p=q/'bad.mcpack'
        kw={'unsupported':dict(model='other'),'protected':dict(protected=True),'path':dict(name='../Cool.png'),'paid':dict(typ='paid')}
        mcpack(p,**kw.get(case,{}))
        if case=='hd':p=q/'bad.png';p.write_bytes(png(11,128))
        if case=='invalid':p.write_bytes(b'not a pack')
        try:build([p], q/('out' if case=='existing' else 'rejected'))
        except (ValueError,zipfile.BadZipFile):fail.append(case)
        else:raise AssertionError(case)
        assert not (q/'rejected').exists()
    assert len(fail)==7
    test=dict(passed=True,reference_encoder_matches=12,duplicate_suppressed=True,ten_plus_two=True,negative_tests=fail,host='Windows 11 build 26300 / Python + Pillow',device='NOT TESTED',arm64_new_imports='NOT TESTED')
base=Path(os.environ['APPDATA'])/'Minecraft Bedrock'
shared=base/'Users/Shared/games/com.mojang'
d=Path('D:/XboxGames/Minecraft for Windows/Content/data')
def load(f):return json.loads(f.read_text('utf-8-sig'))
def title(p,m):
    n=m['header']['name']
    if n=='pack.name':
        n=next(x[10:] for x in (p/'texts/en_US.lang').read_text('utf-8-sig').splitlines() if x.startswith('pack.name='))
    return ' '.join(re.sub('§.','',n).split())
report=dict(install=str(d),custom_entries=len(load(d/'skin_packs/custom/skins.json')['skins']),shared_skin_manifests=sum(len(list((shared/f).rglob('skins.json'))) for f in ('skin_packs','development_skin_packs')),premium_cache={},shared={},game='BrickRust 0.31.0-ALPHA',test=test)
for kind in ('skin_packs','resource_packs','behavior_packs','world_templates'):
    dirs=[f.parent for f in (base/'premium_cache'/kind).glob('*/manifest.json')]
    rec=dict(manifests=len(dirs))
    if kind=='skin_packs':
        rec['readable_lists']=0
        for p in dirs:
            try:lst=load(p/'skins.json')
            except (OSError,ValueError):continue
            if isinstance(lst,dict) and isinstance(lst.get('skins'),list):rec['readable_lists']+=1
    if kind=='behavior_packs':rec['script_modules']=sum(any(t['type']=='script' for t in load(p/'manifest.json')['modules'])for p in dirs)
    report['premium_cache'][kind]=rec
for kind in ('behavior_packs','resource_packs'):
    rows=[]
    for m in sorted((shared/kind).glob('*/manifest.json')):
        p=m.parent;meta=load(m);row=dict(name=title(p,meta),modules=[t['type'] for t in meta['modules']])
        if kind=='behavior_packs':
            custom=0;types=collections.Counter()
            for f in (p/'recipes').rglob('*.json'):
                for k,r in load(f).items():
                    if not k.startswith('minecraft:recipe_'):continue
                    types[k.split('recipe_',1)[1]]+=1
                    a={i:r[i] for i in ['key','ingredients','input','output','result','reagent'] if i in r}
                    if set(re.findall(r'"([\w.-]+):',json.dumps(a)))-{'minecraft'}:custom+=1
            row.update(recipes=types,custom_refs=custom,total=sum(types.values()),script_files=len(list((p/'scripts').rglob('*.js'))))
        rows.append(row)
    report['shared'][kind]=rows
report['total_recipes']=sum(r['total']for r in report['shared']['behavior_packs'])
report['recipes_with_custom_refs']=sum(r['custom_refs']for r in report['shared']['behavior_packs'])
report['installed_payloads_converted']=0
Path('reports/v031-personal-packs.json').write_text(json.dumps(report,indent=2,ensure_ascii=False),encoding='utf8')
print(report['premium_cache'],test,report['total_recipes'],report['recipes_with_custom_refs'])
print([(r['name'],r['total']) for r in report['shared']['behavior_packs']])