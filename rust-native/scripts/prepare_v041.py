"""Stage package-v041 (with updated BrickRust 0.41 config.json!) and generate all 13 v0.41 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, json, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

pkg40 = R / "package-v040"
pkg41 = R / "package-v041"
app41 = pkg41 / "Apps" / "BrickRust"
if pkg41.exists():
    shutil.rmtree(pkg41)
shutil.copytree(pkg40 / "Apps" / "BrickRust", app41)
shutil.copy2(R / "build" / "brickrust", app41 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app41 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg40 / "Snow-Stag.brmod", pkg41 / "Snow-Stag.brmod")

# Fix Stock OS Apps menu label & description so it displays "BrickRust 0.41" (no more stale 0.37!)
cfg = {
    "package": "local.brickrust.voxel.alpha",
    "label": "BrickRust 0.41",
    "icontop": "icon.png",
    "icon": "",
    "launch": "launch.sh",
    "description": "Redstone, Alchemy, Enchanting, Anvil, Rainbow Wool & Bedrock animations. Native ARM64.",
}
(app41 / "config.json").write_bytes((json.dumps(cfg, indent=2) + "\n").encode("utf-8"))

launch = (app41 / "launch.sh").read_text(encoding="utf-8").replace("0.40.0 ALPHA", "0.41.0 ALPHA")
(app41 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.41.0 ALPHA - Polish & Motion (Sua label App 0.41, Icon day du, Long cuu 7 mau & Animation Bedrock)

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.41 nang dinh dang save len v35 (ho tro khoi Rainbow Wool 134 / item 247) va tu dong
   sao luu nguyen byte .v34-backup.bin (hoac .v31-.v33-backup.bin) truoc khi ghi de save cu.

2. DIEM MOI & SUA LOI TRONG 0.41
   [A] SUA VERSION APP TREN MENU STOCK OS:
       - Apps/BrickRust/config.json da cap nhat dung label "BrickRust 0.41" thay vi 0.37 cu.
   [B] KHOI LONG CUU 7 MAU TU JEB_ (RAINBOW WOOL):
       - Xen long (Farm Shears) hoac ha guc cuu dat ten "jeb_" se roi Long Cuu 7 Mau (RAINBOW WOOL).
       - Dat ra the gioi thanh khoi 3D Long Cuu 7 Mau chuyen mau dong lien tuc dong bo voi cuu jeb_,
         dong thoi co san trong Creative Catalog.
   [C] RA SOAT & VE LAI TOAN BO 59+ ICON VAT PHAM & KHOI BI SAI / THIEU:
       - 12 vat pham co ban (Than, Que, Duoc, Long cuu trang, Thit song, Xo rong, Xo nuoc,
         Thuoc sung, Xuong, Mui ten, Thoi sat, Quang sat) khong con la o vuong xam/xanh.
       - 31 vat pham & 14 khoi mo rong (Bookshelf co sach nhieu mau, Kinh trong suot, Gach da,
         Obsidian anh tim, Banh mi, Ca rot, Dua hau, Kim cuong, Thoi vang, Bot xuong, Long vu...).
       - Cam tren tay (1st-person) & vat pham roi cua Anvil, Enchant Table, Redstone Lamp, TNT,
         End Frame va Rainbow Wool hien thi dung dang khoi 3D.
   [D] ANIMATION PHONG CACH MINECRAFT BEDROCK:
       - Enchanting Table: Cuon sach 3D bay lo lung, tu xoay theo nguoi choi, mo bia & lat trang khi
         tien gan, kem hat ky tu phat sang bay tu vong Bookshelf xung quanh vao cuon sach.
       - Hieu ung anh tim lap lanh (Enchantment Glint) tren Hotbar & vu khi/cong cu cam tren tay.
       - Dong bo animation dong cho Nuoc, Dung nham (Lava), Cong Nether/End/Sift, khoi Rainbow Wool,
         ngon lua/khoi Duoc & Redstone Torch, tia lua Redstone Dust/Lava, bot khi Brewing Stand
         va nhun tay 1st-person khi di chuyen.

3. GIOI HAN HIEN TAI
   - May that TG4040 cho ban 0.41: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg41 / "HUONG-DAN-0.41.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v040_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v040", "v041")
        .replace("0.40.0", "0.41.0")
        .replace("package-v040", "package-v041")
    )
    if name == "gates":
        dst = dst.replace(
            "'redstone':'V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS' in s,",
            "'art_pack':'V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS' in s,'redstone':'V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS' in s,",
        )
    (S / f"test_v041_{name}.py").write_text(dst, encoding="utf-8")

seed_v34 = R / "private/bedrock-v040/upgrade33-arm64/v34-seed-world.bin"
if not seed_v34.exists():
    slog = (R / "private/bedrock-v040/upgrade33-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v34 save in v040 upgrade33 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (34).to_bytes(4, "little"), f"Expected save v34, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v34.write_bytes(raw)
    print(f"Extracted real v34 seed world ({len(raw)} bytes) -> {seed_v34}")

up33 = (S / "test_v040_upgrade33.py").read_text(encoding="utf-8")
up34 = (
    up33.replace("v040", "v041")
    .replace("upgrade33", "upgrade34")
    .replace("package-v040", "package-v041")
    .replace("v33-backup", "v34-backup")
    .replace("(33).to_bytes(4,'little')", "(34).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v039/upgrade32-arm64/v33-seed-world.bin'",
        "R/'private/bedrock-v040/upgrade33-arm64/v34-seed-world.bin'",
    )
    .replace("from v040_save import parse", "from v041_save import parse")
)
(S / "test_v041_upgrade34.py").write_text(up34, encoding="utf-8")

runner = (S / "run_v040.py").read_text(encoding="utf-8").replace("v040", "v041").replace("upgrade33", "upgrade34")
(S / "run_v041.py").write_text(runner, encoding="utf-8")
print("Staged package-v041 (config.json -> BrickRust 0.41) and generated all 13 v0.41 ARM64 test scripts.")
