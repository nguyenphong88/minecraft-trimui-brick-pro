from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v039-final-audit.json'))
assert evidence['passed']
folder = Path('work/v039-baseline-v038/planning')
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
    'CRAFT-017': 'Disenchant option in Enchanting Table removes item enchantment and refunds 1-3 XP.',
    'CRAFT-021': 'Enchanting Table (block 123 / item 232) crafted from 4 Obsidian + 2 Diamonds + 1 Book; applies Tier I-III enchantments.',
    'CRAFT-022': 'Bookshelf ring power (5x5, radius 2, y/y+1, air-gap obstruction check, max 15) unlocks Tier II (5+) and Tier III (12+).',
    'COMBAT-020': 'Sharpness I-III adds melee damage; Protection I-III adds worn armor defense; Unbreaking I-III reduces wear deterministically.',
    'INVENTORY-020': 'Glowing enchantment labels render on Hotbar, Inventory panel, and Enchanting Table menu.',
    'INVENTORY-027': 'Per-slot nested enchantment metadata (42 slots, BRKENC01) transfers on armor equip/unequip, dimension travel, and save v33.',
    'SAVE-003': 'Save v33 persists BRKENC01 enchantments and creates automatic byte-exact v32 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/enchant.rs', 'src/gear.rs', 'src/tools.rs', 'src/actors.rs',
    'src/game.rs', 'src/graphics.rs', 'src/main.rs', 'src/world.rs',
    'private/bedrock-v039/gateview-arm64/result.json',
    'private/bedrock-v039/upgrade32-arm64/result.json',
    'reports/v039-gates-arm64.json',
    'reports/v039-final-audit.json',
]
for row in data['features']:
    if row['id'] in notes:
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v039_scope=notes[row['id']],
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
    candidate_status='11 ARM64 groups + v32 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.39.0-ALPHA',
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
    v039={
        'changes': notes,
        'evidence': 'reports/v039-final-audit.json',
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
