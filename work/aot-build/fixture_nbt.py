"""Bounded reader for synthetic level.dat player-position evidence only."""
import gzip,io,math,struct

def read_level(raw):
    with gzip.GzipFile(fileobj=io.BytesIO(raw)) as stream:data=stream.read(8*1024*1024+1)
    if len(data)>8*1024*1024:raise ValueError('Synthetic level too large')
    source=io.BytesIO(data)
    def read(n):
        if n<0 or n>8*1024*1024:raise ValueError('NBT length')
        b=source.read(n)
        if len(b)!=n:raise ValueError('Truncated NBT')
        return b
    def number(fmt):return struct.unpack('>'+fmt,read(struct.calcsize('>'+fmt)))[0]
    def string():return read(number('H')).decode('utf-8',errors='replace')
    def tag(kind,depth=0):
        if depth>64:raise ValueError('NBT nesting')
        formats={1:'b',2:'h',3:'i',4:'q',5:'f',6:'d'}
        if kind in formats:return number(formats[kind])
        if kind==8:return string()
        if kind==7:return read(number('i'))
        if kind==9:
            child=number('B');n=number('i')
            if not 0<=n<=1000000:raise ValueError('NBT list length')
            return [tag(child,depth+1) for _ in range(n)]
        if kind==10:
            result={}
            for _ in range(1000000):
                child=number('B')
                if child==0:return result
                name=string();result[name]=tag(child,depth+1)
            raise ValueError('NBT compound length')
        if kind in [11,12]:
            n=number('i')
            if not 0<=n<=1000000:raise ValueError('NBT array length')
            return read(n*(4 if kind==11 else 8))
        raise ValueError('Unknown NBT tag')
    if number('B')!=10:raise ValueError('Expected NBT root compound')
    string();root=tag(10)
    return root


def player_position(raw):
    root=read_level(raw)
    position=root['Data']['Player']['Pos']
    if len(position)!=3 or not all(isinstance(n,(float,int)) and math.isfinite(n) for n in position):raise ValueError('Invalid player coordinates')
    return [float(n) for n in position]


def level_summary(raw):
    data=read_level(raw)['Data']
    return {'data_version':data.get('DataVersion'),'version_name':data.get('Version',{}).get('Name'),
        'world_seed':data.get('WorldGenSettings',{}).get('seed')}
