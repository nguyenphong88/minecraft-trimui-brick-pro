from pathlib import Path
import base64,hashlib,json,html
root=Path(__file__).resolve().parents[1]
p=root/'private/bedrock-v031/meadow-arm64'
r=json.loads((p/'result.json').read_text())
assert r['pass']
panels=[
('meadow','01','Đến nông trại','START → WORLDS → SUNMEADOW','Nhấn A để đi. Mở rương ở 94 14 104 bằng B. Lấy lúa mì, kéo, chai thủy tinh và vài nông sản. Giữ một ô trống trên thanh công cụ. Ảnh toàn cảnh dùng góc máy trên cao.'),
('calf','02','Nuôi một con non','WHEAT × 2  /  B','Cầm lúa mì, đưa hai bò đến gần rồi nhấn B trên một con. Thử cho con non ăn. Chờ bố mẹ hết REST rồi dùng chai thủy tinh lấy sữa. Quay về phía Z 114 để tìm gà, cừu, thỏ và lợn.'),
('garden','03','Hái và trồng lại','X 108  /  Z 92–99','Tay không, nhấn B để hái cà chua hoặc quả mọng chín. Kiểm tra gốc còn lại, thử bón phân. Dùng X để thu cả cây rồi B để trồng lại trên đất đã cuốc.'),
('pantry','04','Nấu bữa trưa','X 92  /  Y 14  /  Z 104','Dùng than để chiên trứng và nướng cà chua trong lò cạnh rương. Ghép FRIED EGG, ROAST TOMATO và BREAD trong lưới 2×2 để nhận hai FIELD LUNCH.'),
]
cards=[]
for name,n,t,coord,txt in panels:
 b=(p/(name+'.png')).read_bytes()
 assert hashlib.sha256(b).hexdigest()==r['frames_sha256'][name]
 cards.append(f'<section id="p{n}"><img width="512" height="384" alt="{t}" src="data:image/png;base64,{base64.b64encode(b).decode()}"><div><b>{n} &nbsp; / &nbsp; {coord}</b><h2>{t}</h2><p>{txt}</p><label><input type="checkbox" id="c{n}"> Đã thử trên máy</label></div></section>')
page="""<!doctype html><html lang="vi"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Sunmeadow • BrickRust 0.31</title>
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
<nav><strong>BRICKRUST &nbsp; / &nbsp; 0.31</strong><div><progress max="5" value="0"></progress><output>0 / 5</output></div></nav>
<header><small>TRIMUI BRICK PRO &nbsp; · &nbsp; TG4040 &nbsp; / &nbsp; STOCK OS</small><h1>Sunmeadow</h1><p>Đi từ rương tiếp tế đến chuồng bò, thu hoạch hai luống cây rồi nấu một bữa ăn. Sao lưu toàn bộ Apps/BrickRust trước khi chép gộp bản mới. Giữ thư mục data và cấu hình cũ.</p>
<p>Ảnh từ bản ARM64 chạy trên Mesa trong môi trường kiểm thử. Chỉ số FPS ở khung hình đầu không phản ánh tốc độ máy thật. Đánh dấu bên dưới khi bạn đã thử trên máy.</p></header>
""" + ''.join(cards) + """
<footer><div><b>05 &nbsp; / &nbsp; START → SAVE AND EXIT</b><h2>Mở lại world</h2><p>Kiểm tra vùng, rương, cây và tuổi con non. Nếu gặp lỗi, giữ lại runtime.log và runtime.previous.log.</p><label><input type="checkbox" id="c05"> Đã thử lưu và mở lại</label></div><button type="button">Bỏ đánh dấu</button></footer>
<details><summary>Cài đặt, thao tác và 17 công thức</summary><pre>"""+html.escape((root/'package-v031/HUONG-DAN-0.31.txt').read_text(encoding='utf8'))+"""</pre></details>
<script>
const boxes=[...document.querySelectorAll('input')],k='brickrust031';
try{let saved=JSON.parse(localStorage.getItem(k)||'[]');boxes.forEach((e,i)=>e.checked=saved[i]===true)}catch{}
function refresh(){const a=boxes.map(e=>e.checked),n=a.filter(Boolean).length;document.querySelector('output').value=n+' / 5';document.querySelector('progress').value=n;try{localStorage.setItem(k,JSON.stringify(a))}catch{}}
boxes.forEach(e=>e.onchange=refresh);document.querySelector('button').onclick=()=>{boxes.forEach(e=>e.checked=false);refresh()};refresh()
</script></html>"""
assert page.count('type="checkbox"')==5 and page.count('data:image/png;base64,')==4
(root/'outputs/BrickRust-0.31-test.html').write_bytes(page.encode())
print('Offline guide • verified images',len(cards),'• controls',5)
