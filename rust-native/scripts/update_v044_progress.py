from pathlib import Path
import json, re, shutil, os
os.chdir(Path(__file__).resolve().parents[1])

def load(path):
    return json.loads(path.read_text(encoding='utf-8'))

def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')

p = Path('planning')
evidence = load(Path('reports/v044-final-audit.json'))
assert evidence['passed']
folder = Path('work/v044-baseline-v043/planning')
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
    'CRAFT-014': 'Smithing Table (47) upgrades Diamond Sword (122) & Pickaxe (120) with Netherite Ingot (265, from Ancient Debris 152/263 -> Scrap 264) to Netherite Sword (266) & Pickaxe (267), preserving enchantments.',
    'CRAFT-029': 'Campfire (block 154, item 270) cooks up to 4 raw foods in 5s (100 ticks) with 3D flame, rising smoke, and dynamic light.',
    'WORLD-025': 'Respawn Anchor (block 153, item 269) charges 0..4 with Glowstone, binds Nether respawn point, and explodes when activated outside Nether.',
    'COMBAT-010': 'Crossbow (268) loads Arrows via B (persisted in BRKNTH01) and fires high-velocity flat-trajectory bolts (11 damage).',
    'COMBAT-011': 'Trident (272) deals 9 melee damage and throws a Loyalty ranged projectile (10 damage) that automatically returns to the player.',
    'COMBAT-012': 'Mace (273) deals falling smash bonus damage (+3..+24 proportional to fall speed) and cancels fall damage on hit.',
    'COMBAT-021': 'Totem of Undying (271) on hotbar intercepts lethal damage, restores 8 HP, grants Regeneration & Fire Resistance, and flashes gold border.',
    'COMBAT-025': 'Looting I-III enchantment (kind 5 in BRKENC01) adds +level bonus mob drops on defeat.',
    'COMBAT-026': 'Animals defeated while standing in Fire (146) or on a Campfire (154) drop Cooked Meat/Cod instead of raw meat.',
    'BLOCK-010': 'Silk Touch enchantment (kind 6 in BRKENC01) mines Stone, Grass, Coal/Diamond Ore, and Gravel intact.',
    'BLOCK-011': 'Fortune I-III enchantment (kind 7 in BRKENC01) yields 1+level ore drops and guaranteed Flint from Gravel.',
    'SAVE-003': 'Save v38 persists BRKNTH01 (Respawn Anchor charges, Campfire 4-slot cooking timers, Crossbow loaded state, Totem saves) with automatic byte-exact v37 backup.',
}

html_text = (folder / names[2]).read_text(encoding='utf-8')
start = html_text.index('const data=') + len('const data=')
obj, size = json.JSONDecoder().raw_decode(html_text[start:])
assert len(obj['catalogue']) == 8199 and len(data['features']) == 559
txt = (folder / names[3]).read_text(encoding='utf-8')

new_evidence = [
    'src/nether_combat.rs', 'src/enchant.rs', 'src/tools.rs', 'src/actors.rs',
    'src/gear.rs', 'src/game.rs', 'src/world.rs', 'src/gates.rs', 'src/graphics.rs', 'src/main.rs',
    'private/bedrock-v044/gateview-arm64/result.json',
    'private/bedrock-v044/upgrade37-arm64/result.json',
    'reports/v044-gates-arm64.json',
    'reports/v044-final-audit.json',
]
matched = []
for row in data['features']:
    if row['id'] in notes:
        matched.append(row['id'])
        row.update(
            implementation='NATIVE_SUBSET',
            arm64_fixture='NATIVE_SUBSET_PASS',
            physical_TG4040='NOT TESTED',
            v044_scope=notes[row['id']],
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
    candidate_status='11 ARM64 groups + v37 upgrade + personal preview passed. Physical TG4040 NOT TESTED',
    native_update_build='0.44.0-ALPHA',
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
    v044={
        'changes': notes,
        'evidence': 'reports/v044-final-audit.json',
        'physical_TG4040': 'NOT TESTED',
    },
)
write(p / names[0], data)
write(p / names[1], status)
write(p / names[4], current)
(p / names[2]).write_text(new_html, encoding='utf-8')
(p / names[3]).write_text(txt, encoding='utf-8')
print('Checklist updated:', len(data['features']), 'systems,', len(obj['catalogue']), 'catalogue,', status['native_audited_subset_rows'], 'NATIVE_SUBSET rows, matched:', len(matched))
