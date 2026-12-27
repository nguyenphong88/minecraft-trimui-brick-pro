"""Stage package-v042 (BrickRust 0.42 config.json) and generate all 13 v0.42 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, json, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

pkg41 = R / "package-v041"
pkg42 = R / "package-v042"
app42 = pkg42 / "Apps" / "BrickRust"
if pkg42.exists():
    shutil.rmtree(pkg42)
shutil.copytree(pkg41 / "Apps" / "BrickRust", app42)
shutil.copy2(R / "build" / "brickrust", app42 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app42 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg41 / "Snow-Stag.brmod", pkg42 / "Snow-Stag.brmod")

cfg = {
    "package": "local.brickrust.voxel.alpha",
    "label": "BrickRust 0.42",
    "icontop": "icon.png",
    "icon": "",
    "launch": "launch.sh",
    "description": "Redstone Automation: Repeaters, Buttons, Pistons, Sticky Pistons, Hoppers & Sensors. Native ARM64.",
}
(app42 / "config.json").write_bytes((json.dumps(cfg, indent=2) + "\n").encode("utf-8"))

launch = (app42 / "launch.sh").read_text(encoding="utf-8").replace("0.41.0 ALPHA", "0.42.0 ALPHA")
(app42 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.42.0 ALPHA - Redstone Automation (Luot 1 Roadmap M08) cho Trimui Brick Pro TG4040

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.42 nang dinh dang save len v36 (them ban ghi BRKAUT01 cho Repeater/Button/Piston/Hopper/Sensor)
   va tu dong tao ban sao .v35-backup.bin nguyen byte khi mo save cu.

2. TINH NANG MOI TRONG 0.42 - REDSTONE AUTOMATION
   - REDSTONE REPEATER (248): Khuech dai tin hieu yeu (power 1) len muc day 15 qua mach dai > 15 o;
     bam B doi do tre 1T -> 4T (0.1s -> 0.4s).
   - STONE BUTTON (249): Bam B phat xung Redstone 1.0 giay (20 tick) roi tu nha.
   - CUA REDSTONE (Doors): Cua dat canh mach Redstone tu mo khi co dien va tu dong khi mat dien.
   - PISTON (250) & STICKY PISTON (251): Day toi da 12 khoi theo huong dat; ton trong khoi bat di dich
     (Obsidian, Chest, Furnace, Anvil, Enchant Table...); Sticky Piston keo khoi quay lai khi ngat dien.
   - HOPPER (252): Tu hut vat pham roi & rut 1 item moi 0.4s tu Chest/Lo nung phia tren, day xuong
     Chest/Lo nung/Hopper phia duoi; bi KHOA tu dong khi nhan tin hieu Redstone. Bam B de nap/rut nhanh.
   - DAYLIGHT SENSOR (253): Tu phat tin hieu Redstone ban ngay; bam B chuyen sang che do Cam bien Dem
     (Night Sensor) tu dong bat Den Redstone khi troi toi.

3. GIOI HAN HIEN TAI
   - May that TG4040 cho ban 0.42: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg42 / "HUONG-DAN-0.42.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v041_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v041", "v042")
        .replace("0.41.0", "0.42.0")
        .replace("package-v041", "package-v042")
    )
    if name == "gates":
        dst = dst.replace(
            "'art_pack':'V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS' in s,",
            "'automation':'V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS' in s,'art_pack':'V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'brew': '--no-help --fixture-redstone brew --fixture-v015-freeze-actors --frames 1'}",
            "'brew': '--no-help --fixture-redstone brew --fixture-v015-freeze-actors --frames 1', 'automation': '--no-help --fixture-automation --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==12", "len(set(images.values()))==13")
    (S / f"test_v042_{name}.py").write_text(dst, encoding="utf-8")

seed_v35 = R / "private/bedrock-v041/upgrade34-arm64/v35-seed-world.bin"
if not seed_v35.exists():
    slog = (R / "private/bedrock-v041/upgrade34-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v35 save in v041 upgrade34 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (35).to_bytes(4, "little"), f"Expected save v35, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v35.write_bytes(raw)
    print(f"Extracted real v35 seed world ({len(raw)} bytes) -> {seed_v35}")

up34 = (S / "test_v041_upgrade34.py").read_text(encoding="utf-8")
up35 = (
    up34.replace("v041", "v042")
    .replace("upgrade34", "upgrade35")
    .replace("package-v041", "package-v042")
    .replace("v34-backup", "v35-backup")
    .replace("(34).to_bytes(4,'little')", "(35).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v040/upgrade33-arm64/v34-seed-world.bin'",
        "R/'private/bedrock-v041/upgrade34-arm64/v35-seed-world.bin'",
    )
    .replace("from v041_save import parse", "from v042_save import parse")
)
(S / "test_v042_upgrade35.py").write_text(up35, encoding="utf-8")

runner = (S / "run_v041.py").read_text(encoding="utf-8").replace("v041", "v042").replace("upgrade34", "upgrade35")
(S / "run_v042.py").write_text(runner, encoding="utf-8")
print("Staged package-v042 (config.json -> BrickRust 0.42) and generated all 13 v0.42 ARM64 test scripts.")
