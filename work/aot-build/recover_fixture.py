"""Recover validated complete metadata/frame records, even from a timed-out fixture.

This does not turn a partial run into a completed fixture or device PASS.
"""
from pathlib import Path
import argparse,base64,hashlib,json,re


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('log',type=Path)
    args=parser.parse_args();source=args.log
    output=source.with_name(source.stem+'-recovered');output.mkdir(exist_ok=True)
    active=None;payload=[];good=[];bad=[];exit_codes=[];joined=False;saved=False;done=False
    with source.open(errors='replace') as stream:
        for line in stream:
            line=line.rstrip('\r\n')
            begin=re.fullmatch(r'(METADATA|FRAME)_BEGIN=([\w.-]+)',line)
            if begin:active=begin.groups();payload=[];continue
            if active:
                if line==active[0]+'_END='+active[1]:
                    kind,name=active
                    try:
                        data=base64.b64decode(''.join(payload))
                        if kind=='METADATA':json.loads(data)
                        elif not data.startswith(b'P6\n'):raise ValueError('Not a PPM')
                    except Exception as error:bad.append({'name':name,'error':str(error)})
                    else:
                        (output/name).write_bytes(data)
                        good.append({'name':name,'size':len(data),'sha256':hashlib.sha256(data).hexdigest()})
                    active=None;payload=[]
                else:payload.append(line)
                continue
            joined=joined or 'AotDemo joined the game' in line
            saved=saved or 'Saving worlds' in line
            done=done or 'MINECRAFT_FIXTURE_DONE' in line
            match=re.search(r'GAME_FIXTURE_EXIT=([^\s]+)',line)
            if match:exit_codes.append(match[1])
    report={'source':str(source),'complete_records':good,'invalid_complete_records':bad,
        'partial_record':None if active is None else active[1],'game_exit':exit_codes,
        'world_joined':joined,'world_save_started':saved,'guest_footer_seen':done,
        'does_not_certify':'Host harness completion, Stock OS or device performance'}
    (output/'recovery.json').write_text(json.dumps(report,indent=2))
    print('VALIDATED_FIXTURE_RECORDS',len(good),'INVALID',len(bad),'FOOTER',done,'GAME_EXIT',exit_codes)


if __name__=='__main__':main()
