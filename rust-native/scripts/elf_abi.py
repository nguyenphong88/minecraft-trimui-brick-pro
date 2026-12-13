"""Inspect actual ELF import/version tables, excluding strings in embedded resources."""
import struct
from pathlib import Path


def inspect(path):
    data=Path(path).read_bytes()
    if data[:6]!=b'\x7fELF\x02\x01':raise ValueError('Expected little-endian ELF64')
    machine=struct.unpack_from('<H',data,18)[0]
    if machine!=183:raise ValueError('Expected AArch64')
    shoff=struct.unpack_from('<Q',data,40)[0]
    shsize,shcount,shstrings=struct.unpack_from('<HHH',data,58)
    if shsize!=64 or not 0<shcount<65535:raise ValueError('Unsupported ELF section table')
    if shoff+shsize*shcount>len(data):raise ValueError('Truncated section table')
    sections=[struct.unpack_from('<IIQQQQIIQQ',data,shoff+i*shsize) for i in range(shcount)]

    def body(section):
        offset,size=section[4:6]
        if offset+size>len(data):raise ValueError('Truncated ELF section')
        return data[offset:offset+size]

    def string(table,index):
        if index>=len(table):raise ValueError('ELF string offset out of bounds')
        end=table.find(b'\0',index)
        if end<0:raise ValueError('Unterminated ELF string')
        return table[index:end].decode('ascii')

    names=body(sections[shstrings])
    needed=[];soname=None;required={};defined=[]
    for section in sections:
        name=string(names,section[0]);kind=section[1]
        if kind not in (6,0x6ffffffe,0x6ffffffd):continue
        values=body(section);strings=body(sections[section[6]])
        if kind==6:
            for offset in range(0,len(values),16):
                tag,value=struct.unpack_from('<qQ',values,offset)
                if tag==0:break
                if tag==1:needed.append(string(strings,value))
                if tag==14:soname=string(strings,value)
        elif kind==0x6ffffffe:
            offset=0;seen=set()
            while offset not in seen:
                seen.add(offset)
                version,count,library,aux,next_entry=struct.unpack_from('<HHIII',values,offset)
                if version!=1:raise ValueError('Unknown ELF verneed format')
                library=string(strings,library);required.setdefault(library,[])
                item=offset+aux
                for _ in range(count):
                    _,flags,index,label,next_aux=struct.unpack_from('<IHHII',values,item)
                    required[library].append(string(strings,label))
                    if not next_aux:break
                    item+=next_aux
                if not next_entry:break
                offset+=next_entry
        else:
            offset=0;seen=set()
            while offset not in seen:
                seen.add(offset)
                version,flags,index,count,hashed,aux,next_entry=struct.unpack_from('<HHHHIII',values,offset)
                if version!=1:raise ValueError('Unknown ELF verdef format')
                label,_=struct.unpack_from('<II',values,offset+aux)
                defined.append(string(strings,label))
                if not next_entry:break
                offset+=next_entry
    interpreter=None
    phoff=struct.unpack_from('<Q',data,32)[0]
    phsize,phcount=struct.unpack_from('<HH',data,54)
    if phoff+phsize*phcount>len(data):raise ValueError('Truncated program table')
    for i in range(phcount):
        kind,flags,offset,vaddr,paddr,size,memsize,align=struct.unpack_from('<IIQQQQQQ',data,phoff+i*phsize)
        if kind==3:interpreter=data[offset:offset+size].rstrip(b'\0').decode('ascii')
    glibc=[]
    for versions in required.values():
        for version in versions:
            if version.startswith('GLIBC_') and version[6:].replace('.','').isdigit():
                glibc.append(tuple(map(int,version[6:].split('.'))))
    return {'machine':'AArch64','interpreter':interpreter,'soname':soname,'needed':needed,
        'required_versions':required,'defined_versions':defined,'max_glibc':max(glibc,default=(0,))}


if __name__=='__main__':
    import json,sys
    for name in sys.argv[1:]:
        result=inspect(name);result.pop('defined_versions')
        print(json.dumps({'file':str(name),**result},indent=2))
