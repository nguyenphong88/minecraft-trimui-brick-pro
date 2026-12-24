from pathlib import Path
import json, os, hashlib
os.chdir(Path(__file__).resolve().parents[1])
def read(p):return json.loads(Path(p).read_bytes())
a=read('reports/v034-final-audit.json')
m=read('reports/v034-merge-check.json')
sd=read('reports/v033-sd-verified.json')
build=read('reports/build.json')
assert m['pass_overlay'] and m['zip']==a['archive_sha256']==hashlib.sha256(Path(a['archive']).read_bytes()).hexdigest()
assert all(a['supplemental_sd_snapshot_test']['checks'].values())
peak=max(a['game_process_high_water_kib'].values())
rows=[]
for n,g in a['groups'].items():
 report=read(g['report'])
 assert report['pass'] and report['native_elf_sha256']==build['elf_sha256']
 rows.append('| '+n+' | '+str(report.get('vm_mib','–'))+' | '+str(g['frames'])+' | '+str(a['game_process_high_water_kib'].get(n,'–'))+' | PASS |')
report=f"""# BrickRust 0.34.0 Alpha • Highlands

Đích thử là Trimui Brick Pro TG4040, Stock OS. Chọn Apps → BrickRust 0.34. Đường khởi chạy là `{a['boot']}`. Firmware dùng làm mốc là Stock v1.1.1-20260717. Firmware thật và khả năng chơi trên thiết bị **NOT TESTED**.

## Trạng thái thẻ và gói

- Đã chép **0.33** lên F:/Apps/BrickRust. Có {len(sd['verified'])} tệp ứng dụng được đối chiếu SHA-256 và {len(sd['preserved'])} tệp riêng được giữ nguyên. Bản sao trước khi cập nhật nằm ở `{sd['previous_files']}`.
- **0.34** nằm trên E:. ZIP có {len(a['files'])} tệp, dung lượng {a['size']:,} byte. Đã kiểm tra SHA-256, CRC, quyền thực thi bên trong ZIP và chép gộp mô phỏng trên danh sách băm 0.33. Các tệp thay đổi là {', '.join(m['changed'])}.
- Mã SHA-256 của ZIP là `{m['zip']}`.
- Sao lưu world trước. Thoát bằng SAVE AND EXIT. Chép gộp Apps trong ZIP vào gốc thẻ, giữ nguyên data, resources, skins và input.cfg. Không chép ảnh thử nghiệm, tệp .bin, .brskin, .brpack, .brtex hay dữ liệu từ private vào gói phát hành.
- Giữ cặp .bin và .pages cùng nhau. Save 28 có thể tạo bản sao nâng cấp của save cũ. Muốn quay lại bản cũ cần phục hồi cả ứng dụng và dữ liệu trước khi cập nhật.

## Nền tảng và bằng chứng

Máy build Windows 11 10.0.26300.10251. Công cụ {build['rustc']}. Mã chạy Linux {build['abi']['machine']}, trình nạp `{build['abi']['interpreter']}`. Xem reports/build.json và tools/provenance.json. SHA-256 của ELF là `{build['elf_sha256']}`.

Môi trường thử gồm {a['fixture']}. QEMU chỉ dùng để thử trên PC. Thiết bị dùng tệp native. Thư viện SDL, glibc Stock và các tệp riêng dùng để đối chiếu không đi kèm ZIP.

| Nhóm ARM64 | RAM VM (MiB) | Ảnh | HWM đo được (KiB) | Kết quả |
|---|---:|---:|---:|---|
{chr(10).join(rows)}

Cả 17 nhóm có bộ đếm oom_kill bằng 0 ở đầu và cuối, cùng 32 ảnh kiểm tra. Đỉnh quan sát từ tiến trình chạy thử là {peak:,} KiB. Phép đo có thể bao gồm tiến trình giám sát và tiến trình con, không thể suy ra lượng RAM trên máy thật.

- Tủ đồ có hai tên Alex, Steve khi có đủ tệp cá nhân. Bài thử kiểm tra tệp lỗi, chọn lại khi tên cũ không còn, lưu lựa chọn và từ chối ghi lựa chọn rỗng. Không xóa tệp cá nhân. Bản không có tệp dùng mô hình dự phòng.
- Sáu cách tạo world được kiểm tra với Creative và Survival luân phiên. Đã thử chặn ghi đè, trở lại đúng vùng, giữ địa hình và chế độ. Không thử toàn bộ tổ hợp seed và chế độ.
- Vùng 512 × 512 × 48 có 11 trạm trong Crossroads, 5 rương mới và 4.293 phép dò đường. Kiểm tra nâng cấp có nhật ký thay đổi so sánh 7.077.888 ô cũ, kiểm tra mép 511 và chặn điểm đến bị lấp.
- Bài bổ sung trên bản sao riêng của thẻ 0.32 mở River Wilds hai lần qua CONTINUE, giữ 7.077.888 ô, kiểm tra túi, bản sao save 25 và hai lần thoát thành công. Có thêm hai ảnh riêng. Chi tiết ở private/bedrock-v034/upgrade-sd-arm64/result.json.
- Trong các vòng trước, một lượt quá thời gian, một lượt dừng bảo vệ bộ nhớ khi lưu nhiều world trên máy ảo 384 MiB, một lượt hết chỗ trên rootfs khi ghi lần hai. Đã bỏ lượt tạo địa hình thừa, giới hạn thời gian từng phép thử, chạy lại nhóm làng ở VM 640 MiB và dùng vùng tmpfs 198 MiB riêng cho phép thử nâng cấp thẻ. Riêng nhóm core của ELF cuối đã dừng bảo vệ ở 256 MiB với oom_kill 0, sau đó chạy lại ở 384 MiB mà không đổi ngưỡng bảo vệ. Các kết quả trong bảng thuộc cùng ELF cuối.

## Tay cầm và kiểm tra thực địa

Log thẻ nhận Xbox 360 Controller, 6 trục, 16 nút, 1 hat. Đã đối chiếu [hướng dẫn tay cầm của Minecraft](https://www.minecraft.net/en-us/article/minecraft-controls). BrickRust giữ chữ in trên máy. Trục 2 và 5 ở mức -32768 trên 145 mẫu lưu trước đây. SDL ảo đã thử hai trục và tách camera khỏi cò. Đã thử 64 tổ hợp xử lý phím bằng mã. Nút L3/R3 và hành trình cò trên thiết bị vẫn cần xác minh.

1. Mở CHANGE SKIN, đổi giữa Alex và Steve. Bấm A để lưu. Tạo world trống bằng CREATE WORLD, chọn Creative và Crossroads. Kiểm tra nhấn đúp A để bay, B hạ độ cao. Thử L2 mở rương và R2 đào. Thử X, Y trong và ngoài menu.
2. Nếu cò không phản hồi, giữ SELECT rồi nhấn L1 khi chơi để về Classic. Kiểm tra camera bằng D-pad lên hoặc SELECT + R1. Trong bố trí Xbox, D-pad xuống thả một món.
3. Theo đường đến Beacon Bay, thử đánh dấu và đi nhanh bằng TRAVEL MAP. Chọn SAVE TO MAIN MENU, mở lại bằng CONTINUE. Mở thêm một ô Survival với seed tự chọn. Kiểm tra tốc độ khi đi qua ranh giới và sau khi chơi vài phút.
4. FPS, PowerVR, âm thanh, độ trễ thẻ, phím vật lý và hành vi khi mất điện trên TG4040 đều **NOT TESTED**. Giữ logs/runtime.log và logs/runtime.previous.log khi báo lỗi.
"""
Path('reports/v034-TEST-VI.md').write_bytes(report.encode())
print(m['zip'],a['size'],peak,len(rows),len(a['frames']),len(a['files']),m['protected_count'])
