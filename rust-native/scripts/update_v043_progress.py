from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v043-final-audit.json'))
assert evidence['passed']
folder = Path('work/v043-baseline-v042/planning')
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
    'BLOCK-013': 'Falling Sand (4) and Gravel (151, item 262) fall deterministically under gravity when unsupported; mining Gravel drops Flint (~10%).',
    'COMBAT-016': 'Fire (146) ignited by Flint & Steel damages player and mobs over time; Water and Fire Resistance potion extinguish/prevent burn.',
    'COMBAT-017': 'Fire spreads deterministically to adjacent flammable blocks (Wood, Leaves, Planks, Bookshelf, Wool, Rainbow Wool, Hay) and extinguishes in Water or Rain.',
    'AV-031': 'Animated Fire block tile (496), rising 3D flame embers, and bottom-edge burning screen overlay while player burn_timer > 0.',
    'REDSTONE-019': 'Rails (block 147, item 254) guide Minecarts along straight tracks and 90-degree corners.',
    'REDSTONE-020': 'Powered Rails (blocks 148/149, item 255) boost Minecarts when Redstone-powered and brake them when unpowered.',
    'REDSTONE-021': 'Detector Rails (block 150, item 256) emit Redstone power 15 when a Minecart rolls over them.',
    'REDSTONE-022': 'Ridable 3D Minecart (item 257) places onto rails, follows tracks, responds to Powered/Detector Rails, and mounts/dismounts cleanly.',
    'PLAYER-015': 'Ridable 3D Oak Boat (item 258) launches on water for fast sailing and smooth mount/dismount alongside Minecart vehicle riding.',
    'FARM-022': 'Fishing Rod (item 259) casts a 3D bobber & fishing line into water, alerts on bite, reels in Raw Cod (260) + bonus treasure & XP, and smelts into Cooked Cod (261).',
    'SAVE-003': 'Save v37 persists BRKTRN01 transport/environment state (vehicles, burn_timer, tick_counter, catches) with automatic byte-exact v36 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/transport_env.rs', 'src/redstone.rs', 'src/world.rs', 'src/realms.rs',
    'src/game.rs', 'src/graphics.rs', 'src/main.rs', 'src/registry.rs',
    'private/bedrock-v043/gateview-arm64/result.json',
    'private/bedrock-v043/upgrade36-arm64/result.json',
    'reports/v043-gates-arm64.json',
    'reports/v043-final-audit.json',
]
matched = []
for row in data['features']:
    if row['id'] in notes:
        matched.append(row['id'])
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v043_scope=notes[row['id']],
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
    candidate_status='11 ARM64 groups + v36 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.43.0-ALPHA',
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
    v043={
        'changes': notes,
        'evidence': 'reports/v043-final-audit.json',
        'physical_TG4040': 'NOT TESTED',
    },
)
write(p / names[0], data)
write(p / names[1], status)
write(p / names[4], current)
(p / names[2]).write_text(new_html, encoding='utf-8')
(p / names[3]).write_text(txt, encoding='utf-8')
print('Checklist updated:', len(data['features']), 'systems,', len(obj['catalogue']), 'catalogue,', status['native_audited_subset_rows'], 'NATIVE_SUBSET rows, matched:', len(matched))
