#!/usr/bin/env bash
set -euo pipefail
sha256sum --quiet -c benchmarks/phase_3/package.sha256
sha256sum --quiet -c benchmarks/phase_3/{acquired,results}.sha256
sha256sum --quiet -c reports/phase_2/package.sha256 benchmarks/phase_2/{science,external}.sha256
for item in scripts/phase_3/*.sh;do bash -n "$item";done
.venv/bin/python - <<'PY'
import csv,json,re
from pathlib import Path
from pypdf import PdfReader
paths=[Path(x)/'phase_3' for x in ('reports','benchmarks','research','learning','scripts','experiments')]
for base in paths:
    for f in base.rglob('*.csv'):
        rows=list(csv.reader(f.open(newline='')))
        assert all(len(r)==len(rows[0]) for r in rows),f
    for f in base.rglob('*.json'):
        json.loads(f.read_bytes())
    for f in base.rglob('*.md'):
        for link in re.findall(r'\]\(([^)]+)\)',f.read_text()):
            if '://' not in link:
                assert (f.parent/link.split('#')[0]).exists(),(f,link)
pdf=PdfReader('output/pdf/SolventIQ-Phase-3.pdf')
assert len(pdf.pages)==13
assert all(len(x.extract_text())>250 for x in pdf.pages)
assert sum(len(p.get('/Annots',[])) for p in pdf.pages)>=9
print('Local report links, CSV widths, JSON, selectable pages, sources and pinned evidence passed')
PY
