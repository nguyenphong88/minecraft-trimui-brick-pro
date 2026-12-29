"""Stage package-v043 (BrickRust 0.43 config.json) and generate all 13 v0.43 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, json, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

pkg42 = R / "package-v042"
pkg43 = R / "package-v043"
app43 = pkg43 / "Apps" / "BrickRust"
if pkg43.exists():
    shutil.rmtree(pkg43)
shutil.copytree(pkg42 / "Apps" / "BrickRust", app43)
shutil.copy2(R / "build" / "brickrust", app43 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app43 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg42 / "Snow-Stag.brmod", pkg43 / "Snow-Stag.brmod")

cfg = {
    "package": "local.brickrust.voxel.alpha",
    "label": "BrickRust 0.43",
    "icontop": "icon.png",
    "icon": "",
    "launch": "launch.sh",
    "description": "Environment & Transport: Gravity, Fire, Rails, Minecarts, Boats & Fishing. Native ARM64.",
}
(app43 / "config.json").write_bytes((json.dumps(cfg, indent=2) + "\n").encode("utf-8"))

launch = (app43 / "launch.sh").read_text(encoding="utf-8").replace("0.42.0 ALPHA", "0.43.0 ALPHA")
(app43 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.43.0 ALPHA - Environment & Transport (Luot 2 Roadmap) cho Trimui Brick Pro TG4040

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.43 nang dinh dang save len v37 (them ban ghi BRKTRN01 cho xe/thuyen/cau ca/chay)
   va tu dong tao ban sao .v36-backup.bin nguyen byte khi mo save cu.

2. TINH NANG MOI TRONG 0.43 - ENVIRONMENT & TRANSPORT
   - TRONG LUC CAT & SOI (Sand 4, Gravel 151/262): Cat va Soi khong co diem tua se tu roi xuong;
     dao Soi co ty le ~10% roi Da lua (Flint 70).
   - LUA, CHAY LAN & DAP TAT (Fire 146): Dung Flint & Steel (222) cham lua len be mat; Lua phat sang,
     lan sang khoi de chay (Go, La, Van, Ke sach, Len, Rom), tat trong Nuoc/Mua, gay bong kem hieu ung
     lua o canh duoi man hinh (chong bong bang thuoc Fire Resistance hoac nhay xuong nuoc).
   - DUONG RAY, RAY TANG TOC, RAY CAM BIEN & MINECART (254..257):
     + Rail (254), Powered Rail (255 - tang toc khi co dien Redstone, phanh khi tat), Detector Rail
       (256 - phat tin hieu Redstone 15 khi xe lan qua), Minecart (257 - dat len ray, bam B de len/xuong
       hoac bam A nhay de xuong).
   - THUYEN GO SOI (Oak Boat 258): Dat xuong nuoc, bam B de leo len va cheo nhanh tren mat nuoc.
   - CAN CAU CA & CA TUYET (Fishing Rod 259, Raw Cod 260, Cooked Cod 261):
     + Cam Can cau bam B nem phao 3D xuong nuoc, doi thong bao BITE - PRESS B TO REEL de giat can
       cau Ca Tuyet Song (+2 XP, thuong kho bau moi lan cau thu 4); nuong trong Lo thanh Cooked Cod (+5 food).

3. GIOI HAN HIEN TAI
   - May that TG4040 cho ban 0.43: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg43 / "HUONG-DAN-0.43.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v042_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v042", "v043")
        .replace("0.42.0", "0.43.0")
        .replace("package-v042", "package-v043")
    )
    if name == "gates":
        dst = dst.replace(
            "'automation':'V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS' in s,",
            "'transport':'V043_GRAVITY_FIRE_RAILS_POWERED_DETECTOR_MINECART_BOAT_FISHING_SAVE37_PASS' in s,'automation':'V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'automation': '--no-help --fixture-automation --fixture-v015-freeze-actors --frames 1'}",
            "'automation': '--no-help --fixture-automation --fixture-v015-freeze-actors --frames 1', 'transport': '--no-help --fixture-transport --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==13", "len(set(images.values()))==14")
    (S / f"test_v043_{name}.py").write_text(dst, encoding="utf-8")

seed_v36 = R / "private/bedrock-v042/upgrade35-arm64/v36-seed-world.bin"
if not seed_v36.exists():
    slog = (R / "private/bedrock-v042/upgrade35-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v36 save in v042 upgrade35 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (36).to_bytes(4, "little"), f"Expected save v36, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v36.write_bytes(raw)
    print(f"Extracted real v36 seed world ({len(raw)} bytes) -> {seed_v36}")

up35 = (S / "test_v042_upgrade35.py").read_text(encoding="utf-8")
up36 = (
    up35.replace("v042", "v043")
    .replace("upgrade35", "upgrade36")
    .replace("package-v042", "package-v043")
    .replace("v35-backup", "v36-backup")
    .replace("(35).to_bytes(4,'little')", "(36).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v041/upgrade34-arm64/v35-seed-world.bin'",
        "R/'private/bedrock-v042/upgrade35-arm64/v36-seed-world.bin'",
    )
    .replace("from v042_save import parse", "from v043_save import parse")
)
(S / "test_v043_upgrade36.py").write_text(up36, encoding="utf-8")

runner = (S / "run_v042.py").read_text(encoding="utf-8").replace("v042", "v043").replace("upgrade35", "upgrade36")
(S / "run_v043.py").write_text(runner, encoding="utf-8")
print("Staged package-v043 (config.json -> BrickRust 0.43) and generated all 13 v0.43 ARM64 test scripts.")
