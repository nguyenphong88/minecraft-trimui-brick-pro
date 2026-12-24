from pathlib import Path
from PIL import Image
import hashlib,json
root=Path(__file__).resolve().parents[1]
out=root/'private/bedrock-v030/upgrade-arm64'
def glyph_rows(im,x,y):
 return [row-y for row in range(y,y+18) if any(min(im.getpixel((col,row)))>=235 for col in range(x,x+15))]
def measure(path):
 im=Image.open(path)
 assert im.size==(512,384) and im.mode=='RGB'
 return {'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'chest_counts':[glyph_rows(im,77+45*k,80) for k in range(3)],'bag_counts':[glyph_rows(im,78+45*k,212)for k in range(3)]}
before=measure(root/'work/v030-ui-before-fix/sort.png')
after=measure(out/'sort.png')
assert before['sha256']!=after['sha256']
for field in ['chest_counts','bag_counts']:
 assert all(len(r)>=7 and min(r)>=5 and max(r)<15 for r in after[field]),after
 assert all(len(r)<7 for r in before[field]),before
res={'screen':'512x384 Mesa ARM64','test':'Count rows at top three occupied cells in paired chest and backpack. Confirm visible glyphs with padding.','before':before,'after':after,'pass':True,'physical_TG4040':'NOT TESTED'}
(root/'reports/v030-chest-text.json').write_text(json.dumps(res,indent=2)+'\n',encoding='utf8')
print(res)