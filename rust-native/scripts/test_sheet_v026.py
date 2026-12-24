from pathlib import Path
from html import escape
from html.parser import HTMLParser
import json,hashlib,base64
R=Path(__file__).resolve().parents[1]
d=R/'private/bedrock-v026/expedition-arm64'
r=json.loads((d/'result.json').read_bytes())
assert r['pass'] and r['native_elf_sha256']==hashlib.sha256((R/'package-v026/Apps/BrickRust/bin/brickrust').read_bytes()).hexdigest()
cases=[
('menu','Chọn chiều','START › WORLDS hiển thị ba thế giới và hai chiều. Mang theo cuốc đá, đuốc, sắt và bàn chế tạo. Ghi lại một ô đồ để đối chiếu khi trở về.'),
('ember','Tìm Sun Shard','Tới EMBER. Dùng cuốc đá hoặc tốt hơn ở XYZ (45,15,54) trong Survival. Nhặt mảnh vàng, đặt một khối ở chân cổng. Lưu và thoát.'),
('resume','Mở lại đúng chỗ','Mở lại game. Vẫn ở Ember, khối mới đặt còn nguyên. Kiểm tra số mảnh vàng và độ bền cuốc.'),
('frost','Tìm Moon Shard','Qua FROST. Đào quặng xanh trên cột và nhặt mảnh. Đặt hai đèn rồi kiểm tra khi trời tối. Mỗi đèn cần một đuốc và một mảnh tương ứng.'),
('snow','Bão tuyết','Vào START › SETTINGS › WEATHER chọn STORM. Thử đứng ngoài trời, sau đó đứng dưới mái. So sánh hiệu ứng và âm lượng.'),
('home','Trở về Surface','Về đúng dòng SURFACE của world đang chơi. Xác minh vị trí trở về, túi và rương. Đồ trong rương ở chiều khác phải nằm lại ở chiều đó.'),
('gallery','Chế tạo và dùng máy dò','Tại bàn chế tạo, ghép một SUN SHARD, một MOON SHARD và một IRON INGOT. Cầm ORE FINDER và nhấn B khi nhìn vào khoảng trống để quét bán kính 14 ô.'),
('sunrise','Dẫn thú','Đứng gần cừu và cầm WHEAT, lợn với CARROT, gà với WHEAT SEEDS. Lùi chậm, quan sát thú dừng gần bạn. Thử đổi sang tay trống.'),
('storm','Mưa và hiệu năng','Chọn STORM trên Surface. Xoay camera, di chuyển và chế tạo trong ít nhất hai phút. Ghi FPS thấp nhất và khi nào bị khựng.'),
('stars','Kiểm tra sau khi lưu','Chuyển về AUTO. Thử ngủ, cất đồ vào rương, để lò đang nung rồi lưu, thoát và mở lại. Ghi lỗi nếu vật phẩm hoặc tiến độ biến mất.')]
head="""<!doctype html><html lang="vi"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>BrickRust 0.26 · Phiếu thử TG4040</title>
<style>
*{box-sizing:border-box}body{margin:0 auto;max-width:1050px;background:#121922;color:#eaf0f2;font:16px/1.5 system-ui,sans-serif;padding:0 5% 4rem}h1{font-size:clamp(28px,5vw,48px);line-height:1.1;letter-spacing:-1px;margin:1rem 0}header{padding-top:2.7rem}header b,small,output{color:#84d8ce}header p,article p{color:#c2ced8}nav{display:flex;gap:14px;align-items:center;flex-wrap:wrap;padding:.8rem 0;position:sticky;top:0;background:#121922;border-bottom:2px solid #4a6872}button,select,textarea{font:inherit;padding:.45rem .7rem;border:1px solid #57727d;border-radius:6px;background:#1a2937;color:#fff}button,select{cursor:pointer}button{background:#ffbd76;color:#1a2026;font-weight:650}textarea{width:100%;resize:vertical;min-height:3.2rem}article{display:grid;grid-template-columns:minmax(0,34%) 1fr;gap:24px;align-items:center;border-bottom:1px solid #35404d;padding:1.5rem 0}img{width:100%;image-rendering:pixelated;border-radius:5px}h2{font-size:1.2rem;margin:0}label{display:block;margin-bottom:9px}select{margin-left:8px;font-size:.93rem}article:has(option[value="Lỗi"]:checked) h2{color:#ffae95}article:has(option[value="Đạt"]:checked) h2{color:#93e1b2}progress{width:120px;accent-color:#84d8ce}@media(max-width:620px){article{grid-template-columns:1fr;gap:12px}progress{display:none}body{font-size:15px}nav{justify-content:space-between}}
</style><header><b>BRICKRUST 0.26 / TG4040</b><h1>Chuyến đi qua ba vùng</h1><p>Sao lưu Apps/BrickRust trước khi cài. Ảnh tham khảo từ kiểm thử ARM64 trên PC. Chỉ ghi FPS quan sát trên máy thật. Phiếu chạy ngoại tuyến. Hãy tải kết quả trước khi đóng trang.</p></header><nav><progress max="10" value="0"></progress><output>0 / 10 đã thử</output><button type="button">Tải kết quả TXT</button></nav><main>"""
for i,(n,title,detail) in enumerate(cases,1):
 b=(d/(n+'.png')).read_bytes()
 assert hashlib.sha256(b).hexdigest()==r['frames_sha256'][n]
 img=base64.b64encode(b).decode()
 head+=f'<article><img src="data:image/png;base64,{img}" alt="Ảnh kiểm thử {n}"><div><h2><small>{i:02}</small>　{escape(title)}</h2><p>{escape(detail)}</p><label>Kết quả<select><option>Chưa thử</option><option value="Đạt">Đạt</option><option value="Lỗi">Lỗi</option></select></label><textarea rows="1" aria-label="Ghi chú bước {i}" placeholder="FPS, vị trí hoặc lỗi quan sát…"></textarea></div></article>'
head+="""
</main><p>Nếu có lỗi, giữ logs/runtime.log và logs/runtime.previous.log trước khi mở lại lần nữa. Phiếu không tự gửi dữ liệu.</p>
<script>
const rows=Array.from(document.querySelectorAll("article"));
const get=(r,s)=>r.querySelector(s);
function update(){const done=rows.filter(r=>get(r,"select").selectedIndex>0).length;
document.querySelector("progress").value=done;document.querySelector("output").textContent=done+" / "+rows.length+" đã thử"}
document.addEventListener("change",update);update();
document.querySelector("button").onclick=()=>{
const lines=rows.map(r=>get(r,"h2").textContent+" — "+get(r,"select").value+" / "+get(r,"textarea").value);
const file=new Blob(["\\ufeffBrickRust 0.26 · TG4040\\r\\n"+lines.join("\\r\\n")],{type:"text/plain;charset=utf-8"});
const a=document.createElement("a");a.href=URL.createObjectURL(file);a.download="BrickRust-026-ket-qua.txt";a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000)};
</script></html>"""
HTMLParser().feed(head)
assert head.count('<article>')==10 and 'http:' not in head and 'https:' not in head
(R/'outputs/BrickRust-0.26-test.html').write_text(head,encoding='utf8')
print('10 scenes, 10 entries, offline',len(head))
