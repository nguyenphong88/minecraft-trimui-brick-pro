# BrickRust 0.38 · Forge

Bản thử nghiệm native Linux ARM64. Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh`. Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.38 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ forge 0.38) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava) | PASS | 0 → 0 | 8 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v31` nâng cấp lên `v32` kèm backup nguyên byte `.v31-backup.bin` (`upgrade31`). Tổng **24 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong 0.38 · Forge

- **Đe rèn (`brickrust:anvil`, block 122 / item 231, CRAFT-016):**
  - Chế tạo trong Survival trên Workbench bằng **3 Iron Block + 4 Iron Ingot**; đào lại bằng cúp bất kỳ; dựng khối 3D ba tầng có texture riêng.
  - Bấm **B** vào Đe rèn mở giao diện `ANVIL`: (1) sửa công cụ/giáp đang cầm về đầy độ bền (`2 XP + 1 nguyên liệu`), (2) ghép hai món đồ cũ cùng loại (`+12% độ bền`, `2 XP`), (3) mở bàn phím đặt tên sinh vật gần đó.
- **Đặt tên thú cưng trong Survival (`Name Tag` 229):**
  - Chế tạo trong Survival bằng **1 Iron Ingot + 1 Paper + 1 String** trên Workbench.
  - Cầm Name Tag bấm **B** vào sinh vật khi có Đe rèn trong bán kính 6 ô (hoặc mở từ menu Đe rèn), tiêu hao `1 Name Tag + 1 XP` nguyên tử (hỗ trợ cả `jeb_` đổi màu lông cừu). Creative vẫn đặt tên miễn phí.
- **Xô Lava (`brickrust:lava_bucket`, item 230) & Phản ứng Nước–Lava (FLUID-014/015/016, CRAFT-011/026):**
  - Xô rỗng múc được Lava (`121`); đổ Lava vào nước tĩnh tạo **Stone**, vào nước chảy tạo **Cobblestone**; nước chạm nguồn Lava tạo **Obsidian** (giúp tạo cổng Nether hoàn toàn trong Survival).
  - Xô Lava làm nhiên liệu lò nung cháy **20.000 tick** (100 món) và trả lại **Xô rỗng** ngay trong ô nhiên liệu; nung lò cộng XP vào `Gear.xp` và giữ nguyên qua save `v32`.
  - Đứng trong Lava gây sát thương ở **mọi chiều không gian** (có tính giáp bảo vệ).
- **Chiều sâu chiến đấu (COMBAT-003/004):**
  - Đánh chí mạng (**Critical Hit 1.5× sát thương**) khi đang rơi xuống (`vy < -0.5`, không chạm đất/bay/dưới nước).
  - Đẩy lùi (**Knockback**) có kiểm tra va chạm cho cả cận chiến và mũi tên, không xuyên tường/biên map.
- **Lưu trữ `v32` (SAVE-003):** Tự động tạo bản sao nguyên byte `.v31-backup.bin` trước khi ghi đè save `v31`; hỗ trợ khôi phục journal `v31` qua `delta.rs`.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.38.0-ALPHA.zip`
- ZIP SHA-256: `b09e647c6167ab255ffdc683486bd7ff949a35731bcb8e6f2e1926fd3d6a3f49`
- ELF SHA-256: `fc02eb52f8741113d79cd174e5b63c089d77fe29ece691076f81d4a0f6db4185`
- Audit đầy đủ: `reports/v038-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.38-test.html`
