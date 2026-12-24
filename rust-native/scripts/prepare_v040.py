"""Stage package-v040 and generate all 13 v0.40 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

pkg39 = R / "package-v039"
pkg40 = R / "package-v040"
app40 = pkg40 / "Apps" / "BrickRust"
if pkg40.exists():
    shutil.rmtree(pkg40)
shutil.copytree(pkg39 / "Apps" / "BrickRust", app40)
shutil.copy2(R / "build" / "brickrust", app40 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app40 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg39 / "Snow-Stag.brmod", pkg40 / "Snow-Stag.brmod")

launch = (app40 / "launch.sh").read_text(encoding="utf-8").replace("0.39.0 ALPHA", "0.40.0 ALPHA")
(app40 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.40.0 ALPHA - Ban tong hop lon (Redstone, Alchemy, Enchant & Forge) cho Trimui Brick Pro TG4040

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.40 nang dinh dang save len v34 (luu ca BRKENC01 phu phep va BRKEFX01 hieu ung thuoc)
   va tu dong tao ban sao .v33-backup.bin (hoac .v31/.v32-backup.bin) nguyen byte khi mo save cu.

2. TOAN BO DIEM MOI DE TEST 1 THE TU 0.37 -> 0.40
   [A] REDSTONE & TNT (0.40):
       - Che tao Redstone Dust (Glowstone + Red Dye), Redstone Torch, Lever, Pressure Plate,
         Redstone Lamp va TNT (4 Sand + 5 Gunpowder).
       - Truyen tin hieu Redstone 15->1 qua day noi (ke ca bac len/xuong 1 o); gat Lever (B)
         hoac giam len Pressure Plate de bat Den Redstone (phat sang ban dem) va kich no TNT.
       - TNT kich hoat bang Redstone hoac Flint & Steel tao phan ung no day chuyen toi da 16 khoi.
   [B] PHA THUOC & HIEU UNG TRANG THAI (0.40):
       - Che tao Brewing Stand (3 Cobble + 1 Sun Shard); bam B mo giao dien pha 4 loai thuoc
         (Glass Bottle + Carrot/Melon/Sun Shard/Gunpowder):
         * Swiftness (90s, +45% toc do chay)
         * Regeneration (45s, hoi +1 HP moi 2.5s)
         * Fire Resistance (120s, mien sat thuong Lava hoan toan)
         * Strength (90s, +3 sat thuong can chien)
       - Cam thuoc bam B de uong (tra lai chai rong), xem thanh hieu ung goc phai man hinh.
   [C] BAN PHU PHEP & KE SACH (0.39):
       - Enchanting Table (4 Obsidian + 2 Diamond + 1 Book) + vong 15 Bookshelf 5x5 mo Bac I/II/III.
       - Sharpness / Efficiency / Protection / Unbreaking I-III, go phu phep hoan XP va tooltip mau tim.
   [D] DE REN, XO LAVA, CHI MANG & SURVIVAL NAME TAG (0.38):
       - Anvil (3 Iron Block + 4 Iron Ingot): sua day do ben, ghep +12%, dat ten thu cung trong Survival.
       - Xo Lava muc/do, Nuoc + Lava -> Obsidian/Stone/Cobblestone, nhien lieu lo nung 20.000 tick tra xo rong.
       - Danh chi mang (1.5x khi dang roi xuong) va day lui (Knockback).

3. GIOI HAN HIEN TAI
   - May that TG4040: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg40 / "HUONG-DAN-0.40.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v039_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v039", "v040")
        .replace("0.39.0", "0.40.0")
        .replace("package-v039", "package-v040")
    )
    if name == "gates":
        dst = dst.replace(
            "'enchant':'V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS' in s,",
            "'redstone':'V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS' in s,'alchemy':'V040_BREWING_STAND_4POTIONS_SPEED_REGEN_FIRERES_STRENGTH_SAVE34_PASS' in s,'enchant':'V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'enchant_menu': '--no-help --fixture-enchant menu --fixture-v015-freeze-actors --frames 1'}",
            "'enchant_menu': '--no-help --fixture-enchant menu --fixture-v015-freeze-actors --frames 1', 'redstone': '--no-help --fixture-redstone circuit --fixture-v015-freeze-actors --frames 1', 'brew': '--no-help --fixture-redstone brew --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==10", "len(set(images.values()))==12")
    (S / f"test_v040_{name}.py").write_text(dst, encoding="utf-8")

seed_v33 = R / "private/bedrock-v039/upgrade32-arm64/v33-seed-world.bin"
if not seed_v33.exists():
    slog = (R / "private/bedrock-v039/upgrade32-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v33 save in v039 upgrade32 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (33).to_bytes(4, "little"), f"Expected save v33, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v33.write_bytes(raw)
    print(f"Extracted real v33 seed world ({len(raw)} bytes) -> {seed_v33}")

up32 = (S / "test_v039_upgrade32.py").read_text(encoding="utf-8")
up33 = (
    up32.replace("v039", "v040")
    .replace("upgrade32", "upgrade33")
    .replace("package-v039", "package-v040")
    .replace("v32-backup", "v33-backup")
    .replace("(32).to_bytes(4,'little')", "(33).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v038/upgrade31-arm64/v32-seed-world.bin'",
        "R/'private/bedrock-v039/upgrade32-arm64/v33-seed-world.bin'",
    )
    .replace("from v039_save import parse", "from v040_save import parse")
)
(S / "test_v040_upgrade33.py").write_text(up33, encoding="utf-8")

runner = (S / "run_v039.py").read_text(encoding="utf-8").replace("v039", "v040")
(S / "run_v040.py").write_text(runner, encoding="utf-8")
print("Staged package-v040 and generated all 13 v0.40 ARM64 test scripts.")
