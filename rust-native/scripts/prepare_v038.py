"""Stage package-v038 and generate v0.38 ARM64 QEMU test scripts from v0.37 templates."""
from pathlib import Path
import shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

# 1. Stage package-v038 cleanly from package-v037 (preserving immutable v037)
pkg37 = R / "package-v037"
pkg38 = R / "package-v038"
app38 = pkg38 / "Apps" / "BrickRust"
if pkg38.exists():
    shutil.rmtree(pkg38)
shutil.copytree(pkg37 / "Apps" / "BrickRust", app38)
shutil.copy2(R / "build" / "brickrust", app38 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app38 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg37 / "Snow-Stag.brmod", pkg38 / "Snow-Stag.brmod")

# Update launch.sh version banner (keep LF line endings!)
launch = (app38 / "launch.sh").read_text(encoding="utf-8").replace("0.37.0 ALPHA", "0.38.0 ALPHA")
(app38 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

# Write HUONG-DAN-0.38.txt
guide_txt = """BrickRust 0.38.0 ALPHA - Huong dan cap nhat va thu nghiem (Trimui Brick Pro TG4040)

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.38 nang dinh dang save len v32 va tu dong tao ban sao .v31-backup.bin nguyen byte
   khi mo va luu lai the gioi v31 cu.

2. DIEM MOI TRONG 0.38.0 ALPHA
   - Anvil (De ren - block 122, che tao bang 3 Iron Block + 4 Iron Ingot tai Workbench):
     * Bam B vao De ren de mo giao dien ANVIL: sua trang bi/cong cu day do ben (2 XP + 1 nguyen lieu),
       ghep hai mon do cu cung loai (+12% do ben, 2 XP), hoac dat ten thu cung gan do.
   - Dat ten thu cung trong Survival (Name Tag che tao bang Iron Ingot + Paper + String):
     * Cam Name Tag bam B vao thu cung khi co De ren trong pham vi 6 o (ton 1 Name Tag + 1 XP),
       ho tro ca jeb_ cho cuu doi mau long. Creative van mien phi.
   - Xo Lava (Lava Bucket) & Phan ung Nuoc - Lava:
     * Xo rong muc duoc Lava; do Lava vao Nuoc tinh -> Stone, vao Nuoc chay -> Cobblestone;
       Nuoc cham nguon Lava -> Obsidian (giup tao cong Nether trong Survival).
     * Xo Lava dung lam nhien lieu Lo nung (20.000 tick = 100 mon) va tra lai Xo rong.
     * Dung trong Lava gay sat thuong o moi chieu khong gian (co tinh giam thuong tu giap).
   - Chien dau: Danh chi mang (Critical Hit 1.5x sat thuong khi dang roi xuong) va day lui (Knockback).

3. GIOI HAN HIEN TAI
   - May that TG4040: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg38 / "HUONG-DAN-0.38.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

# 2. Generate v0.38 test scripts from v0.37 scripts
groups = [
    "slice",
    "launcher",
    "async_save",
    "modules",
    "realms",
    "save_mainloop",
    "gear",
    "lobby",
    "crossroads",
    "gates",
    "gateview",
    "personal",
]

for name in groups:
    src = (S / f"test_v037_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v037", "v038")
        .replace("0.37.0", "0.38.0")
        .replace("package-v037", "package-v038")
    )
    if name == "gates":
        dst = dst.replace(
            "'pets':'V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS' in s,",
            "'forge':'V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS' in s,'pets':'V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'rainbow': '--no-help --fixture-pets rainbow --fixture-v015-freeze-actors --frames 1'}",
            "'rainbow': '--no-help --fixture-pets rainbow --fixture-v015-freeze-actors --frames 1', 'anvil': '--no-help --fixture-forge anvil --fixture-v015-freeze-actors --frames 1', 'lava': '--no-help --fixture-forge lava --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==6", "len(set(images.values()))==8")
    (S / f"test_v038_{name}.py").write_text(dst, encoding="utf-8")

# 3. Generate test_v038_upgrade31.py (verifies upgrading a real v31 save to v32 with byte-exact .v31-backup.bin)
up30 = (S / "test_v037_upgrade30.py").read_text(encoding="utf-8")
up31 = (
    up30.replace("v037", "v038")
    .replace("upgrade30", "upgrade31")
    .replace("package-v037", "package-v038")
    .replace("v30-backup", "v31-backup")
    .replace("(30).to_bytes(4,'little')", "(31).to_bytes(4,'little')")
    .replace(
        "R/'private/sd-v036-before-037-20261221-001546/data/world-1-crossroads.bin'",
        "R/'private/bedrock-v037/upgrade30-arm64/v31-seed-world.bin'",
    )
    .replace("from v038_save import parse", "from v037_save import parse")
)
# Ensure a real v31 seed world exists by extracting from v037 upgrade30 serial.log if not already saved
seed_v31 = R / "private/bedrock-v037/upgrade30-arm64/v31-seed-world.bin"
if not seed_v31.exists():
    import base64, gzip, re
    slog = (R / "private/bedrock-v037/upgrade30-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v31 save in v037 upgrade30 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (31).to_bytes(4, "little"), f"Expected save v31, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v31.write_bytes(raw)
    print(f"Extracted real v31 seed world ({len(raw)} bytes) -> {seed_v31}")

(S / "test_v038_upgrade31.py").write_text(up31, encoding="utf-8")

# 4. Generate run_v038.py
runner = (S / "run_v037.py").read_text(encoding="utf-8").replace("v037", "v038")
(S / "run_v038.py").write_text(runner, encoding="utf-8")
print("Staged package-v038 and generated all 13 v0.38 ARM64 test scripts.")
