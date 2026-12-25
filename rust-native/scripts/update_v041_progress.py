from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v041-final-audit.json'))
assert evidence['passed']
folder = Path('work/v041-baseline-v040/planning')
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
    'RENDER-013': 'Animated world tiles (Water, Lava, Nether/End/Sift Portals, 7-color Rainbow Wool) and 3D particle effects (Enchanting Table floating open book & bookshelf runes, Torch/Redstone/Brewing/Lava particles, enchanted item glint).',
    'SAVE-003': 'Save v35 persists Rainbow Wool (block 134 / item 247), BRKENC01 enchantments, and BRKEFX01 status effects with automatic byte-exact v34 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/art_pack.rs', 'src/graphics.rs', 'src/expansion.rs', 'src/homestead.rs',
    'src/actors.rs', 'src/hatch.rs', 'src/registry.rs', 'src/world.rs',
    'private/bedrock-v041/gateview-arm64/result.json',
    'private/bedrock-v041/upgrade34-arm64/result.json',
    'reports/v041-gates-arm64.json',
    'reports/v041-final-audit.json',
]
matched = []
for row in data['features']:
    if row['id'] in notes:
        matched.append(row['id'])
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v041_scope=notes[row['id']],
        )
        row['evidence'] = list(dict.fromkeys(row['evidence'] + new_evidence))
    txt = re.sub(
        r'(?m)^(\[ \] ' + re.escape(row['id']) + r' .*? :: ).*$',
        lambda m: m[1] + row['implementation'],
        txt,
    )

status.update(
    native_baseline=evidence['version'],
    native_audited_subset_rows=sum(row['implementation'] == 'NATIVE_SUBSET' for row in data['features']),
    candidate_status='11 ARM64 groups + v34 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.41.0-ALPHA',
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
    v041={
        'changes': {k: notes[k] for k in matched},
        'evidence': 'reports/v041-final-audit.json',
        'physical_TG4040': 'NOT TESTED',
    },
)
write(p / names[0], data)
write(p / names[1], status)
write(p / names[4], current)
(p / names[2]).write_text(new_html, encoding='utf-8')
(p / names[3]).write_text(txt, encoding='utf-8')
print('Checklist updated:', len(data['features']), 'systems,', len(obj['catalogue']), 'catalogue,', status['native_audited_subset_rows'], 'NATIVE_SUBSET rows, matched:', matched)
