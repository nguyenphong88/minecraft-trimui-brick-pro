from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v040-final-audit.json'))
assert evidence['passed']
folder = Path('work/v040-baseline-v039/planning')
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
    'REDSTONE-001': 'Breadth-first Redstone power solver computes exact signal strengths 0..15 across up to 15 dust blocks.',
    'REDSTONE-002': 'Redstone dust connects horizontally and steps up/down 1 block across elevation changes, visually toggling off/lit states.',
    'REDSTONE-005': 'Redstone Torch emits constant power 15 and dynamic point light.',
    'REDSTONE-006': 'Lever toggles ON/OFF via B interaction, driving connected circuits and lamps.',
    'REDSTONE-007': 'Pressure Plate emits power 15 when player or living actor stands on it.',
    'REDSTONE-016': 'Redstone Lamp switches ON/OFF from adjacent power and adds/removes real point light.',
    'REDSTONE-023': 'TNT activates from Redstone power or Flint & Steel.',
    'COMBAT-014': 'TNT explosions carve craters and apply defensive damage cleanly.',
    'COMBAT-015': 'TNT detonation propagates deterministic chain reactions to neighboring TNT blocks (up to 16 per chain).',
    'CRAFT-020': 'Brewing Stand (block 133 / item 239) brews Swiftness, Regeneration, Fire Resistance, and Strength potions from Glass Bottles + ingredients.',
    'PLAYER-035': 'Timed Status Effects (Speed +45%, Regeneration +1 HP/2.5s, Fire Resistance lava immunity, Strength +3 melee) render on HUD and persist in BRKEFX01.',
    'SAVE-003': 'Save v34 persists BRKEFX01 status effects and Redstone/Brewing blocks with automatic byte-exact v33 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/redstone.rs', 'src/alchemy.rs', 'src/actors.rs', 'src/game.rs',
    'src/realms.rs', 'src/graphics.rs', 'src/main.rs', 'src/world.rs',
    'private/bedrock-v040/gateview-arm64/result.json',
    'private/bedrock-v040/upgrade33-arm64/result.json',
    'reports/v040-gates-arm64.json',
    'reports/v040-final-audit.json',
]
for row in data['features']:
    if row['id'] in notes:
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v040_scope=notes[row['id']],
        )
        row['evidence'] = list(dict.fromkeys(row['evidence'] + new_evidence))
    txt = re.sub(
        r'(?m)^(\[ \] ' + re.escape(row['id']) + r' .*? :: ).*$',
        lambda m: m[1] + row['implementation'],
        txt,
    )

assert len([x for x in data['features'] if x['id'] in notes]) == len(notes)
status.update(
    native_baseline=evidence['version'],
    native_audited_subset_rows=sum(row['implementation'] == 'NATIVE_SUBSET' for row in data['features']),
    candidate_status='11 ARM64 groups + v33 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.40.0-ALPHA',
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
    v040={
        'changes': notes,
        'evidence': 'reports/v040-final-audit.json',
        'physical_TG4040': 'NOT TESTED',
    },
)
assert all(
    any(line.startswith('[ ] ' + row['id'] + ' ') and line.endswith(' :: ' + row['implementation']) for line in txt.splitlines())
    for row in data['features']
)
write(p / names[0], data)
write(p / names[1], status)
write(p / names[4], current)
(p / names[2]).write_text(new_html, encoding='utf-8')
(p / names[3]).write_text(txt, encoding='utf-8')
print('Checklist updated:', len(data['features']), 'systems,', len(obj['catalogue']), 'catalogue,', status['native_audited_subset_rows'], 'NATIVE_SUBSET rows')
