"""Build a PRIVATE local graphics pack from user-owned installed Bedrock.
Never called by public package.py. No account/world access, no game code copied.
"""
from pathlib import Path
import copy,io,json,math,struct,sys
from PIL import Image
import audit_bedrock_fidelity as ref
R=Path(__file__).resolve().parents[1];OUT=R/'private/bedrock-v012';a=ref.Audit(Path('D:/XboxGames/Minecraft for Windows/Content'),OUT);a.load()
def resource(name):return a.entries['resource_packs/'+name]['data']
def image(name):
 for ext in ('.png','.tga'):
  if 'resource_packs/'+name+ext in a.entries:return Image.open(io.BytesIO(resource(name+ext))).convert('RGBA')
 raise ValueError('missing texture '+name)
def rotated(p,pivot,degrees):
 x,y,z=[p[i]-pivot[i] for i in range(3)]
 for axis,deg in enumerate(degrees):
  a=math.radians(deg);c=math.cos(a);s=math.sin(a)
  if axis==0:y,z=y*c-z*s,y*s+z*c
  elif axis==1:x,z=x*c+z*s,-x*s+z*c
  else:x,y=x*c-y*s,x*s+y*c
 return [x+pivot[0],y+pivot[1],z+pivot[2]]
models={} 
for k,v in a.entries.items():
 if k.startswith('resource_packs/models/entity/'):
  for g in ref.geometries(json.loads(v['data'])):models[g['description']['identifier']]=g
for g in ref.geometries(json.loads((a.install/'data/skin_packs/vanilla/geometry.json').read_text())):models[g['description']['identifier']]=g

def resolve(name,stack=()):
 if name in stack:raise ValueError('geometry cycle')
 exact=name if name in models else next((k for k in models if k.split(':')[0]==name),None)
 if exact is None:raise ValueError('missing geometry '+name)
 g=copy.deepcopy(models[exact]);parents=exact.split(':')[1:];bones={}
 for parent in parents:
  for b in resolve(parent,stack+(name,))['bones']:bones[b['name']]=b
 for b in g.get('bones',[]):
  old=bones.get(b['name'],{});merged={**old,**b}
  # Legacy colon inheritance extends cubes; the wool overlay must retain base legs.
  if old.get('cubes') and b.get('cubes'):merged['cubes']=old['cubes']+b['cubes']
  bones[b['name']]=merged
 g['bones']=list(bones.values());return g
# Full source geometry for7existing kinds plus full player classic/slim.
spec=[(0,'geometry.humanoid.custom',None),(1,'geometry.humanoid.customSlim',None)]
for i,n in [(2,'villager_v2'),(3,'zombie'),(4,'sheep'),(5,'pig'),(6,'chicken'),(7,'creeper'),(8,'skeleton')]:
 d=json.loads(resource('entity/'+n+'.entity.json'))['minecraft:client_entity']['description'];spec.append((i,d['geometry']['default'],d['textures'].get('default',d['textures'].get('base'))))
atlas=Image.new('RGBA',(512,512));base=Image.new('RGBA',(256,128));compiled=[];meta=[]
faces=[[[1,0,0],[1,1,0],[1,1,1],[1,0,1]],[[0,0,1],[0,1,1],[0,1,0],[0,0,0]],[[0,1,1],[1,1,1],[1,1,0],[0,1,0]],[[0,0,0],[1,0,0],[1,0,1],[0,0,1]],[[1,0,1],[1,1,1],[0,1,1],[0,0,1]],[[0,0,0],[0,1,0],[1,1,0],[1,0,0]]]
face_names=['east','west','up','down','south','north'];shades=[.82,.72,1.,.55,.88,.7]
for ident,name,tex in spec:
 g=resolve(name);bones=g['bones'];names=[b['name']for b in bones];pixels=image(tex) if tex else Image.open(a.install/'data/skin_packs/vanilla/alex.png').convert('RGBA');tile=ident if ident>1 else 0;ox=tile%4*128;oy=tile//4*128
 if ident==4:
  # Sheep material TGA alpha is dye/tint control; facial RGB with alpha3 is
  # opaque in the original material, not a cutout. Default white sheep uses RGB.
  pixels.putalpha(255)
 if ident==2:
  # Plain unemployed Villager: exact base+plains layer, no profession hat.
  overlay=image('textures/entity/villager2/biomes/biome_plains');pixels=Image.alpha_composite(pixels,overlay)
 if pixels.width>128 or pixels.height>128:raise ValueError('atlas limit')
 atlas.paste(pixels,(ox,oy));binfo=[];verts=[]
 for bi,b in enumerate(bones):
  parent=names.index(b['parent']) if b.get('parent') in names else -1
  n=b['name'].lower();role=0
  if 'head'in n:role=1
  elif 'leg'in n:role=2 if n in ('leftleg','leftpants','leg0','leg3') else 3
  elif n=='arms' or 'sleeve'in n:role=0
  elif 'arm'in n or 'sleeve'in n:role=4 if 'left'in n else 5
  elif 'wing'in n:role=6 if n.endswith('0')else 7
  rot=b.get('rotation',[0.,0.,0.]);# bind_pose is metadata, not an extra rotation on already transformed modern geometry.
  binfo.append((parent,role,[v/16 for v in b.get('pivot',[0,0,0])],rot))
  if b.get('neverRender') or ident==2 and n in ('helmet','brim'):continue
  for cube in b.get('cubes',[]):
   origin=cube['origin'];size=cube['size'];uv=cube.get('uv',[0,0]);inflate=cube.get('inflate',0.);w,h,d=size
   rects=[[uv[0]+d+w,uv[1]+d,d,h],[uv[0],uv[1]+d,d,h],[uv[0]+d,uv[1],w,d],[uv[0]+d+w,uv[1],w,d],[uv[0]+2*d+w,uv[1]+d,w,h],[uv[0]+d,uv[1]+d,w,h]] if isinstance(uv,list) else None
   for fi,corners in enumerate(faces):
    if rects:rect=rects[fi]
    else:
     f=uv.get(face_names[fi]);
     if not f:continue
     rect=f['uv']+f.get('uv_size',[size[0],size[1]])
    for k in [0,1,2,0,2,3]:
     q=corners[k];pos=[origin[axis]-inflate+q[axis]*(size[axis]+2*inflate) for axis in range(3)]
     # Modern cube pivot defaults to its box centre. Legacy bind pose orients this
     # bone's mesh only; globally rotating parent would rotate child legs twice.
     if cube.get('rotation'):pos=rotated(pos,cube.get('pivot',[origin[i]+size[i]/2 for i in range(3)]),cube['rotation'])
     if b.get('bind_pose_rotation'):pos=rotated(pos,b.get('pivot',[0,0,0]),[-v for v in b['bind_pose_rotation']])
     pos=[v/16 for v in pos];t=[[0,1],[0,0],[1,0],[1,1]][k];mirror=cube.get('mirror',b.get('mirror',False));u=1-t[0] if mirror else t[0]
     # signed uv_size supports flipped faces; half-texel inward on either sign.
     def coord(start,length,t):return start+(.5 if length>=0 else -.5)+t*(length-(1 if length>=0 else -1))
     U=(ox+coord(rect[0],rect[2],u))/512;V=(oy+coord(rect[1],rect[3],t[1]))/512
     if not 0<=U<=1 or not 0<=V<=1:raise ValueError('UV outsideatlas')
     verts.append((bi,pos,[U,V],shades[fi]))
 compiled.append((ident,binfo,verts));meta.append({'id':ident,'geometry':name,'texture':tex,'texture_size':pixels.size,'bones':len(binfo),'vertices':len(verts),'animation':'native bounded walk/look/attack/emote subset; not completeMolang'})
# Exact16x16 textures in original block tiles. Tint only grayscale foliage,
# fixed plains-like tint pending biome implementation.
block_names=['grass_side','grass_top','dirt','stone','sand','log_oak','leaves_oak','brick','planks_oak','crafting_table_side','glowstone','stonebrick','cobblestone','coal_ore','log_oak_top','crafting_table_top']
for i,n in enumerate(block_names):
 im=image('textures/blocks/'+n).crop((0,0,16,16))
 if n=='grass_side':
  # Bedrock grass_sideTGA alpha is a biome-tint mask, not transparency.
  pix=im.load()
  for y in range(16):
   for x in range(16):
    red,green,blue,mask=pix[x,y];pix[x,y]=(int(red*.53),int(green*.77),int(blue*.34),255) if mask else (red,green,blue,255)
  assert im.getpixel((0,0))[1]>im.getpixel((0,0))[0] and im.getpixel((0,15))[3]==255
 if n in ('grass_top','leaves_oak'):
  pix=im.load()
  for y in range(16):
   for x in range(16):
    red,green,blue,alpha=pix[x,y];pix[x,y]=(int(red*.53),int(green*.77),int(blue*.34),alpha)
 base.paste(im,((i%4)*16,(i//4)*16))
# Privateoriginaltoolicons inunusedfallbackNPCatlas slot2.
item_entries={}
for packname in a.packs['resource_packs']:
 arc=a.install/'data/resource_packs'/packname/'__brarchive/textures/items.brarchive'
 if arc.exists():
  a.read(arc)
  for n,v in ref.read_archive(arc).items():
   if n in ('wood_pickaxe.png','stone_pickaxe.png','stone_axe.png','bucket_empty.png','bucket_water.png','iron_ingot.png','coal.png','stick.png','mutton_raw.png','gunpowder.png','bone.png','arrow.png'):item_entries[n]=v
for i,n in enumerate(['wood_pickaxe.png','stone_pickaxe.png','stone_axe.png']):
 im=Image.open(io.BytesIO(item_entries[n])).convert('RGBA');assert im.size==(16,16);base.paste(im,(128+i*16,0))
base.paste(image('textures/blocks/torch_on').crop((0,0,16,16)),(176,0))
for i,n in enumerate(['bed_feet_end','bed_feet_side','bed_feet_top','bed_head_end','bed_head_side','bed_head_top']):
 base.paste(image('textures/blocks/'+n).crop((0,0,16,16)),(128+i*16,32))
base.paste(image('textures/blocks/iron_ore').crop((0,0,16,16)),(240,16))
for n,x in [('mutton_raw.png',128),('stick.png',144),('coal.png',176),('gunpowder.png',192),('bone.png',208),('arrow.png',224)]:
 im=Image.open(io.BytesIO(item_entries[n])).convert('RGBA');assert im.size==(16,16);base.paste(im,(x,16))
base.paste(image('textures/blocks/wool_colored_white').crop((0,0,16,16)),(160,16))
for i,n in enumerate(['bucket_empty.png','bucket_water.png','iron_ingot.png']):
 im=Image.open(io.BytesIO(item_entries[n])).convert('RGBA');assert im.size==(16,16);base.paste(im,(192+i*16,0))
base.paste(image('textures/blocks/furnace_front_off').crop((0,0,16,16)),(208,64))
base.paste(image('textures/blocks/furnace_front_on').crop((0,0,16,16)),(208,112))
# Original flowing/still animation frames are sampled on nativefixed clock.
water=[]
for n in ['water_still_grey','water_flow_grey']:
 im=image('textures/blocks/'+n)
 frames=[]
 for frame in range(32):
  # flow32x32 tile reduced to16 for the shared blockatlas (documented).
  f=im.crop((0,frame*im.width,im.width,(frame+1)*im.width)).resize((16,16),Image.Resampling.NEAREST)
  pix=f.load()
  for y in range(16):
   for x in range(16):
    red,green,blue,alpha=pix[x,y];pix[x,y]=(int(red*.22),int(green*.49),int(blue*.90),255)
  frames.append(f.tobytes())
 water.extend(frames)
# packbody: originaltile region0 only(64x64); replacing fullbase would erase fallbackobjects.
body=bytearray(base.tobytes()+atlas.tobytes()+b''.join(water));body+=struct.pack('<I',len(compiled))
for ident,bones,verts in compiled:
 body+=struct.pack('<III',ident,len(bones),len(verts))
 for parent,role,pivot,rot in bones:body+=struct.pack('<iI6f',parent,role,*pivot,*rot)
 for bone,pos,uv,shade in verts:body+=struct.pack('<I6f',bone,*pos,*uv,shade)
h=0xcbf29ce484222325
for v in body:h=((h^v)*0x100000001b3)&0xffffffffffffffff
out=OUT/'pack/bedrock.brpack';out.parent.mkdir(parents=True,exist_ok=True);out.write_bytes(b'BRKREF01'+struct.pack('<IQ',len(body),h)+body)
manifest={'private_only':True,'source':'installeduserBedrock1.26.6501.0','pack_sha256':ref.digest(out.read_bytes()),'bytes':out.stat().st_size,'models':meta,'water_frames':64,'atlas_bytes':512*512*4,'body_dimensions_exact_from_source':True,'limits':['candidateversionstack','Molangsubset','defaultadultvariants','fixedfoliagetint','waterflow32to16sampling','Villagerunemployedplainslayeronly'],'sources_unchanged':all(ref.digest(Path(p).read_bytes())==v['sha256'] for p,v in a.sources.items())};assert manifest['sources_unchanged'];(out.parent/'manifest.json').write_text(json.dumps(manifest,indent=2),encoding='utf-8');print(json.dumps(manifest,indent=2))
