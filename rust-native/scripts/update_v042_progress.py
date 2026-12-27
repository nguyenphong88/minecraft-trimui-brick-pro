from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v042-final-audit.json'))
assert evidence['passed']
folder = Path('work/v042-baseline-v041/planning')
folder.mkdir(parents=True, exist_ok=True)
names = [
    'BEDROCK-CHECKLIST.json',
    'BEDROCK-CHECKLIST-SUMMARY.json',
    'BEDROCK-CHECKLIST.html',
    'BEDROCK-CHECKLIST.txt',
    'PARITY-CURRENT.json',
]
for n in names:
    if not (folder / n).exists():
        shutil.copy2(p / n, folder / n)

data = load(folder / names[0])
status = data['summary']
notes = {
    'REDSTONE-003': 'Redstone Repeater (block 135/136, item 248) refreshes directional signal to power 15 with configurable 1..4T scheduled delay.',
    'REDSTONE-006': 'Stone Button (block 137/138, item 249) emits a 20-tick (1.0s) Redstone pulse and auto-releases; Levers & Redstone-controlled Doors integrated.',
    'REDSTONE-008': 'Daylight Sensor (block 145, item 253) emits power during daytime and toggles via B to inverted Night Sensor mode.',
    'REDSTONE-010': 'Piston (block 139/140, item 250) pushes lines of up to 12 movable blocks and respects immovable blocks (Obsidian, Chest, Furnace, Anvil, Enchant Table).',
    'REDSTONE-011': 'Sticky Piston (block 141/142, item 251) pushes movable blocks and pulls the adjacent block back on retraction.',
    'REDSTONE-015': 'Hopper (block 144, item 252) absorbs loose world drops, pulls from Chest/Furnace above, pushes into Chest/Furnace/Hopper below at 2.5 items/s, and locks on Redstone power.',
    'REDSTONE-029': 'Deterministic coordinate-ordered 20Hz automation tick scheduling for Repeaters, Buttons, Daylight Sensors, Pistons, and Hoppers.',
    'SAVE-003': 'Save v36 persists BRKAUT01 automation nodes (up to 256 nodes + 5-slot Hopper buffers) with automatic byte-exact v35 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/automation.rs', 'src/redstone.rs', 'src/world.rs', 'src/realms.rs',
    'src/game.rs', 'src/graphics.rs', 'src/main.rs', 'src/registry.rs',
    'private/bedrock-v042/gateview-arm64/result.json',
    'private/bedrock-v042/upgrade35-arm64/result.json',
    'reports/v042-gates-arm64.json',
    'reports/v042-final-audit.json',
]
matched = []
for row in data['features']:
    if row['id'] in notes:
        matched.append(row['id'])
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v042_scope=notes[row['id']],
        )
        row['evidence'] = list(dict.fromkeys(row['evidence'] + new_evidence))
    txt = re.sub(
        r'(?m)^(\[ \] ' + re.escape(row['id']) + r' .*? :: ).*$',
        lambda m: m[1] + row['implementation'],
        txt,
    )

assert len(matched) == len(notes), (matched, list(notes))
status.update(
    native_baseline=evidence['version'],
    native_audited_subset_rows=sum(row['implementation'] == 'NATIVE_SUBSET' for row in data['features']),
    candidate_status='11 ARM64 groups + v35 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.42.0-ALPHA',
)
assert [row['id'] for row in obj['systems']] == [row['id'] for row in data['features']]
obj.update(summary=status, systems=data['features'])
encoded = json.dumps(obj, ensure_ascii=False).replace('</', '<\\/')
new_html = html_text[:start] + encoded + html_text[start + size:]
assert json.JSONDecoder().raw_decode(new_html[start:])[0] == obj

current = load(folder / names[4])
current.update(
    baseline_release=evidence['version'],
    native_elf_sha256=evidence['native_elf_sha256'],
    v042={
        'changes': notes,
        'evidence': 'reports/v042-final-audit.json',
        'physical_TG4040': 'NOT TESTED',
    },
)
write(p / names[0], data)
write(p / names[1], status)
write(p / names[4], current)
(p / names[2]).write_text(new_html, encoding='utf-8')
(p / names[3]).write_text(txt, encoding='utf-8')
print('Checklist updated:', len(data['features']), 'systems,', len(obj['catalogue']), 'catalogue,', status['native_audited_subset_rows'], 'NATIVE_SUBSET rows, matched:', len(matched))
