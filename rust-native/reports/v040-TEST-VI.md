# BrickRust 0.40 · Redstone & Alchemy (Gói tổng hợp 0.38 + 0.39 + 0.40)

Bản thử nghiệm native Linux ARM64. Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh`. Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.40 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ forge 0.38 + enchant 0.39 + redstone & alchemy 0.40) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, enchant_menu, redstone, brew) | PASS | 0 → 0 | 12 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v33` nâng cấp lên `v34` kèm backup nguyên byte `.v33-backup.bin` (`upgrade33`). Tổng **28 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong bản lớn 0.40 (tổng hợp 0.38 + 0.39 + 0.40)

### 1. Mạch Redstone & TNT (mới ở 0.40)
- **Bộ giải tín hiệu 15 mức (`0..=15`, `REDSTONE-001`, `REDSTONE-002`):** Truyền tín hiệu qua `Redstone Dust` (block `124/125`, item `233`), suy giảm 1 mỗi khối tối đa 15 ô; nguồn cấp điện gồm `Redstone Torch` (block `126`, item `234`), `Lever` (block `127/128`, item `235` — bấm **B** để bật/tắt), và `Pressure Plate` (block `129`, item `236` — tự kích hoạt khi người chơi hoặc mob đứng lên).
- **Đèn Redstone & TNT phản ứng dây chuyền (`REDSTONE-005..007`, `REDSTONE-016`, `REDSTONE-023`):**
  - `Redstone Lamp` (block `130/131`, item `237`) phát sáng thực sự khi có điện và tắt khi ngắt nguồn.
  - `TNT` (block `132`, item `238`) kích nổ bằng tín hiệu Redstone hoặc `Flint & Steel` (bấm **B**), phá hủy khối xung quanh và kích nổ dây chuyền tối đa **16 khối TNT** trong bán kính 3 ô.

### 2. Giàn Pha Thuốc & Hiệu Ứng Trạng Thái (mới ở 0.40)
- **Brewing Stand (`brickrust:brewing_stand`, block `133` / item `239`, `CRAFT-020`):** Chế tạo từ **3 Cobblestone + 1 Sun Shard**. Bấm **B** vào Giàn Pha Thuốc mở giao diện `BREWING STAND` để pha 4 loại thuốc bằng **Glass Bottle (84)** + nguyên liệu:
  - `Swiftness Potion` (`243`, Carrot): **90 giây** tăng tốc di chuyển **`1.45×`**.
  - `Regeneration Potion` (`244`, Melon Slice): **45 giây** hồi `+1 HP` mỗi `2.5s`.
  - `Fire Resistance Potion` (`245`, Sun Shard): **120 giây** miễn sát thương dung nham (Lava).
  - `Strength Potion` (`246`, Gunpowder): **90 giây** cộng `+3` sát thương cận chiến.
- **Uống thuốc & HUD Hiệu Ứng (`COMBAT-014`, `COMBAT-015`, `PLAYER-035`):** Cầm thuốc trên Hotbar bấm **B** để uống, tự hoàn lại vỏ chai thủy tinh rỗng (`84`), hiển thị đồng hồ đếm ngược màu trực quan trên HUD (`SPD / REG / FIR / STR`) và lưu bền vững qua `BRKEFX01` trong save **`v34`** (`SAVE-003`).

### 3. Toàn bộ tính năng 0.38 · Forge & 0.39 · Enchant đi kèm trong cùng bản ZIP
- **0.38 · Forge:** Đe rèn `Anvil` (block `122` — sửa công cụ/giáp tốn XP + vật liệu), `Lava Bucket` (`230` — múc/đổ dung nham, phản ứng Nước + Dung nham tạo `Obsidian`/`Stone`/`Cobblestone`, nhiên liệu lò 20.000 tick trả lại xô rỗng), Đòn Chí Mạng (`1.5×` khi đang rơi) & Đẩy Lùi (`Knockback`), `Name Tag` chế tạo được trong Survival.
- **0.39 · Enchant:** Bàn phù phép `Enchanting Table` (block `123`), vòng 5×5 `Bookshelf` (tối đa 15 kệ), 4 phù phép `SHARPNESS` / `EFFICIENCY` / `PROTECTION` / `UNBREAKING` I–III, Gỡ phù phép hoàn XP, tooltip màu tím trên Hotbar/Inventory/Enchant Table, lưu `BRKENC01` (42 ô).

## Hướng dẫn test nhanh trên máy Trimui Brick Pro TG4040

1. Giải nén `BrickRust-TG4040-0.40.0-ALPHA.zip` vào thư mục gốc thẻ SD (`/mnt/SDCARD/Apps/BrickRust/`). Nếu có gói đồ họa/skin cá nhân thì giữ nguyên ở thư mục sidecar riêng.
2. Mở **Apps → BrickRust**, kiểm tra màn hình chính hiển thị `BRICKRUST` và dòng `0.40 / REDSTONE`.
3. Vào thế giới Survival hiện có (save v32/v33 sẽ tự sao lưu nguyên byte `.v33-backup.bin` trước khi nâng cấp lên `v34`) hoặc tạo thế giới mới:
   - Thử **0.38:** Chế tạo `Anvil` sửa đồ; dùng `Lava Bucket` đổ gần nước tạo `Obsidian`; nhảy rồi đánh mob kiểm tra đòn chí mạng `CRIT` + đẩy lùi.
   - Thử **0.39:** Đặt `Enchanting Table` xung quanh vòng `Bookshelf` (cách 2 ô), bấm **B** phù phép kiếm/cúp/giáp và kiểm tra tooltip tím + Gỡ phù phép hoàn XP.
   - Thử **0.40 Redstone:** Chế tạo `Redstone Dust`, `Lever`, `Redstone Lamp`, `Pressure Plate`, `TNT`; nối dây bật cần gạt kiểm tra đèn sáng và thử kích nổ chuỗi TNT bằng điện hoặc `Flint & Steel`.
   - Thử **0.40 Alchemy:** Chế tạo `Brewing Stand`, pha 4 bình thuốc, cầm trên Hotbar bấm **B** uống thử, kiểm tra thanh hiệu ứng `SPD / REG / FIR / STR` trên góc phải HUD, chạy nhanh hơn / bơi qua dung nham không mất máu / đánh mạnh hơn, rồi lưu và mở lại thế giới để kiểm tra đồng hồ hiệu ứng vẫn còn nguyên.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.40.0-ALPHA.zip` (2,736,391 bytes)
- ZIP SHA-256: `cd4a62955280c5cd8b001f60bef8b3238dc403ce7f266e38569f69e324f209f9`
- ELF SHA-256: `dec27e755d9b36fa34c88cdd7356b6562c3dc95a126a81696315a4b8ee49c33c`
- Audit đầy đủ: `reports/v040-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.40-test.html`
