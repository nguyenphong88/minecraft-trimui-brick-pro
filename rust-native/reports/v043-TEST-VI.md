# BrickRust 0.43 · Environment & Transport (Lượt 2 Roadmap)

Bản thử nghiệm native Linux ARM64 triển khai Lượt 2 theo [BEDROCK-ROADMAP.txt](../planning/BEDROCK-ROADMAP.txt). Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh` (label `BrickRust 0.43`). Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.43 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR cho bản `0.43`. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ 0.38..0.42 + transport 0.43) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, redstone, brew, automation, transport) | PASS | 0 → 0 | 14 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v36` nâng cấp lên `v37` kèm backup nguyên byte `.v36-backup.bin` (`upgrade36`). Tổng **30 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong 0.43 · Environment & Transport (`src/transport_env.rs`)

- **Trọng lực Cát & Sỏi (`BLOCK-013`, Sand `4`, Gravel `151` / item `262`):** Cát và Sỏi không có điểm tựa sẽ tự rơi mượt xuống dưới ở nhịp 10Hz; đào Sỏi có tỷ lệ ~10% rơi Đá lửa (`Flint 70`).
- **Lửa, Cháy lan, Dập tắt & Hiệu ứng Lửa màn hình (`COMBAT-016`, `COMBAT-017`, `AV-031`, Fire `146`):**
  - Dùng `Flint & Steel (222)` châm lửa lên bề mặt rắn hoặc khối dễ cháy; Lửa phát ánh sáng động, có texture lửa động 16 khung hình 3D dạng crossed-quad + tia lửa bay lên.
  - Gây bỏng cho người chơi và mob kèm **hiệu ứng lửa động ở cạnh dưới màn hình** + nhãn `BURNING` (miễn nhiễm khi uống `Fire Resistance` hoặc chạm Nước).
  - Lan sang các khối dễ cháy lân cận (`Wood`, `Leaves`, `Planks`, `Bookshelf`, `Wool`, `Rainbow Wool`, `Hay Bale`) và tự tắt trong Nước hoặc khi trời Mưa.
- **Hệ thống Đường ray & Xe mỏ (`REDSTONE-019..022`, blocks `147..=150`, items `254..=257`):**
  - `Rail (254)` dẫn hướng xe theo đường thẳng và khúc cua 90°.
  - `Powered Rail (255)` tăng tốc xe khi nhận điện Redstone và phanh lại khi mất điện.
  - `Detector Rail (256)` tự phát tín hiệu Redstone mức `15` khi xe mỏ chạy qua (bật Đèn Redstone, Piston, Repeater...).
  - `Minecart (257)` 3D bằng sắt: đặt lên đường ray, bấm **B** để lên/xuống xe hoặc bấm **A** (Nhảy) để xuống xe.
- **Thuyền Gỗ Sồi (`PLAYER-015`, Oak Boat `258`):** Mô hình 3D kèm mái chèo; đặt xuống mặt nước, bấm **B** để lên thuyền và chèo nhanh êm trên nước.
- **Cần câu cá & Cá Tuyết (`FARM-022`, Fishing Rod `259`, Raw Cod `260`, Cooked Cod `261`):**
  - Ném phao câu 3D + dây câu phân đoạn xuống nước bằng **B**; khi cá cắn câu hiện cảnh báo `BITE - PRESS B TO REEL`, bấm **B** giật cần nhận `Raw Cod` (+2 XP, thưởng kho báu mỗi lần câu thứ 4).
  - Nướng `Raw Cod` trong Lò nung thành `Cooked Cod` (`+5 food / 6.0 sat`).
- **Nâng cấp kiến trúc Item ID `u8 → u16` & Save `v37` (`SAVE-003`):** Mở rộng toàn bộ luồng item/công thức/render/tay cầm lên `u16` (hỗ trợ mượt ID `> 255`, sẵn sàng cho các đợt tiếp theo); lưu xe, thuyền, trạng thái bỏng và số cá câu trong bản ghi `BRKTRN01` kèm backup nguyên byte `.v36-backup.bin`.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.43.0-ALPHA.zip`
- ZIP SHA-256: `14ff3085c0a14d6150d90508cc131274b081762b8218a09fbd4b26b80ca8d456`
- ELF SHA-256: `e01eb964a4464a442397aaf3cb15abba655de3cf9e2020e89b7434f652b992c5`
- Audit đầy đủ: `reports/v043-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.43-test.html`
