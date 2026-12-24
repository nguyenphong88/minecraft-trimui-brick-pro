from pathlib import Path
import base64,hashlib,json,html
root=Path(__file__).resolve().parents[1]
p=root/'private/bedrock-v029/field-arm64'
r=json.loads((p/'result.json').read_text())
assert r['pass']
panels=[
('routes','01','Chọn vùng', 'START  →  WORLDS','Chọn dòng 9 RIVER WILDS rồi nhấn A. Hãy dùng world đang chơi. Nếu muốn đổi world, trở về Surface trước.'),
('pack','02','Lấy đồ đi đường','Rương  ·  97  14  98','Nhấn B vào rương bên cạnh bàn chế tạo. Lấy đèn, kính, bạc hà, lúa mì và emerald. Mở túi bằng Y, kiểm tra số ô đã dùng. Ảnh mẫu đã xếp sẵn đồ.'),
('hare','03','Thử dẫn thỏ','Quầy  ·  100  14  90','Gặp HERBALIST ở quầy giữa, nhấn B và đổi 5 WHEAT lấy 6 WILD MINT. Cầm bạc hà, đi chậm để thỏ nhảy theo.'),
('river','04','Quan sát dòng sông','Cầu  ·  127  14  96','Đi theo đường lát đá về phía X tăng. Nhìn hai bên cầu và xoay camera. Hãy ghi lại FPS nếu bị khựng sau 1–2 phút.'),
('bridge','05','Dò đường vào hang','Cửa hang  ·  146  14  96','Cầm CAVE LENS. Chỉ số X +32 trong ảnh nghĩa là cần đi thêm 32 ô về phía X tăng. Tới cửa hang, đổi sang RIVER LANTERN.'),
('cave','06','Kiểm tra bọ hang','Hầm chính  ·  Z 96','Vào Survival để thử khả năng truy đuổi và tấn công. Nhấn X để đánh. Đổi ô cầm để quan sát ánh sáng gần người.'),
('grotto','07','Tìm khoáng thạch','Rương  ·  173  14  82   /   188  14  105','Đào STAR CRYSTAL hoặc lấy trong rương. Thử ghép một tinh thể với một STICK và một COAL để làm đèn. Đặt một khối gần cầu, về làng rồi quay lại.'),
]
cards=[]
for name,n,t,coord,txt in panels:
 b=(p/(name+'.png')).read_bytes()
 assert hashlib.sha256(b).hexdigest()==r['frames_sha256'][name]
 cards.append(f'<section id="p{n}"><img width="512" height="384" alt="{t}" src="data:image/png;base64,{base64.b64encode(b).decode()}"><div><b>{n} &nbsp; / &nbsp; {coord}</b><h2>{t}</h2><p>{txt}</p><label><input type="checkbox" id="c{n}"> Đã thử trên máy</label></div></section>')
page="""<!doctype html><html lang="vi"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>River Wilds • BrickRust 0.29</title>
<style>
*{box-sizing:border-box}body{background:#102224;color:#f8f4df;font:17px/1.6 system-ui, sans-serif;margin:auto;padding:0 5vw 72px;max-width:1210px}
nav,footer{display:flex;align-items:center;justify-content:space-between;gap:15px;flex-wrap:wrap}
nav{position:sticky;top:0;background:#102224fa;border-bottom:1px solid #47605b;padding:13px 0;z-index:1}
strong,b,small,output{font:600 14px/1.45 Consolas,monospace;color:#83dfc1}b{letter-spacing:.04em}small{color:#ffd890}
h1,h2{letter-spacing:-.04em;line-height:1.12;margin:10px 0 17px}h1{font-size:clamp(48px,9vw,106px)}h2{font-size:32px}
header{padding:44px 0 25px}p{max-width:760px;color:#d8e4db}section{display:grid;grid-template-columns:minmax(0,1.25fr) minmax(0,1fr);align-items:center;gap:4vw;padding:26px 0;border-top:1px solid #47605b}
img{width:100%;height:auto;image-rendering:pixelated;border-radius:5px}label,button{display:inline-flex;gap:9px;align-items:center;cursor:pointer;min-height:44px;color:#ffda95}
label:has(:checked){color:#83dfc1}input{height:21px;width:21px;accent-color:#83dfc1}button{background:transparent;padding:0 14px;border:1px solid #75978b;border-radius:6px;font-size:15px}details{margin:35px 0;padding:15px 0;border-top:1px solid #47605b}summary{cursor:pointer;color:#ffda95}pre{font:16px/1.65 system-ui,sans-serif;white-space:pre-wrap}progress{accent-color:#83dfc1;max-width:24vw;height:10px;margin-right:14px}@media(max-width:710px){body{font-size:16px}section{grid-template-columns:1fr}strong,b,small,output{font-size:13px}}
</style>
<nav><strong>BRICKRUST &nbsp; / &nbsp; 0.29</strong><div><progress max="8" value="0"></progress><output>0 / 8</output></div></nav>
<header><small>TRIMUI BRICK PRO &nbsp; · &nbsp; TG4040 &nbsp; / &nbsp; STOCK OS</small><h1>River Wilds</h1><p>Một vòng từ bến làng đến hang tinh thể. Sao lưu toàn bộ Apps/BrickRust trước khi chép gộp bản mới. Giữ thư mục data và cấu hình cũ.</p>
<p>Ảnh từ bản ARM64 chạy trên Mesa trong môi trường kiểm thử. Chỉ số FPS ở khung hình đầu không phản ánh tốc độ máy thật. Đánh dấu bên dưới khi bạn đã thử trên máy.</p></header>
""" + ''.join(cards) + """
<footer><div><b>08 &nbsp; / &nbsp; START → SAVE AND EXIT</b><h2>Mở lại world</h2><p>Kiểm tra vùng, rương, vật phẩm và khối đã đặt. Nếu gặp lỗi, giữ lại runtime.log và runtime.previous.log.</p><label><input type="checkbox" id="c08"> Đã thử lưu và mở lại</label></div><button type="button">Bỏ đánh dấu</button></footer>
<details><summary>Hướng dẫn cài, quay lại 0.28 và 12 công thức</summary><pre>"""+html.escape((root/'package-v029/HUONG-DAN-0.29.txt').read_text(encoding='utf8'))+"""</pre></details>
<script>
const boxes=[...document.querySelectorAll('input')],k='brickrust029';
try{let saved=JSON.parse(localStorage.getItem(k)||'[]');boxes.forEach((e,i)=>e.checked=saved[i]===true)}catch{}
function refresh(){const a=boxes.map(e=>e.checked),n=a.filter(Boolean).length;document.querySelector('output').value=n+' / 8';document.querySelector('progress').value=n;try{localStorage.setItem(k,JSON.stringify(a))}catch{}}
boxes.forEach(e=>e.onchange=refresh);document.querySelector('button').onclick=()=>{boxes.forEach(e=>e.checked=false);refresh()};refresh()
</script></html>"""
assert page.count('type="checkbox"')==8 and page.count('data:image/png;base64,')==7
(root/'outputs/BrickRust-0.29-test.html').write_bytes(page.encode())
print('Offline guide • verified images',len(cards),'• controls',8)
