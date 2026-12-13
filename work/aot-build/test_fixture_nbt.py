"""Independent standard NBT wire fixtures for the movement acceptance parser."""
import gzip,struct
from fixture_nbt import player_position
def named(kind,name,payload):
    text=name.encode();return bytes([kind])+struct.pack('>H',len(text))+text+payload
def level(position):
    pos=named(9,'Pos',bytes([6])+struct.pack('>i3d',3,*position))
    return gzip.compress(named(10,'',named(10,'Data',named(10,'Player',pos+b'\0')+b'\0')+b'\0'))
assert player_position(level([-12.5,64,7.25]))==[-12.5,64,7.25]
for invalid in [level([float('inf'),64,0]),level([1,2,3])[:-3],gzip.compress(b'\0'),b'not-gzip']:
    try:player_position(invalid)
    except (ValueError,OSError,EOFError,KeyError):pass
    else:raise AssertionError('Invalid position evidence accepted')
print('SYNTHETIC_NBT_PLAYER_POSITION_ENDIAN_CRC_BOUNDS_PASS')
