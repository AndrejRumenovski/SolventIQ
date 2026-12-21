#!/bin/bash
set -euo pipefail
for f in scripts/phase_4/*.sh;do bash -n "$f";done
.venv/bin/python - <<'PY'
from pathlib import Path
from pypdf import PdfReader
import csv,json,re
for parent in ['reports/phase_4','benchmarks/phase_4','learning/phase_4','commercial/phase_4','research/phase_4','workbench/example']:
    for f in Path(parent).rglob('*'):
        if f.suffix=='.csv':
            data=list(csv.reader(f.open(newline='')))
            assert len(set(map(len,data)))==1,(f,[r for r in data if len(r)!=len(data[0])][:1])
        elif f.suffix=='.json':
            json.loads(f.read_text())
        elif f.suffix in ['.md','.html']:
            for ref in re.findall(r'\]\(([^)]+)\)|(?:src|href)="([^"]+)"',f.read_text()):
                url=''.join(ref).split('#')[0]
                if url and '://' not in url:assert (f.parent/url).exists(),(f,url)
for path,total in [(Path('output/pdf/SolventIQ-Phase-4.pdf'),10),(next(Path('workbench/example/review').glob('*.pdf')),7)]:
    pdf=PdfReader(path)
    assert len(pdf.pages)==total
    for i,p in enumerate(pdf.pages):
        assert len(p.extract_text())>=150,(i,path)
    if total==10:assert len(pdf.pages[-1]['/Annots'])==7
print('Verified Markdown and HTML links, data files, PDF text, pages and references')
PY
sha256sum --quiet -c benchmarks/phase_4/artifacts.sha256
