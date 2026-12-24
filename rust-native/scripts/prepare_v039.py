"""Stage package-v039 and generate all 13 v0.39 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

# 1. Stage package-v039 cleanly from package-v038 (preserving immutable v038)
pkg38 = R / "package-v038"
pkg39 = R / "package-v039"
app39 = pkg39 / "Apps" / "BrickRust"
if pkg39.exists():
    shutil.rmtree(pkg39)
shutil.copytree(pkg38 / "Apps" / "BrickRust", app39)
shutil.copy2(R / "build" / "brickrust", app39 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app39 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg38 / "Snow-Stag.brmod", pkg39 / "Snow-Stag.brmod")

launch = (app39 / "launch.sh").read_text(encoding="utf-8").replace("0.38.0 ALPHA", "0.39.0 ALPHA")
(app39 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.39.0 ALPHA - Huong dan cap nhat va thu nghiem (Trimui Brick Pro TG4040)

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.39 nang dinh dang save len v33 (bo sung ban ghi BRKENC01 luu phu phep 42 o)
   va tu dong tao ban sao .v32-backup.bin nguyen byte khi mo va luu lai save v32 cu.

2. DIEM MOI TRONG 0.39.0 ALPHA (ENCHANT)
   - Ban phu phep (Enchanting Table - block 123, che tao bang 4 Obsidian + 2 Diamond + 1 Book tai Workbench):
     * Dat Ke sach (Bookshelf, block 50) thanh vong 5x5 cach 2 o (co khe trong o giua, toi da 15 ke)
       de tang suc manh phu phep (Bac I: 0+ ke, Bac II: 5+ ke, Bac III: 12+ ke).
     * Bam B vao Ban phu phep mo giao dien ENCHANT TABLE: chon Bac I/II/III (ton XP + Diamond),
       bam X de gan Unbreaking, hoac chon muc 4 de Go phu phep (Disenchant) hoan lai XP.
   - 4 Loai phu phep co hieu luc thuc te va luu xuyen chieu khong gian:
     * SHARPNESS I-III (Kiem): tang +1/+2/+3 sat thuong can chien.
     * EFFICIENCY I-III (Cup/Riu/Xeng): tang toc do dao 1.3x/1.6x/2.0x.
     * PROTECTION I-III (Giap): cong them diem giap bao ve (truyen theo khi mac/thao giap).
     * UNBREAKING I-III (Cong cu/Giap/Khien/Cung): tiet kiem do ben 25%/40%/55%.
   - Tooltip phu phep: hien thi nhan mau tim tren Hotbar, tui do (Inventory) va menu Ban phu phep.

3. GIOI HAN HIEN TAI
   - May that TG4040: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg39 / "HUONG-DAN-0.39.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

# 2. Generate v0.39 test scripts from v0.38 templates
groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v038_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v038", "v039")
        .replace("0.38.0", "0.39.0")
        .replace("package-v038", "package-v039")
    )
    if name == "gates":
        dst = dst.replace(
            "'forge':'V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS' in s,",
            "'enchant':'V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS' in s,'forge':'V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'lava': '--no-help --fixture-forge lava --fixture-v015-freeze-actors --frames 1'}",
            "'lava': '--no-help --fixture-forge lava --fixture-v015-freeze-actors --frames 1', 'enchant': '--no-help --fixture-enchant table --fixture-v015-freeze-actors --frames 1', 'enchant_menu': '--no-help --fixture-enchant menu --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==8", "len(set(images.values()))==10")
    (S / f"test_v039_{name}.py").write_text(dst, encoding="utf-8")

# 3. Extract a real v32 save from v038 upgrade31 serial.log and generate test_v039_upgrade32.py
seed_v32 = R / "private/bedrock-v038/upgrade31-arm64/v32-seed-world.bin"
if not seed_v32.exists():
    slog = (R / "private/bedrock-v038/upgrade31-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v32 save in v038 upgrade31 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (32).to_bytes(4, "little"), f"Expected save v32, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v32.write_bytes(raw)
    print(f"Extracted real v32 seed world ({len(raw)} bytes) -> {seed_v32}")

up31 = (S / "test_v038_upgrade31.py").read_text(encoding="utf-8")
up32 = (
    up31.replace("v038", "v039")
    .replace("upgrade31", "upgrade32")
    .replace("package-v038", "package-v039")
    .replace("v31-backup", "v32-backup")
    .replace("(31).to_bytes(4,'little')", "(32).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v037/upgrade30-arm64/v31-seed-world.bin'",
        "R/'private/bedrock-v038/upgrade31-arm64/v32-seed-world.bin'",
    )
    .replace("from v038_save import parse", "from v039_save import parse")
)
(S / "test_v039_upgrade32.py").write_text(up32, encoding="utf-8")

runner = (S / "run_v038.py").read_text(encoding="utf-8").replace("v038", "v039")
(S / "run_v039.py").write_text(runner, encoding="utf-8")
print("Staged package-v039 and generated all 13 v0.39 ARM64 test scripts.")
