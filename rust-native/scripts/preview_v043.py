from pathlib import Path
import re, json, base64, html, hashlib, os
os.chdir(Path(__file__).resolve().parents[1])
pkg = Path('package-v043')
gallery = []
for key in [
    'gateview/transport',
    'gateview/automation',
    'gateview/redstone',
    'gateview/brew',
    'gateview/enchant',
    'gateview/anvil',
    'lobby/home',
    'lobby/setup',
]:
    group, scene = key.split('/')
    d = Path('private/bedrock-v043') / (group + '-arm64')
    j = json.loads((d / 'result.json').read_bytes())
    assert j['pass'] and j['native_elf_sha256'] == hashlib.sha256(Path('build/brickrust').read_bytes()).hexdigest()
    b = (d / (scene + '.png')).read_bytes()
    assert hashlib.sha256(b).hexdigest() == j['frames_sha256'][scene]
    gallery.append(
        '<img width="512" height="384" alt="BrickRust 0.43 ARM64 / '
        + scene
        + '" src="data:image/png;base64,'
        + base64.b64encode(b).decode()
        + '">'
    )

def pack(path):
    return [l.split('|') for l in path.read_text().splitlines() if '|' in l and not l.startswith('#')]

mod = pack(pkg / 'Apps/BrickRust/mods/Trail.brmod')
snow = pack(pkg / 'Snow-Stag.brmod')
assert len(mod) == len(snow) == 9
reg = re.findall(
    r'id:\s*ItemId\((\d+)\),\s*key:\s*"brickrust:([^"]+)",\s*stack_limit:\s*\d+,\s*max_wear:\s*(\d+)',
    Path('src/registry.rs').read_text(encoding='utf8'),
    re.S,
)
assert len(reg) == 244, len(reg)
allowed = {int(i): k.replace('_', ' ').upper() for i, k, w in reg if int(i) < 214 and int(w) == 0}
guide_html = Path('scripts/guide_v042.html').read_text(encoding='utf8').replace('0.42', '0.43').replace('AUTOMATION', 'TRANSPORT')
Path('scripts/guide_v043.html').write_text(guide_html, encoding='utf8')
page = guide_html
for k, v in dict(
    IMAGES=''.join(gallery),
    GUIDE=html.escape((pkg / 'HUONG-DAN-0.43.txt').read_text(encoding='utf8')),
    MOD=json.dumps(mod),
    ALLOWED=json.dumps(list(allowed)),
    IDS=' · '.join(str(i) + ' ' + k for i, k in allowed.items()),
).items():
    assert page.count('__' + k + '__') == 1, k
    page = page.replace('__' + k + '__', v)
assert page.count('<img ') == 8
for out in [pkg, Path('outputs')]:
    (out / 'BrickRust-0.43-test.html').write_bytes(page.encode('utf-8'))
print('Preview HTML 0.43 ready:', len(page.encode('utf-8')), 'bytes, allowed:', len(allowed))
