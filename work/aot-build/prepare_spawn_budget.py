"""Unapplied experiment: six-byte override of the pinned vanilla spawn warmup.

The commercial source JAR stays read-only. Only spawn ticket distance/add/remove,
progress radius and matching completion count change in separate class files. No authentication,
world format, generator, data fixer or player-view-distance method is changed.
This is NOT a runtime acceptance test; a complete world run is still required.
"""
from pathlib import Path
import hashlib,json,struct,zipfile

HERE=Path(__file__).resolve().parent
GAME_SHA='00b5ebbc33e95ea88c1ab80601599c9827e9aa861d93ccc2cfcbbfd996e86263'
CLASS='net/minecraft/server/MinecraftServer.class'

def sha(data):return hashlib.sha256(data).hexdigest()

def method_code(data,wanted_name,wanted_descriptor,expected_major=52):
    """Locate one Code attribute without rewriting the constant pool or frames."""
    def u2(at):return struct.unpack_from('>H',data,at)[0]
    def u4(at):return struct.unpack_from('>I',data,at)[0]
    assert data[:4]==b'\xca\xfe\xba\xbe' and u2(6)==expected_major
    pool={};offset=10;index=1
    while index<u2(8):
        tag=data[offset];offset+=1
        if tag==1:
            size=u2(offset);offset+=2
            pool[index]=data[offset:offset+size].decode('utf-8',errors='replace');offset+=size
        elif tag in [3,4,9,10,11,12,17,18]:offset+=4
        elif tag in [5,6]:offset+=8;index+=1
        elif tag in [7,8,16,19,20]:offset+=2
        elif tag==15:offset+=3
        else:raise ValueError('Unexpected constant-pool tag')
        assert offset<=len(data)
        index+=1
    offset+=6
    interfaces=u2(offset);offset+=2+2*interfaces
    matches=[]
    for kind in ['fields','methods']:
        count=u2(offset);offset+=2
        for _ in range(count):
            name=pool[u2(offset+2)];descriptor=pool[u2(offset+4)]
            attributes=u2(offset+6);offset+=8
            for _ in range(attributes):
                attribute=pool[u2(offset)];length=u4(offset+2);offset+=6
                if kind=='methods' and name==wanted_name and descriptor==wanted_descriptor and attribute=='Code':
                    code_start=offset+8;code_length=u4(offset+4)
                    assert code_length<=length-8
                    matches.append((code_start,code_length))
                offset+=length
                assert offset<=len(data)
    assert len(matches)==1
    return matches[0]

def main():
    source=HERE/'minecraft-input-r14/jars/1.16.5.jar'
    with source.open('rb') as stream:assert hashlib.file_digest(stream,'sha256').hexdigest()==GAME_SHA
    with zipfile.ZipFile(source) as jar:original=jar.read(CLASS)
    start,length=method_code(original,'b','(Laap;)V')
    code=original[start:start+length]
    assert length==289 and code[79:81]==bytes([0x10,11]) and code[92:95]==bytes([0x11,1,185])
    modified=bytearray(original)
    modified[start+80]=3
    modified[start+93:start+95]=struct.pack('>H',25)
    progress_start,progress_length=method_code(original,'l_','()V')
    assert progress_length==51 and original[progress_start+28:progress_start+30]==bytes([0x10,11])
    modified[progress_start+29]=3
    modified=bytes(modified)
    changes=[i for i,(before,after) in enumerate(zip(original,modified)) if before!=after]
    assert len(original)==len(modified) and changes==sorted([progress_start+29,start+80,start+93,start+94])
    assert method_code(modified,'b','(Laap;)V')==(start,length)
    folder=HERE/'spawn-budget-v2';output=folder/'overrides'/CLASS
    output.parent.mkdir(parents=True,exist_ok=True)
    if output.exists():assert output.read_bytes()==modified
    else:output.write_bytes(modified)
    with zipfile.ZipFile(source) as jar:level=jar.read('aag.class')
    level_start,level_length=method_code(level,'a','(Lfx;F)V')
    assert level_length==104
    assert level[level_start+53:level_start+55]==bytes([0x10,11])
    assert level[level_start+76:level_start+78]==bytes([0x10,11])
    patched_level=bytearray(level)
    patched_level[level_start+54]=patched_level[level_start+77]=3
    patched_level=bytes(patched_level)
    level_changes=[i for i,(before,after) in enumerate(zip(level,patched_level)) if before!=after]
    assert len(level)==len(patched_level) and level_changes==[level_start+54,level_start+77]
    level_output=folder/'overrides/aag.class'
    if level_output.exists():assert level_output.read_bytes()==patched_level
    else:level_output.write_bytes(patched_level)
    references=json.loads((HERE/'spawn-budget-experiment/start-ticket-references.json').read_text())
    assert sorted(references)==sorted([CLASS+'::b(Laap;)V','aag.class::a(Lfx;F)V','aag.class::a(Lfx;F)V'])
    evidence={'experiment':'reduce initial/retained spawn ticket distance; not applied to r14',
        'source_game_sha256':GAME_SHA,'class':CLASS,'input_class_sha256':sha(original),
        'output_class_sha256':sha(modified),'method':'MinecraftServer.b(aap):void; official prepareLevels(ChunkProgressListener)',
        'code_attribute_start':start,'code_length':length,'input_code_sha256':sha(code),
        'changed_byte_offsets':changes,'all_other_bytes_identical':True,
        'progress_listener_radius':{'before':11,'after':3,'changed_byte_offset':progress_start+29,
            'reason':'Match the unchanged listener formula to full area49 instead of529; the ticking completion wait is25 instead of441'},
        'server_level_spawn_move':{'class':'aag.class','method':'a(Lfx;F)V; setDefaultSpawnPos',
            'input_class_sha256':sha(level),'output_class_sha256':sha(patched_level),
            'changed_byte_offsets':level_changes,'all_other_bytes_identical':True,
            'reason':'Initial spawn selection and later spawn movement must add/remove the same reduced START ticket'},
        'whole_jar_start_ticket_references':references,'total_changed_bytes':len(changes)+len(level_changes),
        'ticket_distance':{'before':11,'after':3},'ticking_chunks_waited_for':{'before':441,'after':25},
        'derivation':'DistanceManager.c uses ticket level33-distance; ticking/full area side=2*(distance-1)+1; 21^2=441, 5^2=25',
        'bytecode_evidence':['minecraft-server-bytecode.txt','server-level-bytecode.txt','server-chunk-cache-bytecode.txt','distance-manager-bytecode.txt'],
        'compatibility_limit':'Smaller always-ticking spawn area affects farms/entities when the player is away. Player chunk loading/generation and world file format remain unchanged.',
        'next':'Transform after original signed JAR verification using a pinned Java build/study agent; original JAR and its signer metadata remain intact. Native world/movement/save/reload still required.',
        'runtime_status':'NOT TESTED','physical_TG4040':'NOT TESTED'}
    (folder/'provenance.json').write_text(json.dumps(evidence,indent=2))
    print('UNAPPLIED_SPAWN_EXPERIMENT_PREPARED',sha(modified),'CHANGED_BYTES',len(changes)+len(level_changes))

if __name__=='__main__':main()
