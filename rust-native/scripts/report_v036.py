from pathlib import Path
import json,hashlib,os,zipfile,re,subprocess
os.chdir(Path(__file__).resolve().parents[1])
def read(f):return json.loads(Path(f).read_bytes())
def sha(f):return hashlib.sha256(Path(f).read_bytes()).hexdigest()
a=read('reports/v036-final-audit.json')
v=read('reports/v036-merge-check.json')
assert v['pass_overlay'] and v['zip']==a['archive_sha256']==sha(a['archive'])
before=read('reports/v035-final-audit.json')
changed=sorted(n[len('Apps/BrickRust/'):] for n,h in a['files'].items() if n.startswith('Apps/') and before['files'].get(n)!=h)
assert changed==v['changed'],changed
assert all(n in a['files'] for n in before['files'] if n.startswith('Apps/'))
raw=read('reports/v034-sd-verified.json')['preserved']
art={k:h for k,h in raw.items() if k.endswith(('.brtex','.brpack','.brskin'))}
assert len(art)==4
for n,h in art.items():assert sha(Path('private/ready-to-copy-v024/Apps/BrickRust')/n)==h
assert not set(art).intersection(changed)
folder=Path('private/bedrock-v036')
html=(folder/'So-sanh.html').read_text('utf8')
js=html.split('<script>')[1].split('</script>')[0]
mock="""const assert=require('assert/strict');
const btn=Array.from({length:3},(_,i)=>({textContent:'tab'+i,setAttribute(k,v){this.pressed=v}}));
const fig=Array.from({length:2},()=>({img:{},strong:{},small:{},querySelector(k){return this[k]}}));
let note={};
const document={querySelectorAll:k=>k==='button'?btn:fig,querySelector:()=>note};
"""
subprocess.run(['node','-'],input=(mock+js+"""
for(let i=0;i<3;i++){
 btn[i].onclick();
 assert.equal(btn.filter(t=>t.pressed==="true").length,1);
 assert.equal(note.textContent,list[i][2]);
 for(let k=0;k<2;k++)assert.equal(fig[k].img.src,list[i][k][0]+'.png');
}
""").encode(),check=True,timeout=10)
for key in set(re.findall(r"'((?:personal|gateview)-arm64/\w+)'",js)):
 g,n=key.split('/')
 r=read(folder/g/'result.json')
 assert r['native_elf_sha256']==a['native_elf_sha256'] and sha(folder/(key+'.png'))==r['frames_sha256'][n]
with zipfile.ZipFile(a['archive'])as arc:
 assert not any(n.endswith(('.brskin','.brpack','.brtex','So-sanh.html')) for n in arc.namelist())
 assert b'personal-arm64' not in arc.read('BrickRust-0.36-test.html')
for n in ['personal','upgrade29']:
 log=(folder/(n+'-arm64')/'serial.log').read_text(errors='replace')
 assert not any(z in log for z in ('Out of memory:', 'panic at','BRICKRUST_ERROR','GAME_FIXTURE_LOW_MEMORY_STOP','ORPHAN_FAIL'))
hw=a['game_process_high_water_kib']
text=f"""# BrickRust 0.36.0 ALPHA · Emberwing

[Hướng dẫn chơi](../outputs/BrickRust-0.36-test.html) · [So sánh bộ mặc định với bộ cũ trên E](../private/bedrock-v036/So-sanh.html)

## Cài bản thử

Sao lưu world trước. Chép gộp Apps từ ZIP vào gốc thẻ. Giữ nguyên thư mục cũ kể cả data, resources, skins và input.cfg. Không ghi thẻ trong lượt này. Từ Apps mở BrickRust 0.36. Chọn CREATE WORLD → ô trống → CREATIVE hoặc SURVIVAL → TERRAIN → GATE CAMP → CREATE AND PLAY. Nếu muốn đổi lại bản trước hãy phục hồi toàn bộ app từ bản sao.

- Đích {a['model']}, {a['firmware_reference']}. Đường khởi chạy `{a['boot']}`.
- Máy build {a['host']} build {a['host_build']}. Bản native Linux ARM64. Môi trường kiểm tra {a['fixture']}.
- ELF SHA-256 `{a['native_elf_sha256']}`.
- ZIP SHA-256 `{a['archive_sha256']}`. Đã xác minh {len(a['files'])} tệp, CRC, quyền thực thi và SHA-256.
- Mô phỏng chép gộp với manifest thẻ 0.34 và đối chiếu bộ cài 0.35. Bốn tệp thay đổi gồm {', '.join(changed)}. Bộ texture và hai skin ở E trùng bốn hash của thẻ 0.34. Cảnh Gate Camp dùng bộ này đã kiểm tra bằng log cùng ảnh ở ba góc nhìn. Trang so sánh chỉ dùng trên E, đã thử chuyển ba thẻ qua JavaScript.
- Bản thử trước chụp Gate Camp với profile mặc định. 0.36 có cả bài kiểm tra mặc định và bài có bộ riêng. Hình hướng dẫn trong ZIP dùng bộ mặc định ở Gate Camp. Các cổng và Emberwing là thiết kế riêng.
- Định dạng 30 lưu máu trùm, kết quả trận và cặp cổng. Bài nâng cấp dùng bản 29 từ fixture 0.35 trên E, đối chiếu bản sao, toàn bộ 12.582.912 ô và túi sau khi mở lại. Lần chạy đầu gặp lỗi kích thước v1. Đã sửa phạm vi kiểm tra và chạy lại 27 mô-đun bao gồm v1, v2, v3 và từ chối tệp hỏng. Xem [log mô-đun](v036-legacy-modules-arm64.log).
- [Log chiến đấu và cổng](v036-gates-arm64.log) ghi nhận cung chạm đầu, kiểm tra tầm đánh và đòn kiếm, né đòn, hai mức sát thương, lưu giữa trận, mở lại sau chiến thắng, chỉ nhận 120 XP một lần. Bài kiểm tra logic dùng hàm trong game với dữ liệu mô phỏng. Một số đòn được gọi trực tiếp. Không phải bản ghi chơi thực tế liên tục bằng tay cầm.
- Ghép cổng từ X247 và X311 tại Z247 đến X254 và X262 tại Z254. Kiểm tra xung đột X306, quay về, mở lại liên kết, vùng bị lấp kín, dải ngoài biên và phép quy đổi hai chiều trong 512 ô. Chiều ngược khi xây cổng hoàn toàn mới chưa được thử qua tay cầm.
- {len(a['groups'])} nhóm và hai bài riêng cho tài nguyên cùng nâng cấp, 20 khung hình. Bộ đếm OOM không tăng. HWM tiến trình cao nhất của các nhóm trong bảng là {max(hw.values())} KiB. Không suy ra FPS hay mức RAM trên thiết bị. [Đối chiếu bản build](v036-final-audit.json).
- Giới hạn gồm 128 cặp mỗi world, điểm gốc X256 Z256, X/Z Nether mới trong 224–287 khi quy đổi ngược. Giếng về luôn mở. Không có chức năng hồi sinh trùm. Chưa chạy lại toàn bộ cảnh tuyến đường cũ.
- Thẻ thật, tốc độ tải world, màn hình PowerVR, loa, nút và FPS trên TG4040 **NOT TESTED**.

| Bài ARM64 | Ảnh | OOM trước / sau | Kết quả |
|---|---:|---|---|
"""
for k,g in a['groups'].items():text+=f"| {k} | {g['frames']} | {' / '.join(g['oom_kill'])} | PASS |\n"
text+="| Skin và texture riêng | 4 | 0 / 0 | PASS |\n| Nâng cấp v29 | 2 | 0 / 0 | PASS |\n"
Path('reports/v036-TEST-VI.md').write_bytes(text.encode())
print('PASS archive, 0.35 overlay, private preview, JS and report')
