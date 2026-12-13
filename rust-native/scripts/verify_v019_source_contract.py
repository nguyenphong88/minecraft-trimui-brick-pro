from pathlib import Path
import json,struct,hashlib
R=Path(__file__).resolve().parents[1];P=R/'private/bedrock-v012/pack/bedrock.brpack';b=P.read_bytes();assert b[:8]==b'BRKREF01';n=20+256*128*4+512*512*4+64*16*16*4;count=struct.unpack_from('<I',b,n)[0];n+=4;models={}
for _ in range(count):
 ident,nb,nv=struct.unpack_from('<III',b,n);n+=12;bones=[]
 for _ in range(nb):bones.append(struct.unpack_from('<iI6f',b,n));n+=32
 verts=[]
 for _ in range(nv):verts.append(struct.unpack_from('<I6f',b,n));n+=28
 models[ident]=(bones,verts)
assert n==len(b)
def bounds(v):return [[min(p[i+1]for p in v)*16,max(p[i+1]for p in v)*16]for i in range(3)]
def close(a,b):return all(abs(x-y)<1e-4 for r,s in zip(a,b)for x,y in zip(r,s))
# Bone0 sheepbody, bone2 pigbody: constants independently derived from original
# origin/size/inflate/pivot, in pixel units. Head/feet give grounding cross-check.
checks={};sb,sv=models[4];pb,pv=models[5]
checks['sheep_12cubes_base_and_wool_preserved']=len(sv)==432
sheepbody=bounds([v for v in sv if v[0]==0]);checks['sheep_body_horizontal_and_grounded']=close(sheepbody,[[-5.75,5.75],[10.25,19.75],[-9.75,9.75]])
pigbody=bounds([v for v in pv if v[0]==2]);checks['pig_cube90_X_boxcentre_horizontal']=close(pigbody,[[-5.5,5.5],[5.5,14.5],[-9.5,7.5]])
checks['sheep_basefeet_zero']=abs(min(v[2]for v in sv))<1e-6
checks['pig_basefeet_zero']=abs(min(v[2]for v in pv))<1e-6
ref=R/'private/bedrock-v012/reference';player=json.loads((ref/'animations/player.animation.json').read_text())['animations'];fp=json.loads((ref/'animations/player_firstperson.animation.json').read_text())['animations']
checks['original_riding_arm36_and_leg81_yaw18']=player['animation.player.riding.arms']['bones']['rightarm']['rotation']==[-36.,0.,0.]and player['animation.player.riding.legs']['bones']['rightleg']['rotation'][:2]==['-81.0 - this','18.0 - this']
checks['original_emptyhand_position_preserved']=fp['animation.player.first_person.empty_hand']['bones']['rightarm']['position']==[13.5,-10.,12.]
from PIL import Image
im=Image.open(ref/'sheep.tga').convert('RGBA');start=20+256*128*4;rgba=b[start:start+512*512*4]
# Model4 atlas tile x0,y128; preserveRGB, opaque mask conversion.
checks['sheep_RGB_preserved_tintmask_not_cutout']=all(tuple(rgba[((y+128)*512+x)*4:((y+128)*512+x)*4+4])==(*im.getpixel((x,y))[:3],255)for y in range(64)for x in range(64))
for i,name in enumerate(['bed_feet_end','bed_feet_side','bed_feet_top','bed_head_end','bed_head_side','bed_head_top']):
 im=Image.open(ref/'textures/blocks'/(name+'.png')).convert('RGBA');base=b[20:20+256*128*4];checks['bed_tile_RGBA_'+name]=all(tuple(base[((y+32)*256+128+i*16+x)*4:((y+32)*256+128+i*16+x)*4+4])==im.getpixel((x,y))for y in range(16)for x in range(16))
sleep=json.loads((ref/'animations/player.animation.json').read_text())['animations']['animation.player.sleeping'];checks['source_sleep_rootminus90_head30']=sleep['bones']['root']['rotation'][0]==-90.0 and sleep['bones']['head']['rotation'][0]=='30.0 - this'
player_scale=json.loads((ref/'entity/player.entity.json').read_text())['minecraft:client_entity']['description']['scripts']['scale'];checks['source_player_scale_0_9375']=player_scale=='0.9375'
meta=json.loads((ref/'sources.json').read_text());checks['copied_reference_SHA_unchanged']=all(hashlib.sha256((ref/n).read_bytes()).hexdigest()==v['sha256']for n,v in meta.items())
result={'pass':all(checks.values()),'checks':checks,'pack_sha256':hashlib.sha256(b).hexdigest(),'sheep_body_bounds_pixels':sheepbody,'pig_body_bounds_pixels':pigbody,'scope':'Source geometry/animation data consistency; Bedrock runtime frame equivalence NOT TESTED','physical_TG4040':'NOT TESTED'};(R/'reports/v019-source-contract.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps(result,indent=2));assert result['pass']