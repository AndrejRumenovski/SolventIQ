"""Validate the local dossier without regenerating evidence in place."""
import csv,json,re,statistics
from pathlib import Path
from urllib.parse import unquote
from pypdf import PdfReader
b=Path('benchmarks/phase_4bcd')
d=Path('reports/phase_4bcd')
for f in [*d.glob('*.md'),*Path('learning').glob('phase_4[bcd]/*.md'),Path('learning/PHASE_4BCD_GUIDE.md'),Path('workbench/README.md')]:
    for link in re.findall(r']\(([^)]+)\)',f.read_text()):
        if not link.startswith(('http','#')):
            assert (f.parent/unquote(link.split('#')[0])).exists(),(f,link)
for f in [*d.glob('*.csv'),*b.glob('*.csv'),*Path('.').glob('*_REGISTER.csv')]:
    with f.open() as fobj:
        rows=csv.reader(fobj)
        n=len(next(rows))
        for i,r in enumerate(rows,2):assert len(r)==n,(f,i)
def bad_number(n):
    raise ValueError(n)
for f in b.glob('*.json'):
    json.loads(f.read_text(),parse_constant=bad_number)
for f in ['paired','clean_pairs','release_pairs']:
    with (b/(f+'.csv')).open() as inp:t=list(csv.DictReader(inp))
    assert len(t)==80
    for n in ['22','1000','5000','20000']:
        r=[i for i in t if i['rows']==n]
        assert len({i['sha256'] for i in r})==1
        assert [(i['arm'],int(i['repeat'])) for i in r]==[(a,j) for j in range(10) for a in (['old','new'] if j%2==0 else ['new','old'])]
    def med(arm,key):
        return statistics.median(float(i[key]) for i in r if i['arm']==arm and int(i['repeat']))
    print(f,'20k ms and speedup',med('new','wall_ns')/1e6,med('old','wall_ns')/med('new','wall_ns'))
qa=(b/'qa-final.log').read_text()
parts=qa.split('=== ')[1:]
assert len(parts)==3
for t,n in zip(parts,[14,61,4],strict=True):
    assert sum(map(int,re.findall('test result: ok. ([0-9]+) passed',t)))==2*n
    assert not re.search('test result: FAILED|^error',t,re.M)
log=(b/'package-final.log').read_text()
assert log.count('PDF and JSON verified')==4 and log.count('GUI/CLI equality')==2
p=PdfReader('output/pdf/SolventIQ-Phase-4BCD.pdf')
assert len(p.pages)==14
txt=[' '.join(page.extract_text().split()) for page in p.pages]
for page,strings in {1:['-35.5%','-7.3%'],4:['-.02876','-.00240','71.32%','72.87%'],5:['-.01526'],9:['264.4 ms'],12:['73.70%','54.82%'],13:['>=50%','81.48%']}.items():
    for s in strings:assert s in txt[page-1],(page,s)
print('Local document links, tables, JSON, timing design, tests, GUI evidence and rendered report text passed.')
