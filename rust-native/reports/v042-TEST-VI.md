# BrickRust 0.42 · Redstone Automation (Lượt 1 Roadmap M08)

Bản thử nghiệm native Linux ARM64 triển khai Lượt 1 theo [BEDROCK-ROADMAP.txt](../planning/BEDROCK-ROADMAP.txt). Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh` (label `BrickRust 0.42`). Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.42 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR cho bản `0.42`. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ 0.38..0.41 + automation 0.42) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, redstone, brew, automation) | PASS | 0 → 0 | 13 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v35` nâng cấp lên `v36` kèm backup nguyên byte `.v35-backup.bin` (`upgrade35`). Tổng **29 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong 0.42 · Redstone Automation (`src/automation.rs`)

- **Redstone Repeater (`REDSTONE-003`, block `135/136` / item `248`):** Khuếch đại có hướng tín hiệu yếu (`power 1` ở ô dây thứ 15) về lại mức đầy **`15`** qua mạch dài vô hạn; bấm **B** đổi độ trễ theo vòng **`1T → 2T → 3T → 4T`** (`0.1s..0.4s`).
- **Stone Button (`REDSTONE-006`, block `137/138` / item `249`):** Bấm **B** phát xung Redstone **1.0 giây (20 tick)** rồi tự nhả.
- **Cửa điều khiển bằng Redstone (`objects.rs` `kind == 19`):** Cửa đặt cạnh mạch Redstone tự mở khi có điện và tự đóng khi mất điện (cửa làng không có Redstone không bị ảnh hưởng).
- **Piston & Sticky Piston (`REDSTONE-010`, `REDSTONE-011`, block `139..=143` / items `250`, `251`):**
  - Đẩy tối đa **12 khối** theo hướng đặt (`+X/-X/+Z/-Z/+Y/-Y`), tự chặn các khối bất di dịch (`Obsidian`, `Chest`, `Furnace`, `Anvil`, `Enchant Table`, `Hopper`, cổng chiều không gian...).
  - `Sticky Piston` tự kéo khối liền kề quay lại khi ngắt tín hiệu.
- **Hopper 5 ô (`REDSTONE-015`, block `144` / item `252`):** Hình phễu 3D; tự hút vật phẩm rơi trên đỉnh, kéo 1 vật phẩm mỗi `0.4s` (`2.5 item/s`) từ `Chest` hoặc ô thành phẩm `Furnace` phía trên, đẩy xuống `Chest` / `Furnace` (tự phân loại nguyên liệu/nhiên liệu) / `Hopper` phía dưới; tự **khóa hoàn toàn** khi nhận tín hiệu Redstone. Bấm **B** để nạp/rút nhanh.
- **Daylight / Night Sensor (`REDSTONE-008`, block `145` / item `253`):** Tự phát điện ban ngày; bấm **B** đảo sang **Night Sensor** tự bật Đèn Redstone khi trời tối.
- **Lập lịch 20Hz tất định & Save `v36` (`REDSTONE-029`, `SAVE-003`):** Lưu toàn bộ trạng thái automation và 5 ô Hopper trong bản ghi `BRKAUT01` (tối đa 256 nút) với tự sao lưu nguyên byte `.v35-backup.bin`.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.42.0-ALPHA.zip`
- ZIP SHA-256: `ec8d5f72f4b7c709cd7bb4c26a6f9140655b06ee4a825085a1062685b8467685`
- ELF SHA-256: `361dca15ab68808c82f99305c311a80514eb3c11e14d3d5744899c329ca32a50`
- Audit đầy đủ: `reports/v042-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.42-test.html`
