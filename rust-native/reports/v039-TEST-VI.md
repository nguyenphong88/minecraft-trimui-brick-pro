# BrickRust 0.39 · Enchant

Bản thử nghiệm native Linux ARM64. Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh`. Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.39 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

## Phần đã kiểm tra (cùng một ELF ARM64)

| Nhóm ARM64 | Kết quả | OOM kill | Ảnh |
| --- | --- | --- | --- |
| core | PASS | 0 → 0 | 0 |
| launcher | PASS | 0 → 0 | 0 |
| async-save | PASS | 0 → 0 | 0 |
| legacy-modules (27 module) | PASS | 0 → 0 | 0 |
| realms | PASS | 0 → 0 | 0 |
| save-mainloop | PASS | 0 → 0 | 2 |
| gear | PASS | 0 → 0 | 0 |
| lobby | PASS | 0 → 0 | 6 |
| crossroads | PASS | 0 → 0 | 0 |
| gates (+ forge 0.38 + enchant 0.39) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, enchant_menu) | PASS | 0 → 0 | 10 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v32` nâng cấp lên `v33` kèm backup nguyên byte `.v32-backup.bin` (`upgrade32`). Tổng **26 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong 0.39 · Enchant

- **Bàn phù phép (`brickrust:enchanting_table`, block 123 / item 232, CRAFT-021):**
  - Chế tạo trong Survival trên Workbench bằng **4 Obsidian + 2 Diamond + 1 Book**; dựng khối 3D đế Obsidian, vải đỏ viền vàng + góc kim cương và cuốn sách nổi phía trên.
  - Bấm **B** vào Bàn phù phép mở menu `ENCHANT TABLE`: chọn Bậc I/II/III (tốn XP + Diamond), bấm **X** để gắn `Unbreaking`, hoặc chọn mục 4 để **Gỡ phù phép (`CRAFT-017`)** hoàn lại `1–3 XP`.
- **Sức mạnh Kệ sách (`CRAFT-022`):**
  - Tự động đếm `Bookshelf` (block `50`) đặt thành vòng **5×5** cách Bàn phù phép 2 ô (ở tầng `y` và `y+1`, kiểm tra khe trống ở giữa, tối đa **15 kệ**).
  - Mở khóa ngưỡng phù phép: Bậc I (`0+` kệ), Bậc II (`5+` kệ), Bậc III (`12+` kệ).
- **4 Phù phép thực tế & dữ liệu lồng nhau (`COMBAT-020`, `INVENTORY-020`, `INVENTORY-027`):**
  - `SHARPNESS I–III` (Kiếm): cộng `+1/+2/+3` sát thương cận chiến.
  - `EFFICIENCY I–III` (Cúp/Rìu/Xẻng): tăng tốc độ đào `1.3× / 1.6× / 2.0×`.
  - `PROTECTION I–III` (Giáp): cộng thêm điểm giáp bảo vệ, tự di chuyển cùng món giáp khi mặc/tháo.
  - `UNBREAKING I–III` (Công cụ/Giáp/Khiên/Cung): tiết kiệm độ bền tất định `25% / 40% / 55%`.
  - Tooltip phù phép màu tím hiển thị trên **Hotbar**, **Inventory** và **ENCHANT TABLE**. Toàn bộ **27/27 mục `INVENTORY`** đã đạt `NATIVE_SUBSET`.
- **Lưu trữ `v33` (`BRKENC01`, `SAVE-003`):** Lưu toàn bộ 42 ô phù phép (36 túi + 1 con trỏ + 5 trang bị đang mặc) xuyên chiều không gian; tự sao lưu nguyên byte `.v32-backup.bin` trước khi ghi đè save `v32`.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.39.0-ALPHA.zip`
- ZIP SHA-256: `3017db147adfe0f58b332547993e7740376fc02a1d62e5e56c400329e8afa94a`
- ELF SHA-256: `963c0b21f0d0d315a4a0470bac44602a2816366b7868d9ee278f43fe16c31ce6`
- Audit đầy đủ: `reports/v039-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.39-test.html`
