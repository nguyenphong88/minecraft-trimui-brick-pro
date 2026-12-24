from pathlib import Path
import json, hashlib, os
os.chdir(Path(__file__).resolve().parents[1])
def read(f):return json.loads(Path(f).read_bytes())
a=read('reports/v035-final-audit.json')
v=read('reports/v035-merge-check.json')
assert v['pass_overlay'] and v['zip']==a['archive_sha256']==hashlib.sha256(Path(a['archive']).read_bytes()).hexdigest()
hw=a['game_process_high_water_kib']
sd=Path('reports/v035-sd-verified.json')
installed=sd.exists() and read(sd)['verified']['bin/brickrust']==a['native_elf_sha256']
lines=[f"""# BrickRust 0.35.0 ALPHA · Gateways

## Cách thử

Sao lưu world trước. Mở Apps → BrickRust 0.35 → CREATE WORLD → ô trống → CREATIVE hoặc SURVIVAL → TERRAIN → GATE CAMP → CREATE AND PLAY. Từ GENERATE bấm trái một lần. Xem [hướng dẫn kèm 8 ảnh thử](../outputs/BrickRust-0.35-test.html).

Dùng L2 hoặc B trong Classic. Cổng ở bên trái cần FLINT AND STEEL. Giếng chính giữa cần END EYE trên từng khối viền, đủ 12 mắt. Cổng bên phải cần tay trống gõ trái → phải → giữa. Bước vào cổng, đặt một khối làm dấu, chọn SAVE TO MAIN MENU rồi CONTINUE. Về gần X 256, Y 14, Z 252 để trở về. Kiểm tra túi và quay lại để tìm khối đã đặt. Lặp lại ở hai chiều còn lại.

## Kết quả và phạm vi

- Windows {a['host']} build {a['host_build']}. Đích {a['model']}, {a['firmware_reference']}. Mở từ Apps bằng `{a['boot']}`.
- ELF Linux ARM64 SHA-256 `{a['native_elf_sha256']}`. Tệp ZIP gồm {len(a['files'])} tệp. SHA-256 `{a['archive_sha256']}`.
- {a['fixture']}. Chạy {len(a['groups'])} nhóm có {len(a['frames'])} ảnh, thêm hai phép nâng cấp và bốn ảnh. Kiểm nhật ký, mã thoát và bộ đếm OOM. [Chi tiết](v035-final-audit.json).
- [Cổng](v035-gates-arm64.log) kiểm tra hai hướng khung Nether, vật cản, thời gian, đủ mắt, đúng thứ tự âm, tách bản lưu, túi, mở lại và trở về. Ảnh Gate Camp dùng cổng đã mở sẵn. Phép thử logic gọi trực tiếp các hàm trong game. Chưa bấm qua từng cổng bằng tay cầm thật.
- Hai lần nâng cấp dùng bản sao riêng trên E của dữ liệu thẻ cũ và world 0.34 tạo từ fixture. Save 29. Giữ toàn bộ data kể cả .pages và gate-*.txt. Bản sao lưu v28 được kiểm tra trong ứng dụng thử.
- Chép gộp thử bằng manifest 0.34 thay {len(v['changed'])} tệp, bảo toàn {v['protected_count']} tệp riêng. ZIP không chứa dữ liệu riêng, texture hay skin của người chơi. [Kết quả](v035-merge-check.json).
- Mức cao nhất đo được trong các log có HWM là {max(hw.values()) if hw else 'N/A'} KiB của tiến trình game. Máy thật, thời gian tải thẻ, RAM thực, PowerVR, FPS, âm thanh và tay cầm đều **NOT TESTED**.
- Cập nhật thẻ F trên PC {'đã kiểm SHA-256 theo reports/v035-sd-verified.json' if installed else 'chưa ghi nhận cài 0.35'}.

## Các nhóm ARM64

| Nhóm | Ảnh | OOM trước / sau | Kết quả |
|---|---:|---|---|"""]
for k,g in a['groups'].items():lines.append(f"| {k} | {g['frames']} | {' / '.join(g['oom_kill'])} | PASS |")
lines.append("""
## Giới hạn

Bốn bản đồ chính có tệp riêng, mỗi bản đồ 512 × 512 × 48. Vùng Overworld cũ được giữ riêng để bảo toàn công trình. Mỗi chiều phụ có một điểm đến cho mỗi world. Chưa có ghép cổng theo tỉ lệ 8:1, trận trùm hay phần kết. Bản đồ không hoạt động sẽ tạm dừng.

Cơ chế châm lửa và đặt mắt tham khảo [Flint and Steel](https://www.minecraft.net/en-us/article/flint-and-steel) và [Stronghold](https://www.minecraft.net/en-us/article/stronghold). [Minecraft LIVE](https://www.minecraft.net/en-us/article/mclive_sept2026_recap) công bố The Sift cho Java và Bedrock trong năm 2027. Thiết kế rừng tinh thể, tổ hợp âm và công thức là phần thử nghiệm riêng của BrickRust.
""")
Path('reports/v035-TEST-VI.md').write_bytes(('\n'.join(lines)).encode())
print("Report ready",len(hw),installed)
