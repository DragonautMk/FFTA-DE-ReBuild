"""Prove six EUR OBJ calls independently against the current dataset."""
from argparse import Namespace
import hashlib
import json
import os
from pathlib import Path
from runpy import run_path
import shutil
import struct
import sys
import tomllib

SCRIPT = Path(__file__).resolve()
ROOT = SCRIPT.parents[2]
explore = run_path(str(ROOT / 'stage/e681-validation/explore.py'))
base = run_path(str(ROOT / 'stage/e668-validation/proof.py'))
previous = run_path(str(ROOT / 'stage/e677-validation/proof.py'))
ROM, ROM_HASH, WINE_ROOT, WINESERVER = (
    explore[k] for k in ('ROM', 'ROM_HASH', 'WINE_ROOT', 'WINESERVER'))
CLI = ROOT / 'stage/e694-validation/build/target/validation/units/e694-link-strings-windows-build-aw1upl4p/work/bin/recomp.exe'
CLI_HASH = '7898c71c21a794954a609330e10266ee151cda7a64965c479e34f3a886278d2b'
MANIFEST_HASH = '06d66841760dfbeac7d8c17c2983695d8d145f630129464c539b894574c4f369'
STAGE = ROOT / 'stage/e694-validation/staging/target/validation/units/e694-e398-stage-nqsk2nm5'
sys.path.insert(0, str(ROOT / 'scripts'))
from stage_proof import current_dataset

def inputs():
    assert digest(CLI) == CLI_HASH
    return current_dataset(STAGE, MANIFEST_HASH, 'e398-d397')
passed, save, run_unit, win, wine, digest = (
    explore[k] for k in ('passed', 'save', 'run_unit', 'win', 'wine', 'digest'))
BASE, LINE = 0x08000000, explore['LINE']
READERS = [
    ('e677-eur-remaining-obj-readers-wine-1ch9tm3t',
     '0bda6c0a73f39486aa61a846490456ded34bba0e8cd9cba620cf4d28b91c1bbb',
     'ca8e9fb556e5b151ae738b618362e9e8022d595d20e5ce2b18fcad888cc0260e'),
    ('e681-eur-remaining-obj-readers-wine-m0g5z0l_',
     '1fe57343c54f81cd75d3d1424500e39851f014b14339483706c7053bd0f71ddc',
     '7c45951ffc9e53dfb524166a805924bc5d6b7b95955c3c057396ad2df779029f'),
    ('e681-eur-obj-producer-context-wine-jdqje499',
     '9034eb9b0bffed566155a3caa7ceeda50fd08260fe4f72a2039776cbca378e9a',
     '37399f9a208c9bd27b271889a4281fdde58517b0af030d121258b34f06330d4b'),
]
CALLS = (0x0e262a, 0x0e3098, 0x0f3960, 0x103400, 0x10ea64, 0x1118c6)
KNOWN = (0x0e7656,0x0e7812,0x1021b0,
         0x0e4b06,0x0e4d98,0x0e50a6,0x0e547c,0x0e5ad6,0x0e5dc8,0x109978,0x109a2c,
         0x0e6dfe,0x0e7004,0x0e7090,0x0e7f9a,0x0e99ca,0x0ea304,0x0ebd48,0x0ec176,
         0x0fe408,0x0fea06,0x10261a,0x109110,0x109e98,0x10bd80,0x11a8c8,0x11aa3e)
LITERALS = {0x0f3950:(0x0f3a28,0x39ebdc), 0x1118ba:(0x1118ec,0x3a7850),
            0x103384:(0x10343c,0x14d7c8), 0x10ea16:(0x10eaac,0x14d8fc)}
NEW = [(0x0f3a28,0x0f3a2c,'residual-obj-reader-literals'),
       (0x1118ec,0x1118f0,'residual-obj-reader-literals'),
       (0x14d908,0x14d90c,'residual-obj-pointer-directories'),
       (0x39ebdc,0x39ebf4,'residual-obj-descriptors'),
       (0x3a33b0,0x3a33e0,'residual-obj-descriptors'),
       (0x3a6d6c,0x3a6d9c,'residual-obj-descriptors'),
       (0x3a7850,0x3a7898,'residual-obj-descriptors')]
PRIOR = [(0x10343c,0x103440),(0x10eaac,0x10eab0),
         (0x14d7c8,0x14d7d0),(0x14d8fc,0x14d908)]
CHILDREN = {
    0x6b551c:(0x6b5828,20,100,3,42),
    0x6bcc40:(0x6bdde6,110,622,8,155),
    0x6c5268:(0x6c5430,22,43,2,48),
    0x6cbba4:(0x6cbcf4,13,30,5,40),
}
ROWS = {0x39ebdc:(0x6bcc40,5), 0x3a33b0:(0x6c5268,0), 0x3a33c8:(0x6c5268,1),
        0x3a6d6c:(0x6cbba4,1), 0x3a6d84:(0x6cbba4,0),
        0x3a7850:(0x6b551c,1), 0x3a7868:(0x6b551c,2), 0x3a7880:(0x6b551c,0)}


def trace(rom):
    operations = {}
    for name, result_sha, text_sha in READERS:
        unit = WINE_ROOT / 'target/validation/units' / name
        assert passed(unit/'unit-result.json')['wine_server_drained']
        assert digest(unit/'evidence/result.json') == result_sha
        assert digest(unit/'evidence/readers.txt') == text_sha
        for line in (unit/'evidence/readers.txt').read_text().splitlines():
            if match := LINE.fullmatch(line):
                pc, value = int(match[1],16)-BASE, int(match[2],16)
                assert value == struct.unpack_from('<H',rom,pc)[0]
                if pc in operations: assert operations[pc] == value
                operations[pc] = value
    for pc in CALLS:
        assert pc in operations and base['call'](rom,pc)==0x0d9ba8
    for pc,(pool,target) in LITERALS.items():
        assert pc in operations and base['literal'](rom,pc)==pool
        assert struct.unpack_from('<I',rom,pool)[0]==BASE+target
    signatures = {
        0x0e2616:(0x2203,0x9200,0x1c32,0x3210,0x9201,0x3210,0x9202),
        0x0e3082:(0x2202,0x9200,0x1c32,0x320c,0x9201,0x3228,0x9202),
        0x0f3930:(0x2401,), 0x0f3948:(0x9400,),
        0x103384:(0x482d,0x6841,0x6800,0x9005,0x9106),
        0x1033cc:(0x2700,), 0x1033da:(0x2701,), 0x1033e4:(0x2201,0x9200),
        0x10ea14:(0xa905,0x4825,0xc82c,0xc12c,0x6800,0x6008),
        0x10ea48:(0x2501,0x9500), 0x10ea52:(0x79a2,0x0092,0x446a,0x3214,0x6812,0x9202),
        0x111828:(0x7a77,0x2f03,0xd179), 0x1118b2:(0x9700,),
    }
    for pc,expected in signatures.items():
        assert tuple(operations[pc+2*i] for i in range(len(expected))) == expected, hex(pc)
    return len(operations)


def children(rom):
    half=lambda p:struct.unpack_from('<H',rom,p)[0]
    result=[]; ranges={}
    for root,expected in CHILDREN.items():
        end, lists_n, objects_n, sequences_n, frames_n = expected
        assert half(root)==12
        seq=root+half(root+2)
        le,lists=previous['directory'](rom,root+4,seq,6)
        assert 0<=seq-le<=2 and not any(rom[le:seq])
        actual_end,sequences=previous['directory'](rom,seq,end,2)
        for off,n in sequences:
            assert all(rom[off+2+2*i]<len(lists) for i in range(n))
        assert (actual_end,len(lists),sum(n for _,n in lists),len(sequences),sum(n for _,n in sequences))==expected
        spans=[(root,end)] if le==seq else [(root,le),(seq,end)]
        ranges[f'child-{root:06x}']=spans
        result.append(dict(root=root,end=end,lists=lists_n,objects=objects_n,sequences=sequences_n,frames=frames_n,spans=spans))
    assert tuple(sum(r[k] for r in result) for k in ('lists','objects','sequences','frames')) == (165,795,18,285)
    return result,ranges


def decode(rom):
    word=lambda p:struct.unpack_from('<I',rom,p)[0]
    assert tuple(word(0x14d7c8+4*i)-BASE for i in range(2)) == (0x3a33b0,0x3a33c8)
    assert tuple(word(0x14d8fc+4*i)-BASE for i in range(4)) == (0x3a6d84,0x3a6d6c,0x3a6d6c,0x3a6d84)
    descriptor=struct.Struct('<I10H'); rows=[]
    for offset,(root,selection) in ROWS.items():
        record=descriptor.unpack_from(rom,offset)
        assert descriptor.pack(*record)==rom[offset:offset+24]
        assert record[0]==BASE+root and record[1]==selection and selection<CHILDREN[root][3]
        rows.append(dict(offset=offset,root=root,sequence=selection))
    return rows


def audit(work,rom,manifest,child_ranges):
    banks={'new':[(a,b) for a,b,_ in NEW], 'prior':PRIOR, **child_ranges}
    plan=dict(schema=1,source_rom_sha256=ROM_HASH,source_rom_size=len(rom),profile='europe',
              banks=[dict(id=k,ranges=[dict(offset=a,length=b-a) for a,b in spans]) for k,spans in banks.items()])
    save(work/'bank-plan.json',plan)
    raw=wine(CLI,work,'ownership.log',['rom-data','audit-ownership',win(manifest),win(work/'bank-plan.json')])
    result=json.loads(raw[raw.index('{'):raw.rindex('}')+1]);assert result['manifest_sha256']==MANIFEST_HASH
    total=sum(b-a for spans in banks.values() for a,b in spans)
    assert result['distinct']['planned_bytes']==total
    assert result['distinct']['unowned_bytes']==204 and result['distinct']['owned_bytes']==total-204,result['distinct']
    for bank in result['banks']:
        assert all(bool(segment['owners'])==(bank['id']!='new') for segment in bank['segments']),bank['id']
    save(work/'ownership.json',result)
    return [dict(offset=a,length=b-a,role=role,sha256=hashlib.sha256(rom[a:b]).hexdigest()) for a,b,role in NEW],total


def check():
    work=Path(os.environ['FFTA_VALIDATION_WORK']);manifest=inputs();rom=ROM.read_bytes()
    assert hashlib.sha256(rom).hexdigest()==ROM_HASH
    count=trace(rom); descendants,child_ranges=children(rom);rows=decode(rom)
    ranges,total=audit(work,rom,manifest,child_ranges)
    assert sum(row['length'] for row in ranges)==204 and len(ranges)==7
    shutil.copyfile(SCRIPT,work/'proof.py')
    save(work/'result.json',dict(status='PASS',profile='europe',source_rom_sha256=ROM_HASH,
        manifest_sha256=MANIFEST_HASH,attested_halfwords=count,static_calls=4,ram_calls=2,rows=rows,children=descendants,
        child_totals=dict(lists=165,objects=795,sequences=18,frames=285),planned_bytes=total,new_ranges=ranges,
        ram_inputs=[dict(call=0x0e262a,context_offset=0x20,count=3),dict(call=0x0e3098,context_offset=0x34,count=2)],
        complete_census='pending',live_index_domains='pending',ordinary='pending',translated='pending',linux='pending',usa='pending'))


def drive():
    manifest=inputs();meta=tomllib.loads(manifest.read_text());rom=ROM.read_bytes()
    _,child_ranges=children(rom); planned=PRIOR+[span for spans in child_ranges.values() for span in spans]
    owners={item['id'] for item in meta['resources'] for s in item['sources']
            if any(s['offset']<b and s['offset']+s['length']>a for a,b in planned)}
    files=[]
    for item in meta['resources']:
        if item['id'] in owners:
            path=manifest.parent/item['path'];assert digest(path)==item['sha256'];files.append(path)
    assert 'graphics.physical-compact-obj-banks' in owners and len(files)==len(owners)
    reader_files=[WINE_ROOT/'target/validation/units'/name/rel
                  for name,_,_ in READERS for rel in ('unit-result.json','evidence/result.json','evidence/readers.txt')]
    protected=[SCRIPT,ROOT/'stage/e681-validation/explore.py',ROOT/'stage/e670-validation/validate.py',
               ROOT/'stage/e677-validation/proof.py',ROOT/'stage/e668-validation/proof.py',
               ROOT/'scripts/stage_proof.py',ROOT/'scripts/stage_validation.py',
               ROM,CLI,manifest,STAGE/'unit-result.json',STAGE/'evidence/result.json',*files,*reader_files]
    unit=run_unit(Namespace(name='e681-eur-six-obj-source-e398-wine',protect=list(map(str,protected)),
        result=['result.json'],evidence=['proof.py','bank-plan.json','ownership.json','ownership.log'],
        env=[],wine=False,wine_host=True,wineserver=WINESERVER,timeout=720,min_free_gib=0,reserve_gib=0,
        space_exception='User requested no disk-space floor for European validation.',
        keep_work=None,keep_path=[],keep_reason=None,keep_hot=None,
        command=['/usr/bin/env','WINEDLLOVERRIDES=winemenubuilder.exe=d;winebth.sys=d',sys.executable,str(SCRIPT),'check']),root=WINE_ROOT)
    assert passed(unit/'unit-result.json')['wine_server_drained']
    print('Wine source proof:',unit)


if __name__=='__main__':
    if sys.argv[1:]==['check']:
        check()
    else:
        assert len(sys.argv)==1
        drive()
