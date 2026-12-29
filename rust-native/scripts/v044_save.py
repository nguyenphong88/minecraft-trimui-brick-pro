import struct, hashlib
AI_BYTES = 12 + 32 * 8 + 16 * 28
BAG_BYTES = 362
ENC_BYTES = 8 + 42 * 2 + 4  # 96 bytes (BRKENC01)
EFX_BYTES = 8 + 16          # 24 bytes (BRKEFX01)

def checksum(b):
    h = 0xcbf29ce484222325
    for v in b:
        h = ((h ^ v) * 0x100000001b3) & 0xffffffffffffffff
    return h

def parse(b):
    assert b[:8] == b'BRKRST01' and struct.unpack_from('<I', b, 8)[0] == 38
    assert checksum(b[:-8]) == struct.unpack_from('<Q', b, len(b) - 8)[0]
    size = int.from_bytes(b[-10:-8], 'little')
    assert 10 <= size <= 3340 and b[-10 - size:-2 - size] == b'BRKWNG01'
    nth_end = len(b) - 10 - size
    nth_len = struct.unpack_from('<I', b, nth_end - 4)[0]
    nth_start = nth_end - 4 - nth_len
    assert b[nth_start:nth_start + 8] == b'BRKNTH01'
    trn_end = nth_start
    trn_len = struct.unpack_from('<I', b, trn_end - 4)[0]
    trn_start = trn_end - 4 - trn_len
    assert b[trn_start:trn_start + 8] == b'BRKTRN01'
    aut_end = trn_start
    aut_len = struct.unpack_from('<I', b, aut_end - 4)[0]
    aut_start = aut_end - 4 - aut_len
    assert b[aut_start:aut_start + 8] == b'BRKAUT01'
    efx_end = aut_start
    assert b[efx_end - EFX_BYTES:efx_end - EFX_BYTES + 8] == b'BRKEFX01'
    enc_end = efx_end - EFX_BYTES
    assert b[enc_end - ENC_BYTES:enc_end - ENC_BYTES + 8] == b'BRKENC01'
    tag_end = enc_end - ENC_BYTES
    assert b[tag_end - 520:tag_end - 512] == b'BRKTAG01'
    b = b[:tag_end - 520] + b[-8:]
    assert b[-50:-42] == b'BRKGEA01'
    end = len(b) - 8 - 42 - 16
    base = 53 + 512 * 48 * 512
    life_end = end - 24 - 62 - 957
    size = struct.unpack_from('<I', b, life_end - 4)[0]
    start = life_end - 4 - size
    life = b[start:life_end - 4]
    assert life[:8] == b'BRKLIF01' and checksum(life[:-8]) == struct.unpack_from('<Q', life, len(life) - 8)[0]
    offset = 25
    n = struct.unpack_from('<H', life, offset)[0]
    offset += 2
    drops = []
    for _ in range(n):
        serial = struct.unpack_from('<I', life, offset)[0]
        stack = struct.unpack_from('<3H', life, offset + 4)
        pos = struct.unpack_from('<3f', life, offset + 10)
        age, delay = struct.unpack_from('<2H', life, offset + 34)
        drops.append({'serial': serial, 'stack': list(stack), 'pos': list(pos), 'age': age, 'delay': delay})
        offset += 38
    n = struct.unpack_from('<H', life, offset)[0]
    offset += 2
    soils = []
    for _ in range(n):
        pos = struct.unpack_from('<3H', life, offset)
        moisture = life[offset + 6]
        dry = struct.unpack_from('<f', life, offset + 7)[0]
        soils.append({'pos': list(pos), 'moisture': moisture, 'dry': dry})
        offset += 11
    n = struct.unpack_from('<H', life, offset)[0]
    offset += 2
    crops = []
    for _ in range(n):
        pos = struct.unpack_from('<3H', life, offset)
        kind, stage = life[offset + 6:offset + 8]
        growth = struct.unpack_from('<f', life, offset + 8)[0]
        crops.append({'pos': list(pos), 'kind': kind, 'stage': stage, 'growth': growth})
        offset += 12
    assert offset == len(life) - 8
    store_end = start
    store_len = struct.unpack_from('<I', b, store_end - 4)[0]
    bag = store_end - 4 - store_len - 20 - AI_BYTES - BAG_BYTES
    assert b[bag:bag + 8] == b'BRKSLOT1'
    stacks = [list(struct.unpack_from('<3H', b, bag + 12 + i * 6)) for i in range(37)]
    totals = {}
    for ident, count, wear in stacks:
        if count:
            totals[ident] = totals.get(ident, 0) + count
    return {
        'hunger_effect': struct.unpack_from('<f', b, len(b) - 54)[0],
        'rng': struct.unpack_from('<I', b, len(b) - 58)[0],
        'stacks': stacks,
        'totals': totals,
        'bag_sha256': hashlib.sha256(b[bag:bag + BAG_BYTES]).hexdigest(),
        'drops': drops,
        'soils': soils,
        'crops': crops,
        'life_enabled': life[8] == 1,
        'health': b[base + 9],
        'food': struct.unpack_from('<I', b, end - 16)[0],
        'player': list(struct.unpack_from('<5f', b, 32)),
        'life_sha256': hashlib.sha256(life).hexdigest(),
    }
