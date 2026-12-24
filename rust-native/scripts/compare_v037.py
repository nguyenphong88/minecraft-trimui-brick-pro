"""Read-only comparison of public vanilla declarations. Retains metadata only."""
from pathlib import Path
import sys,re,json,hashlib
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'research/appearance/local-reference'))
from read_brarchive import read_archive
base=Path('D:/XboxGames/Minecraft for Windows/Content')
version=re.search('Identity .*?Version="(.*?)"',(base/'appxmanifest.xml').read_text('utf-8-sig'))[1]
species=['pig','sheep','chicken','cow']
out=dict(package=version,source='Minecraft for Windows / vanilla only. Read-only. No runtime inference.',animals={k:{} for k in species},ui={})
def key(f):return tuple(map(int,re.findall('[0-9]+',f.parents[1].name)))
for kind,arc in [('resource','entity'),('behavior','entities'),('resource','ui')]:
 for path in sorted((base/'data'/(kind+'_packs')).glob('vanilla*/__brarchive/'+arc+'.brarchive'),key=key):
  for filename,raw in read_archive(path).items():
   animal=filename.split('.')[0]
   if animal not in species and filename!='inventory_screen.json':continue
   meta={'record':path.relative_to(base).as_posix()+'::'+filename,'sha256':hashlib.sha256(raw).hexdigest()}
   s=raw.decode('utf-8-sig')
   if arc=='ui' and filename=='inventory_screen.json':
    out['ui']=dict(meta,markers=[k for k in ['empty_armor_slot_helmet','empty_armor_slot_chestplate','empty_armor_slot_leggings','empty_armor_slot_boots','shield','hotbar','crafting','inventory','player_renderer','player_preview'] if k in s])
   if arc=='entity' and filename==animal+'.entity.json' and 'spawn_egg' in s:
    out['animals'][animal]['egg']=dict(meta,own_icon='spawn_egg_'+animal in s)
   if arc=='entities' and filename==animal+'.json' and 'is_spawnable' in s:
    out['animals'][animal]['behavior']=dict(meta,spawnable=bool(re.search('"is_spawnable"\\s*:\\s*true',s)),nameable='minecraft:nameable' in s,interaction='minecraft:spawn_egg_interaction' in s)
assert all(info['egg']['own_icon'] and info['behavior']['spawnable'] and info['behavior']['nameable'] for info in out['animals'].values())
print(version,out['ui']['markers'],[(n,f['behavior']['interaction'])for n,f in out['animals'].items()])
(root/'reports/v037-local-reference.json').write_text(json.dumps(out,indent=2)+'\n')
