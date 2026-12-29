# BrickRust 0.44 · Deep Nether & Combat Depth (Lượt 3 Roadmap)

Bản thử nghiệm native Linux ARM64 triển khai Lượt 3 theo [BEDROCK-ROADMAP.txt](../planning/BEDROCK-ROADMAP.txt). Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh` (label `BrickRust 0.44`). Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.44 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR cho bản `0.44`. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ 0.38..0.43 + nether 0.44) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, redstone, brew, automation, transport, nether) | PASS | 0 → 0 | 15 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`) và 2 ảnh mở bản sao save `v37` nâng cấp lên `v38` kèm backup nguyên byte `.v37-backup.bin` (`upgrade37`). Tổng **31 ảnh chụp** đã kiểm SHA-256.

## Điểm mới trong 0.44 · Deep Nether & Combat Depth (`src/nether_combat.rs`)

- **Ancient Debris & Chuỗi Nâng Cấp Netherite (`CRAFT-014`, block `152`, items `263..=267`):**
  - `Ancient Debris (152 / 263)` sinh ở tầng sâu Nether (`y = 2..9`), cần Cuốc Kim Cương trở lên, nung trong Lò thành `Netherite Scrap (264)` và chế tạo `Netherite Ingot (265)` (4 Scrap + 4 Gold).
  - Bấm **B** vào `Smithing Table (47)` khi cầm Kiếm Kim Cương (`122`) hoặc Cuốc Kim Cương (`120`) cùng 1 `Netherite Ingot` để nâng cấp thành **`Netherite Sword (266)`** (`10` sát thương, độ bền `2031`) hoặc **`Netherite Pickaxe (267)`** (`tier 4`, tốc độ `10.0`, độ bền `2031`) — **giữ nguyên toàn bộ phù phép đang có**.
- **Respawn Anchor (`WORLD-025`, block `153`, item `269`):** Bấm **B** bằng `Glowstone (75)` để nạp tới `4/4` năng lượng, đặt điểm hồi sinh trong chiều Nether; kích hoạt ở Overworld/End sẽ phát nổ đúng chuẩn Bedrock.
- **Campfire 4 ô nướng (`CRAFT-029`, block `154`, item `270`):** Lửa trại 3D có ngọn lửa động, cột khói bay lên, phát sáng động và hiển thị 4 miếng thịt/cá đang nướng; bấm **B** đặt thức ăn sống (`Raw Meat`, `Raw Beef`, `Raw Cod`, `Potato`...) nướng chín sau 5 giây (`100 tick`).
- **4 Vũ khí & Trang bị chiến đấu mới:**
  - **Crossbow (`COMBAT-010`, item `268`):** Bấm **B** nạp mũi tên (`CROSSBOW LOADED`, lưu vào save) và bắn đạn phẳng tốc độ cao (`11` sát thương).
  - **Trident (`COMBAT-011`, item `272`):** Cận chiến mạnh (`9` sát thương) kiêm ném tầm xa bằng **B** (`10` sát thương) có hiệu ứng **Loyalty tự bay quay lại tay người chơi**.
  - **Mace (`COMBAT-012`, item `273`):** Chùy nặng; tấn công khi đang rơi từ trên cao gây **Mace Smash** cộng thêm `+3..+24` sát thương theo vận tốc rơi và **triệt tiêu sát thương rơi**.
  - **Totem of Undying (`COMBAT-021`, item `271`):** Để trên thanh hotbar (`0..9`) sẽ tự kích hoạt khi nhận sát thương chí mạng: hồi ngay `8 HP`, ban `Regeneration 5s` + `Fire Resistance 15s` và nháy viền vàng `TOTEM SAVED YOU`.
- **Phù phép & Rơi đồ nâng cao (`COMBAT-025`, `COMBAT-026`, `BLOCK-010`, `BLOCK-011`):**
  - Mở rộng `src/enchant.rs` (`BRKENC01`) thêm **`Looting I–III`** (tăng số lượng vật phẩm mob rơi), **`Silk Touch`** (đào nguyên khối `Stone`, `Grass`, `Coal/Diamond Ore`, `Gravel`) và **`Fortune I–III`** (tăng sản lượng quặng & đảm bảo rơi `Flint` khi đào Sỏi).
  - **Fire-Cooked Drops:** Động vật bị hạ khi đang đứng trong Lửa (`146`) hoặc trên Campfire (`154`) rơi trực tiếp thịt chín.
- **Save `v38` (`BRKNTH01`, `SAVE-003`) & `Recipe.cost` `u16`:** Lưu toàn bộ trạng thái Respawn Anchor, 4 ô nấu Campfire, trạng thái nạp Crossbow và bộ đếm Totem cứu mạng trong bản ghi `BRKNTH01` kèm tự backup nguyên byte `.v37-backup.bin`.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.44.0-ALPHA.zip`
- ZIP SHA-256: `ad9857e2cf783941f004fa935e9feb2097bce290c02fe9f5eb4a7cba0d0f1b4d`
- ELF SHA-256: `e97fc4a0541b732902180153c9cd0316a654a6f8686cecc53c75c140f1683608`
- Audit đầy đủ: `reports/v044-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.44-test.html`
