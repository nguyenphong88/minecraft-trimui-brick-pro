# BrickRust 0.41 · Polish & Motion

Bản thử nghiệm native Linux ARM64 phản hồi trực tiếp theo kết quả test máy thật từ bản `0.40`. Máy đích Trimui Brick Pro TG4040, firmware tham chiếu Stock v1.1.1-20260717, actual firmware NOT TESTED. Khởi chạy từ Apps qua `/mnt/SDCARD/Apps/BrickRust/launch.sh`. Windows 11 26300.10251. Môi trường kiểm tra gồm QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio. QEMU chỉ dùng khi kiểm thử trên PC.

**Máy thật 0.41 — NOT TESTED.** Chưa xác nhận FPS thật, loa/âm thanh, tay cầm vật lý, tốc độ ghi thẻ SD hay GPU PowerVR cho bản `0.41`. Không ghi vào thẻ SD trong lượt build này (`sd_writes: false`). Đồ họa và skin cá nhân không nằm trong ZIP.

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
| gates (+ forge 0.38 + enchant 0.39 + redstone/alchemy 0.40 + art_pack 0.41) | PASS | 0 → 0 | 0 |
| gateview (+ anvil, lava, enchant, enchant_menu, redstone, brew) | PASS | 0 → 0 | 12 |

Hai lượt bổ sung trên cùng ELF kiểm tra 6 ảnh với gói đồ họa cá nhân (`personal`, gồm `rainbow.png` hiển thị cừu `jeb_` cùng khối Rainbow Wool) và 2 ảnh mở bản sao save `v34` nâng cấp lên `v35` kèm backup nguyên byte `.v34-backup.bin` (`upgrade34`). Tổng **28 ảnh chụp** đã kiểm SHA-256.

## Các lỗi đã sửa & tính năng mới trong 0.41 · Polish & Motion

1. **Sửa hiển thị phiên bản App trên Stock OS (`0.37` → `0.41`):**
   - Cập nhật `Apps/BrickRust/config.json` thành `"label": "BrickRust 0.41"` và kiểm tra tự động trong script đóng gói để không bị sót nhãn phiên bản cũ.
2. **Khối Lông Cừu 7 Màu từ `jeb_` (`brickrust:rainbow_wool`, block `134` / item `247`):**
   - Dùng `Farm Shears` (`196`) xén lông hoặc hạ gục cừu mang thẻ tên `jeb_` sẽ rơi **Lông Cừu 7 Màu (`RAINBOW WOOL`)** thay vì lông trắng thường; đồng thời có sẵn trong Creative Catalog.
   - Đặt ra thế giới thành khối 3D dệt len chuyển màu 7 sắc động liên tục đồng bộ với cừu `jeb_`, lưu bền vững trong save **`v35`**.
3. **Rà soát & vẽ mới toàn bộ 59+ icon vật phẩm và khối bị sai / thiếu (`src/art_pack.rs`):**
   - **12 vật phẩm/quặng cơ bản:** Than (`14`), Que (`15`), Đuốc (`20`), Lông cừu trắng (`29`), Thịt sống (`30`), Xô rỗng (`32`), Xô nước (`33`), Thuốc súng (`34`), Xương (`35`), Mũi tên (`36`), Thỏi sắt (`37`), Quặng sắt (`44`) — không còn ô vuông xám/xanh hay cắt nhầm skin mob.
   - **14 khối mở rộng (`47..=60`):** `Bookshelf` có gáy sách đủ màu + mặt ván sồi, `Glass` trong suốt có viền xanh và vệt lóe chéo, `Obsidian` đen tím có vân tinh thể, `Stone Bricks`, `Iron/Gold/Coal Block`, `Smithing/Fletching/Loom`, `Red/Blue Wool`, `Farmland`.
   - **31 vật phẩm mở rộng & thực phẩm (`64..=99`):** Giấy, Sách, Bánh mì, Dây, Da, Đá lửa, Đất sét, Gạch, Thịt bò/heo/gà/cừu sống & chín, Cà rốt, Khoai tây sống/nướng, Củ dền, Hạt bí/lúa mì, Lát dưa hấu, 4 màu nhuộm, Mảnh sắt, Bột xương, Than gỗ, Thịt thối, Lông vũ.
   - **Khối 3D cầm trên tay & vật phẩm rơi:** `Anvil`, `Enchant Table`, `Redstone Lamp`, `TNT`, `End Frame`, `Rainbow Wool` hiển thị dạng khối 3D thay vì hình phẳng 2D.
4. **Hoạt ảnh phong cách Minecraft Bedrock:**
   - **Enchanting Table:** Sách 3D bay lơ lửng, tự xoay theo góc người chơi khi đến gần (`< 8` ô), mở bìa & lật trang (`< 5` ô), kèm dòng hạt ký tự tím/lam phát sáng bay hình vòng cung từ vòng `Bookshelf` vào cuốn sách.
   - **Ánh tím phù phép (Enchantment Glint):** Vật phẩm đã phù phép lấp lánh ánh tím động trên **Hotbar** và khi cầm trên tay góc nhìn thứ nhất.
   - **Hoạt ảnh vật liệu & hạt 3D:** Cập nhật động cho Nước, Dung nham (Lava), Cổng Nether/End/Sift, khối Rainbow Wool; ngọn lửa & khói Đuốc, tia lửa Đuốc Redstone / bụi Redstone đang có điện / bề mặt Lava, bọt hơi đa sắc bay lên từ Giàn Pha Thuốc (`Brewing Stand`), và nhún tay hình số 8 khi di chuyển.

## Tệp kiểm chứng

- ZIP: `outputs/BrickRust-TG4040-0.41.0-ALPHA.zip`
- ZIP SHA-256: `5c97be8c8dc972499dc7a73e9f50d612524b8928fdc88bd8fc34050205bee3fd`
- ELF SHA-256: `a467d23513a6e031d8317a4f73bbf6099755870c5bcb179dda40836ef8355157`
- Audit đầy đủ: `reports/v041-final-audit.json`
- Trang xem thử & hướng dẫn: `outputs/BrickRust-0.41-test.html`
