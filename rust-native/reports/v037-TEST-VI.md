# BrickRust 0.37 · Village

Bản thử nghiệm native Linux ARM64. Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh`. Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.37 — NOT TESTED.** Chưa xác nhận FPS khi mở cửa, âm thanh, nút, tốc độ ghi thẻ hoặc GPU PowerVR. Không suy ra tốc độ máy từ ảnh Mesa. Đồ họa và nhận dạng của bản cài riêng không nằm trong ZIP.

Đã đối chiếu 26 tệp app trên F:\Apps\BrickRust. Giữ nguyên 10 tệp riêng, bao gồm hai skin và hai gói texture. Bản sao trước cập nhật ở E:\casino-99\minecraft-trimui-brick-pro\rust-native\private\sd-v036-before-037-20261221-004354. Đã chuyển 13 tệp world và lựa chọn world cũ về E:\casino-99\minecraft-trimui-brick-pro\rust-native\private\retired-v036-for-037.

## Phần đã kiểm tra

| Nhóm ARM64 | Kết quả | OOM kill | Ảnh |
| --- | --- | --- | --- |
| core | PASS | 0 → 0 | 0 |
| launcher | PASS | 0 → 0 | 0 |
| async-save | PASS | 0 → 0 | 0 |
| legacy-modules | PASS | 0 → 0 | 0 |
| realms | PASS | 0 → 0 | 0 |
| save-mainloop | PASS | 0 → 0 | 2 |
| gear | PASS | 0 → 0 | 0 |
| lobby | PASS | 0 → 0 | 6 |
| crossroads | PASS | 0 → 0 | 0 |
| gates | PASS | 0 → 0 | 0 |
| gateview | PASS | 0 → 0 | 6 |

Hai lượt bổ sung kiểm tra sáu ảnh với tài nguyên cá nhân và hai ảnh mở bản sao save v30. Tệp gốc và bản sao v30 trong fixture khớp từng byte. Bản v31 mở lại đúng các khối và túi đã kiểm tra. Tổng 22 ảnh. Ảnh trong trang hướng dẫn dùng đồ họa tích hợp. Các cảnh UI không xác nhận được cảm giác tay cầm.

- Hành trang 27 ô, thanh nhanh 9 ô, xem trước nhân vật và trang bị. Kiểm tra phím hướng tới được 46 vị trí với lưới 2×2 và 51 với lưới 3×3. Kiểm tra chuyển hàng rương 27 và 54 ô.
- Tạo, lưu và mở lại bảy lựa chọn địa hình. Village, Market, River Wilds và Sunmeadow là bốn điểm xuất phát trên cùng bản đồ 512×512×48 của mỗi world. Không gộp các bản lưu cũ.
- Ba dòng SAVE_PROFILE trên thẻ 0.36 ghi 12.589.564 byte ở luồng chính trong 894–939 ms ngay trước các khung hình 4862, 4940 và 5043 mất 904–950 ms. Log không ghi đích danh cửa. Mã phiên bản trước gọi lưu đồng bộ khi đổi trạng thái cửa. 0.37 vẽ cánh động và gom lưu nền sau 4 giây, vẫn lưu đầy đủ khi thoát bằng menu. Thử 202 lần đổi trạng thái, trong đó 201 lần khi chặn luồng ghi mất 49673 µs cộng lại trong VM. Đã kiểm tra dữ liệu cũ không đổi khi chặn ghi, sau đó nhả ghi và mở lại cả hai trạng thái. Đây là phép thử logic.
- Creative có bốn loại trứng. Có thể sinh con non khi dùng đúng trứng lên thú. Thẻ tên riêng hỗ trợ tối đa 16 ký tự, phím tắt R1 điền jeb_. Đã thử đặt tên, lưu, mở lại, từ chối chỗ chật, sai loài, tên trống và giới hạn 32 nhân vật. Màu lông thay đổi theo thời gian. Mặt giữ nguyên trên khung hình thử. Chưa có đe đặt tên hay thẻ tên trong Survival.
- Đối chiếu tệp vanilla chỉ đọc của Minecraft for Windows 1.26.7101.0 trong D:/XboxGames/Minecraft for Windows/Content. Báo cáo v037-local-reference.json chỉ ghi thuộc tính, đường dẫn và SHA. Có khai báo giao diện trang bị, nhân vật, hotbar, chế tạo và các trường trứng, đặt tên của bốn loài. Không thực thi Bedrock. Xem [quy tắc sinh con cùng loài](https://learn.microsoft.com/en-us/minecraft/creator/reference/content/entityreference/examples/entitycomponents/minecraftcomponent_spawn_egg_interaction?view=minecraft-bedrock-stable). Phím tắt, cách đặt tên và bảng bảy màu là lựa chọn giao diện của BrickRust.

## Tệp kiểm chứng

ZIP SHA-256 `8ca85610311be99243a6f394fe076e4faf977f5334e32adb91df42cf1c4029fb`  
ELF SHA-256 `22fefd0a75d2b13069fc0d9af6e1484e32ff32bbc77e8067a0f049107843f3de`

Xem v037-final-audit.json, v037-fixture-inputs.json và v037-merge-check.json. Khi kiểm thử trên máy, vào Creative → Village, thử đổi cửa khi tay trống, kiểm tra trứng và thẻ, lưu rồi vào lại. Giữ logs/runtime.log nếu thấy giật.
