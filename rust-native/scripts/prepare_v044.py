"""Stage package-v044 (BrickRust 0.44 config.json) and generate all 13 v0.44 ARM64 QEMU test scripts."""
from pathlib import Path
import base64, gzip, json, re, shutil

R = Path(__file__).resolve().parents[1]
S = R / "scripts"

pkg43 = R / "package-v043"
pkg44 = R / "package-v044"
app44 = pkg44 / "Apps" / "BrickRust"
if pkg44.exists():
    shutil.rmtree(pkg44)
shutil.copytree(pkg43 / "Apps" / "BrickRust", app44)
shutil.copy2(R / "build" / "brickrust", app44 / "bin" / "brickrust")
shutil.copy2(R / "build" / "brickrust-supervisor", app44 / "bin" / "brickrust-supervisor")
shutil.copy2(pkg43 / "Snow-Stag.brmod", pkg44 / "Snow-Stag.brmod")

cfg = {
    "package": "local.brickrust.voxel.alpha",
    "label": "BrickRust 0.44",
    "icontop": "icon.png",
    "icon": "",
    "launch": "launch.sh",
    "description": "Deep Nether & Combat Depth: Netherite, Smithing, Anchors, Campfires, Crossbows, Tridents, Maces & Totems. Native ARM64.",
}
(app44 / "config.json").write_bytes((json.dumps(cfg, indent=2) + "\n").encode("utf-8"))

launch = (app44 / "launch.sh").read_text(encoding="utf-8").replace("0.43.0 ALPHA", "0.44.0 ALPHA")
(app44 / "launch.sh").write_bytes(launch.replace("\r\n", "\n").encode("utf-8"))

guide_txt = """BrickRust 0.44.0 ALPHA - Deep Nether & Combat Depth (Luot 3 Roadmap) cho Trimui Brick Pro TG4040

1. SAO LUU TRUOC KHI CAP NHAT
   Sao luu nguyen thu muc Apps/BrickRust/data/ tren the SD truoc khi chep ban moi.
   Ban 0.44 nang dinh dang save len v38 (them ban ghi BRKNTH01 cho Respawn Anchor/Campfire/Crossbow/Totem)
   va tu dong tao ban sao .v37-backup.bin nguyen byte khi mo save cu.

2. TINH NANG MOI TRONG 0.44 - DEEP NETHER & COMBAT DEPTH
   - ANCIENT DEBRIS & NETHERITE (152/263..267): Xuat hien duoi tang sau Nether (y=2..9), nung thanh
     Netherite Scrap (264), che tao Netherite Ingot (265) va nang cap Kiem/Cuoc Kim Cuong len
     Netherite Sword (266) / Netherite Pickaxe (267) tai Ban Ren Smithing Table (47) (giu nguyen phu phep!).
   - RESPAWN ANCHOR (153/269): Nap toi da 4 muc Glowstone (75) de dat diem hoi sinh trong Nether
     (canh bao: kich hoat ngoai Nether se phat no giong Bedrock!).
   - CAMPFIRE (154/270): Lua trai 3D co khoi/lua dong va phat sang; bam B dat toi da 4 mieng thit/ca
     song de nuong chin sau 5 giay.
   - VU KHI CHIEN DAU MOI:
     + CROSSBOW (268): Bam B nap mui ten va ban dan phang toc do cao (11 sat thuong).
     + TRIDENT (272): Can chien manh (9 sat thuong) va nem xa bang B tu bay nguoc ve tay (Loyalty).
     + MACE (273): Danh khi dang roi tu tren cao gay sat thuong dap manh (+3..+24) va triet tieu sat thuong roi!
     + TOTEM OF UNDYING (271): De tren thanh hotbar tu dong cuu mang khi het mau (+8 HP, Regen 5s, Fire Res 15s).
   - PHU PHEP & LOOT MOI:
     + LOOTING I-III (tang vat pham roi khi ha mob), SILK TOUCH (dao nguyen khoi da/co/quang/soi),
       FORTUNE I-III (tang so quang kim cuong/than/da lua), va FIRE-COOKED DROPS (thu chet trong lua roi thit chin).

3. GIOI HAN HIEN TAI
   - May that TG4040 cho ban 0.44: NOT TESTED (moi kiem thu qua fixture QEMU Cortex-A53 ARM64).
   - Khong kem file skin/texture ca nhan trong ZIP; giu nguyen thu muc data/ khi nang cap.
"""
(pkg44 / "HUONG-DAN-0.44.txt").write_bytes(guide_txt.replace("\r\n", "\n").encode("utf-8"))

groups = [
    "slice", "launcher", "async_save", "modules", "realms",
    "save_mainloop", "gear", "lobby", "crossroads", "gates",
    "gateview", "personal",
]
for name in groups:
    src = (S / f"test_v043_{name}.py").read_text(encoding="utf-8")
    dst = (
        src.replace("v043", "v044")
        .replace("0.43.0", "0.44.0")
        .replace("package-v043", "package-v044")
    )
    if name == "gates":
        dst = dst.replace(
            "'transport':'V043_GRAVITY_FIRE_RAILS_POWERED_DETECTOR_MINECART_BOAT_FISHING_SAVE37_PASS' in s,",
            "'nether':'V044_NETHERITE_SMITHING_ANCHOR_CAMPFIRE_CROSSBOW_TRIDENT_MACE_TOTEM_LOOTING_SILK_FORTUNE_SAVE38_PASS' in s,'transport':'V043_GRAVITY_FIRE_RAILS_POWERED_DETECTOR_MINECART_BOAT_FISHING_SAVE37_PASS' in s,",
        )
    if name == "gateview":
        dst = dst.replace(
            "'transport': '--no-help --fixture-transport --fixture-v015-freeze-actors --frames 1'}",
            "'transport': '--no-help --fixture-transport --fixture-v015-freeze-actors --frames 1', 'nether': '--no-help --fixture-nether --fixture-v015-freeze-actors --frames 1'}",
        )
        dst = dst.replace("len(set(images.values()))==14", "len(set(images.values()))==15")
    (S / f"test_v044_{name}.py").write_text(dst, encoding="utf-8")

seed_v37 = R / "private/bedrock-v043/upgrade36-arm64/v37-seed-world.bin"
if not seed_v37.exists():
    slog = (R / "private/bedrock-v043/upgrade36-arm64/serial.log").read_text(errors="replace")
    m = re.search(r"^BEGIN_reopen_SAVE\r?\n([\s\S]*?)^END_reopen_SAVE", slog, re.M)
    assert m, "Could not find v37 save in v043 upgrade36 serial.log"
    raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1]), validate=True))
    assert raw[8:12] == (37).to_bytes(4, "little"), f"Expected save v37, got {int.from_bytes(raw[8:12], 'little')}"
    seed_v37.write_bytes(raw)
    print(f"Extracted real v37 seed world ({len(raw)} bytes) -> {seed_v37}")

up36 = (S / "test_v043_upgrade36.py").read_text(encoding="utf-8")
up37 = (
    up36.replace("v043", "v044")
    .replace("upgrade36", "upgrade37")
    .replace("package-v043", "package-v044")
    .replace("v36-backup", "v37-backup")
    .replace("(36).to_bytes(4,'little')", "(37).to_bytes(4,'little')")
    .replace(
        "R/'private/bedrock-v042/upgrade35-arm64/v36-seed-world.bin'",
        "R/'private/bedrock-v043/upgrade36-arm64/v37-seed-world.bin'",
    )
    .replace("from v043_save import parse", "from v044_save import parse")
)
(S / "test_v044_upgrade37.py").write_text(up37, encoding="utf-8")

runner = (S / "run_v043.py").read_text(encoding="utf-8").replace("v043", "v044").replace("upgrade36", "upgrade37")
(S / "run_v044.py").write_text(runner, encoding="utf-8")
print("Staged package-v044 (config.json -> BrickRust 0.44) and generated all 13 v0.44 ARM64 test scripts.")
