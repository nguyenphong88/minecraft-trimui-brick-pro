from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v038-final-audit.json'))
assert evidence['passed']
folder = Path('work/v038-baseline-v037/planning')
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
    'CRAFT-011': 'Lava bucket furnace fuel (20000 ticks) returns an empty bucket remainder in the fuel slot.',
    'CRAFT-016': 'Anvil block (122) and UI: XP tool/armor repair to full, +12% dual-copy combine, and Survival pet naming (1 XP + Name Tag).',
    'CRAFT-026': 'Furnace smelting awards XP into Gear.xp and persists across save v32 reopen.',
    'FLUID-014': 'Lava damage applies across all dimensions in Survival with armor defense reduction.',
    'FLUID-015': 'Water-lava adjacency and bucket pour reactions resolve deterministically.',
    'FLUID-016': 'Water touching lava source creates Obsidian; lava poured into water source creates Stone; lava into flowing water creates Cobblestone.',
    'COMBAT-003': 'Falling melee strikes deal 1.5x critical damage with CRITICAL HIT feedback.',
    'COMBAT-004': 'Melee and ranged hits apply directional horizontal + vertical knockback with collision bounds.',
    'SAVE-003': 'Save v32 preserves Anvil block, Lava Bucket, Obsidian, furnace remainder, XP, and creates byte-exact v31 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/forge.rs', 'src/water.rs', 'src/actors.rs', 'src/containers.rs',
    'src/hatch.rs', 'src/graphics.rs', 'src/main.rs', 'src/world.rs',
    'private/bedrock-v038/gateview-arm64/result.json',
    'private/bedrock-v038/upgrade31-arm64/result.json',
    'reports/v038-gates-arm64.json',
    'reports/v038-final-audit.json',
]
for row in data['features']:
    if row['id'] in notes:
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v038_scope=notes[row['id']],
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
    candidate_status='11 ARM64 groups + v31 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.38.0-ALPHA',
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
    v038={
        'changes': notes,
        'evidence': 'reports/v038-final-audit.json',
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
