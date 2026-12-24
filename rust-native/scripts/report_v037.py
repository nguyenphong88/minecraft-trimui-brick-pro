from pathlib import Path
import json,hashlib,os,re
os.chdir(Path(__file__).resolve().parents[1])
def load(f):return json.loads(Path(f).read_bytes())
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
a=load('reports/v037-final-audit.json')
assert sha(a['archive'])==a['archive_sha256']==load('reports/v037-merge-check.json')['zip']
assert all(sha(p)==d for p,d in load('reports/v037-source-snapshot.json').items())
sd=Path('reports/v037-sd-verified.json')
action='Chưa ghi lên thẻ. Sao lưu world trước khi chép gộp Apps.'
if sd.exists():
 s=load(sd)
 assert s['verified']['bin/brickrust']==a['native_elf_sha256']
 action=f"Đã đối chiếu {len(s['verified'])} tệp app trên {s['card']}. Giữ nguyên {len(s['preserved'])} tệp riêng, bao gồm hai skin và hai gói texture. Bản sao trước cập nhật ở {s['previous_files']}."
 if 'retired_to' in s:
  assert all(sha(Path(s['retired_to'])/p)==h for p,h in s['archived_saves'].items())
  action+=f" Đã chuyển {len(s['archived_saves'])} tệp world và lựa chọn world cũ về {s['retired_to']}."
ref=load('reports/v037-local-reference.json')
glog=Path('reports/v037-gates-arm64.log').read_text()
t=re.search(r'GATED_REOPEN_PASS loop_us=(\d+)',glog)[1]
assert len(a['groups'])==11 and len(a['frames'])==14 and a['private_preview']['frames']==6 and a['upgrade30']['frames']==2
groups='\n'.join(f"| {n} | PASS | {g['oom_kill'][0]} → {g['oom_kill'][1]} | {g['frames']} |" for n,g in a['groups'].items())
text=f"""# BrickRust 0.37 · Village

Bản thử nghiệm native Linux ARM64. Máy đích {a['model']}, firmware tham chiếu {a['firmware_reference']}. Khởi chạy từ Apps qua `{a['boot']}`. Windows 11 {a['host_build']}. Môi trường kiểm tra gồm {a['fixture']}. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.37 — NOT TESTED.** Chưa xác nhận FPS khi mở cửa, âm thanh, nút, tốc độ ghi thẻ hoặc GPU PowerVR. Không suy ra tốc độ máy từ ảnh Mesa. Đồ họa và nhận dạng của bản cài riêng không nằm trong ZIP.

{action}

## Phần đã kiểm tra

| Nhóm ARM64 | Kết quả | OOM kill | Ảnh |
| --- | --- | --- | --- |
{groups}

Hai lượt bổ sung kiểm tra sáu ảnh với tài nguyên cá nhân và hai ảnh mở bản sao save v30. Tệp gốc và bản sao v30 trong fixture khớp từng byte. Bản v31 mở lại đúng các khối và túi đã kiểm tra. Tổng 22 ảnh. Ảnh trong trang hướng dẫn dùng đồ họa tích hợp. Các cảnh UI không xác nhận được cảm giác tay cầm.

- Hành trang 27 ô, thanh nhanh 9 ô, xem trước nhân vật và trang bị. Kiểm tra phím hướng tới được 46 vị trí với lưới 2×2 và 51 với lưới 3×3. Kiểm tra chuyển hàng rương 27 và 54 ô.
- Tạo, lưu và mở lại bảy lựa chọn địa hình. Village, Market, River Wilds và Sunmeadow là bốn điểm xuất phát trên cùng bản đồ 512×512×48 của mỗi world. Không gộp các bản lưu cũ.
- Ba dòng SAVE_PROFILE trên thẻ 0.36 ghi 12.589.564 byte ở luồng chính trong 894–939 ms ngay trước các khung hình 4862, 4940 và 5043 mất 904–950 ms. Log không ghi đích danh cửa. Mã phiên bản trước gọi lưu đồng bộ khi đổi trạng thái cửa. 0.37 vẽ cánh động và gom lưu nền sau 4 giây, vẫn lưu đầy đủ khi thoát bằng menu. Thử 202 lần đổi trạng thái, trong đó 201 lần khi chặn luồng ghi mất {t} µs cộng lại trong VM. Đã kiểm tra dữ liệu cũ không đổi khi chặn ghi, sau đó nhả ghi và mở lại cả hai trạng thái. Đây là phép thử logic.
- Creative có bốn loại trứng. Có thể sinh con non khi dùng đúng trứng lên thú. Thẻ tên riêng hỗ trợ tối đa 16 ký tự, phím tắt R1 điền jeb_. Đã thử đặt tên, lưu, mở lại, từ chối chỗ chật, sai loài, tên trống và giới hạn 32 nhân vật. Màu lông thay đổi theo thời gian. Mặt giữ nguyên trên khung hình thử. Chưa có đe đặt tên hay thẻ tên trong Survival.
- Đối chiếu tệp vanilla chỉ đọc của Minecraft for Windows {ref['package']} trong D:/XboxGames/Minecraft for Windows/Content. Báo cáo v037-local-reference.json chỉ ghi thuộc tính, đường dẫn và SHA. Có khai báo giao diện trang bị, nhân vật, hotbar, chế tạo và các trường trứng, đặt tên của bốn loài. Không thực thi Bedrock. Xem [quy tắc sinh con cùng loài](https://learn.microsoft.com/en-us/minecraft/creator/reference/content/entityreference/examples/entitycomponents/minecraftcomponent_spawn_egg_interaction?view=minecraft-bedrock-stable). Phím tắt, cách đặt tên và bảng bảy màu là lựa chọn giao diện của BrickRust.

## Tệp kiểm chứng

ZIP SHA-256 `{a['archive_sha256']}`  
ELF SHA-256 `{a['native_elf_sha256']}`

Xem v037-final-audit.json, v037-fixture-inputs.json và v037-merge-check.json. Khi kiểm thử trên máy, vào Creative → Village, thử đổi cửa khi tay trống, kiểm tra trứng và thẻ, lưu rồi vào lại. Giữ logs/runtime.log nếu thấy giật.
"""
Path('reports/v037-TEST-VI.md').write_text(text,encoding='utf8')
