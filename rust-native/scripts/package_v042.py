from pathlib import Path
import json, hashlib, gzip, sys, os, shutil, zipfile, platform, re, stat
R = Path(__file__).resolve().parents[1]
os.chdir(R)

def sha(p):
    with Path(p).open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()

def read(p):
    return json.loads(Path(p).read_text(encoding='utf-8'))

def write(p, data):
    Path(p).write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')

app = Path('package-v042/Apps/BrickRust')
elf = sha('build/brickrust')
assert elf == read('reports/build.json')['elf_sha256'] == sha(app / 'bin/brickrust')
assert sha(app / 'bin/brickrust-supervisor') == sha('build/brickrust-supervisor')
assert read(app / 'config.json')['label'] == 'BrickRust 0.42', 'config.json label must match 0.42!'
previous = read('reports/v041-final-audit.json')
assert previous['native_elf_sha256'] == sha('package-v041/Apps/BrickRust/bin/brickrust')

groups = {}
notices = {}
frames = {}
for name in [
    'core', 'launcher', 'async-save', 'legacy-modules', 'realms',
    'save-mainloop', 'gear', 'lobby', 'crossroads', 'gates', 'gateview',
]:
    folder = Path('private/bedrock-v042') / (name + '-arm64')
    report = folder / 'result.json' if folder.is_dir() else Path('reports') / ('v042-' + name + '-arm64.json')
    j = read(report)
    assert j['pass'] and j['native_elf_sha256'] == elf and all(j.get('checks', {}).values()), name
    assert j['oom_kill_samples'] == ['0', '0'], name
    log = folder / 'serial.log' if folder.is_dir() else report.with_suffix('.log')
    serial = log.read_text(errors='replace')
    assert not re.search(r'^(?:RUN_|MODULE_)[a-zA-Z0-9_]+_EXIT=[1-9]', serial, re.M), name
    assert not any(n in serial for n in ['panicked at', 'BRICKRUST_ERROR', 'Out of memory:', 'ORPHAN_FAIL']), name
    assert 'GAME_FIXTURE_LOW_MEMORY_STOP' not in serial and 'No space left on device' not in serial, name
    notices[name] = [l.strip() for l in serial.splitlines() if l.startswith('gzip: ')]
    assert not notices[name], name
    if name == 'lobby':
        assert 'V034_XBOX_TRIGGERS_64_CHORDS_NEUTRAL_MENU_GUARD_PASS' in serial and 'INPUT_EXIT=0' in serial
        assert j['checks']['two_skins'] and 'SKIN_CURRENT BedrockAlex' in serial
    if name == 'legacy-modules':
        assert 'V034_SKIN_TWO_ONLY_STALE_SELECTION_NO_FALLBACK_WRITE_PASS' in serial
        assert len(set(re.findall(r'MODULE_([a-z0-9_]+)_EXIT=0', serial))) == 27
    for scene, digest in j.get('frames_sha256', {}).items():
        assert sha(folder / (scene + '.png')) == digest
        frames[name + '/' + scene] = digest
    groups[name] = dict(
        report=report.as_posix(),
        sha256=sha(report),
        log_sha256=sha(log),
        frames=len(j.get('frames_sha256', {})),
        checks=j.get('checks', {}),
        oom_kill=j['oom_kill_samples'],
    )
assert len(groups) == 11 and len(frames) == 21, (len(groups), len(frames))

expected = {
    'brickrust': elf,
    'mnt/SDCARD/Apps/BrickRust/bin/brickrust': elf,
    'mnt/SDCARD/Apps/BrickRust/launch.sh': sha(app / 'launch.sh'),
    'mnt/SDCARD/Apps/BrickRust/input.default.cfg': sha(app / 'input.default.cfg'),
    'tmp/pack.brpack': sha('private/bedrock-v012/pack/bedrock.brpack'),
    'tmp/expansion.brtex': sha('private/bedrock-v024/expansion/expansion.brtex'),
}
archives = {}
for name in groups:
    p = Path('build/v042-' + name + ('.cpio.gz' if groups[name]['frames'] else '-test.cpio.gz'))
    assert p.is_file(), p
    verified = {}
    with gzip.open(p, 'rb') as f:
        while True:
            h = f.read(110)
            assert len(h) == 110 and h[:6] == b'070701', p
            fields = [int(h[6 + i * 8:14 + i * 8], 16) for i in range(13)]
            size = fields[6]
            n = fields[11]
            entry_name = f.read(n).rstrip(b'\0').decode()
            f.read((-110 - n) % 4)
            if entry_name == 'TRAILER!!!':
                break
            digest = hashlib.sha256()
            remaining = size
            while remaining:
                b = f.read(min(remaining, 1024 * 1024))
                assert b
                remaining -= len(b)
                if entry_name in expected:
                    digest.update(b)
            f.read((-size) % 4)
            if entry_name in expected:
                assert digest.hexdigest() == expected[entry_name], (p, entry_name)
                verified[entry_name] = digest.hexdigest()
    assert elf in verified.values(), p
    archives[p.name] = {'sha256': sha(p), 'verified': verified}
assert len(archives) == 11
write('reports/v042-fixture-inputs.json', archives)

metadata = dict(
    version='0.42.0-ALPHA',
    app_label='BrickRust 0.42',
    native_elf_sha256=elf,
    save_version=36,
    automation_record='BRKAUT01',
    automation_components=[
        'repeater', 'stone_button', 'redstone_door',
        'piston', 'sticky_piston', 'hopper', 'daylight_sensor',
    ],
    piston_push_limit=12,
    hopper_slots=5,
    hopper_redstone_lock=True,
    repeater_delay_ticks=[1, 2, 3, 4],
    button_pulse_ticks=20,
    daylight_sensor_invertible=True,
    catalogue_items=235,
    block_keys=146,
    physical_TG4040='NOT TESTED',
    full_Bedrock_parity=False,
    art='Original built-in art including all 12 automation block tiles & 6 item icons. Local optional sidecars not included.',
)
write(app / 'build-info.json', metadata)

files = {f.relative_to('package-v042').as_posix(): sha(f) for f in sorted(app.rglob('*')) if f.is_file()}
assert all(
    '/data/' not in n
    and '/logs/' not in n
    and not n.endswith(('.cfg.bak', 'input.cfg', '.brskin', '.brpack', '.brtex', '.bin', '.log'))
    for n in files
)
assert all(
    n.split('BrickRust/')[1] in [
        'mods/Trail.brmod', 'config.json', 'icon.png', 'input.default.cfg',
        'launch.sh', 'LICENSE', 'THIRD-PARTY.txt', 'build-info.json',
        'bin/brickrust', 'bin/brickrust-supervisor',
    ] or '/licenses/' in n
    for n in files
)
assert b'\r' not in (app / 'launch.sh').read_bytes()
guide = Path('package-v042/HUONG-DAN-0.42.txt')
assert guide.is_file() and 'v35-backup' in guide.read_text(encoding='utf-8')
files[guide.name] = sha(guide)
for n in ['BrickRust-0.42-test.html', 'Snow-Stag.brmod']:
    src = Path('package-v042') / n
    files[n] = sha(src)
assert files['BrickRust-0.42-test.html'] == sha('outputs/BrickRust-0.42-test.html')

dst = Path('outputs/BrickRust-TG4040-0.42.0-ALPHA.zip')
if dst.exists():
    dst.unlink()
tmp = dst.with_suffix('.zip.partial')
with zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED, compresslevel=8) as z:
    for n in files:
        i = zipfile.ZipInfo(n)
        i.create_system = 3
        i.compress_type = zipfile.ZIP_DEFLATED
        i.external_attr = (stat.S_IFREG | (0o755 if '/bin/' in n or n.endswith('.sh') else 0o644)) << 16
        z.writestr(i, (Path('package-v042') / n).read_bytes())
with zipfile.ZipFile(tmp) as z:
    assert z.testzip() is None and len(z.namelist()) == len(files)
    assert {n: hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist()} == files

glog = Path('reports/v042-gates-arm64.log').read_text(errors='replace')
assert all(x in glog for x in [
    'V042_REPEATER_BUTTON_DOOR_PISTON_STICKY_HOPPER_SENSOR_SAVE36_PASS',
    'V041_RAINBOW_WOOL_JEB_DROP_ICONS_ANIMATIONS_SAVE35_PASS',
    'V040_REDSTONE_POWER15_DUST_TORCH_LEVER_PLATE_LAMP_TNT_CHAIN_SAVE34_PASS',
    'V040_BREWING_STAND_4POTIONS_SPEED_REGEN_FIRERES_STRENGTH_SAVE34_PASS',
    'V039_ENCHANT_TABLE_BOOKSHELVES15_SHARPNESS_EFFICIENCY_PROTECTION_UNBREAKING_DISENCHANT_SAVE33_PASS',
    'V038_ANVIL_LAVA_OBSIDIAN_FUEL_CRIT_KNOCKBACK_SURVIVAL_TAG_SAVE32_PASS',
    'V037_NAV_46_51_HOTBAR_CHEST_PASS',
    'V037_EGGS_PARENT_TAG_RAINBOW_REOPEN_LIMIT_PASS',
    'V037_GREENWAY_FOUR_STARTS_202_TOGGLES_NO_SYNC_GATED_REOPEN_PASS',
    'V036_ARROW_CREST_MELEE_2_PHASES_DODGE_SAVE_DEFEAT_ONCE_PASS',
    'V036_PAIR_8X_NEGATIVE_ROUNDTRIP_COLLISION_RELOAD_NO_OVERWRITE_PASS',
    'V035_FOUR_GRIDS_INVENTORY_REOPEN_ISOLATION_PASS',
])

audit = dict(
    metadata,
    passed=True,
    legacy_capture_notices=notices,
    archive=str(dst.resolve()),
    validation_notes=[
        '0.42 Redstone Automation (Roadmap M08 Wave 1): Repeaters (1..4T delay + full 15 refresh), Stone Buttons (20-tick pulse + auto-release), Redstone-powered Doors, Pistons & Sticky Pistons (12-block push/pull + Obsidian immovability), 5-slot Hoppers (drop/chest/furnace pull+push + Redstone locking), and invertible Daylight/Night Sensors persisted in BRKAUT01 (save v36).',
        'All 11 same-ELF ARM64 suites + v35->v36 upgrade + 6-frame personal sidecar preview PASS with 0 OOM kills (29 captured frames).',
        'Virtual controller and offscreen Mesa softpipe only. Physical TG4040 test for 0.42: NOT TESTED.',
    ],
    archive_sha256=sha(tmp),
    size=tmp.stat().st_size,
    files=files,
    groups=groups,
    frames=frames,
    host=platform.platform(),
    host_build='26300.10251',
    model='Trimui Brick Pro TG4040',
    firmware_reference='Stock v1.1.1-20260717, actual firmware NOT TESTED',
    boot='/mnt/SDCARD/Apps/BrickRust/launch.sh',
    fixture='QEMU Cortex-A53 x2, 256-768 MiB, Debian 6.1 syscall filter, Stock glibc 2.33, offscreen Mesa softpipe, dummy audio',
    limitations=[
        'Comparators, Observers, Dispensers/Droppers, and Rails/Minecarts remain future Redstone work.',
        'Physical TG4040 FPS/audio/controller check for 0.42 NOT TESTED.',
    ],
    sd_writes=False,
)

up_report = Path('private/bedrock-v042/upgrade35-arm64/result.json')
u = read(up_report)
assert u['native_elf_sha256'] == elf and u['passed'] and all(u['checks'].values()) and len(u['frames']) == 2
for kf, hv in u['frames'].items():
    assert sha(up_report.with_name(kf + '.png')) == hv
audit['upgrade35'] = dict(
    report=up_report.as_posix(),
    checks=u['checks'],
    frames=len(u['frames']),
    log_sha256=sha(up_report.with_name('serial.log')),
    report_sha256=sha(up_report),
)

personal = Path('private/bedrock-v042/personal-arm64/result.json')
p = read(personal)
plog = personal.with_name('serial.log')
assert p['pass'] and all(p['checks'].values()) and p['native_elf_sha256'] == elf and p['oom_kill_samples'] == ['0', '0']
assert len(p['frames_sha256']) == 6
for scene, digest in p['frames_sha256'].items():
    assert sha(personal.with_name(scene + '.png')) == digest
assert plog.read_text(errors='replace').count('BRICKRUST_ART profile=local skins=2 expansion=true') == 6
audit['private_preview'] = {'report': str(personal), 'frames': 6, 'log_sha256': sha(plog)}
audit['preview_sha256'] = sha('outputs/BrickRust-0.42-test.html')

audit['game_process_high_water_kib'] = {}
for n, group in groups.items():
    log = Path(group['report']).with_suffix('.log')
    if log.stem == 'result':
        log = log.with_name('serial.log')
    samples = re.findall(r'GAME_FIXTURE_EXIT=0 HWM_KIB=([0-9]+)', log.read_text(errors='replace'))
    if samples:
        audit['game_process_high_water_kib'][n] = max(map(int, samples))

tmp.rename(dst)
write('reports/v042-final-audit.json', audit)
write('reports/v042-source-snapshot.json', {p.as_posix(): sha(p) for p in [*sorted(Path('src').glob('*.*')), Path('Cargo.toml'), Path('Cargo.lock')]})
checkpoint = dict(
    metadata,
    status='READY_FOR_DEVICE_TEST',
    report='reports/v042-final-audit.json',
    archive=audit['archive'],
    sha256=audit['archive_sha256'],
    checks=len(groups),
    captured_frames=len(frames),
    sd_writes=False,
)
write('CHECKPOINT-v042-READY.json', checkpoint)
write('CHECKPOINT.json', checkpoint)
write(
    'planning/V042-BROAD-BUNDLE.json',
    dict(
        checkpoint,
        features=[
            'Redstone Repeater (block 135/136, item 248): 1..4T scheduled delay + directional full power-15 signal refresh',
            'Stone Button (block 137/138, item 249): 20-tick (1.0s) Redstone pulse with automatic release + Redstone-controlled Doors',
            'Piston (139/140, item 250) & Sticky Piston (141/142, item 251) + Piston Head (143): 12-block push, Sticky pull, immovable block guard',
            'Hopper (144, item 252): 5-slot funnel pulling loose world drops & Chest/Furnace outputs, pushing into Chest/Furnace/Hopper below at 2.5 items/s with Redstone locking',
            'Daylight Sensor (145, item 253): Day/Night invertible Redstone emitter; persisted in BRKAUT01 (save v36)',
        ],
        physical_performance='NOT TESTED',
    ),
)
Path('LATEST-BUILD.txt').write_text(
    'BrickRust 0.42.0 ALPHA - TG4040 Stock OS - Redstone Automation release ready for hardware testing\n'
    + audit['archive'] + '\n'
    + 'SHA256 ' + audit['archive_sha256'] + '\n'
    + 'Save 36. Back up data first. 11 ARM64 groups plus v35 upgrade and skin preview. 29 frames total. Physical NOT TESTED.\n',
    encoding='utf-8',
)
Path('NEXT-TASK.txt').write_text(
    '0.42 Redstone Automation ready on E (Repeaters, Buttons, Redstone Doors, Pistons, Sticky Pistons, Hoppers, Daylight Sensors; save v36). Next roadmap wave (0.43): Environment & Transport (falling Sand gravity, Fire spread/extinguish, Rails & Minecart / Boat, Fishing). See reports/v042-final-audit.json.\n',
    encoding='utf-8',
)
Path('PROJECT_STATUS.txt').write_text(
    '0.42.0-ALPHA Redstone Automation PASS 11 same-ELF ARM64 groups + v35 upgrade + personal preview (29 frames, 0 OOM); physical TG4040 NOT TESTED. '
    'Checklist 559 systems / 8199 reference IDs; full Bedrock parity false. Registry 235 items / 146 block keys / save v36 (BRKAUT01) with automatic byte-exact v35 backup. '
    '0.42 adds Repeaters, Stone Buttons, Redstone Doors, Pistons & Sticky Pistons, 5-slot Hoppers with Redstone locking, and invertible Daylight Sensors. '
    'Native CPU ARM64 Cortex-A53, Stock glibc 2.33. All builds under E:\\casino-99; no SD writes.\n',
    encoding='utf-8',
)
print(json.dumps(checkpoint, indent=2))
