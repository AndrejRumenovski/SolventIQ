"""Independent output contract check, excluding the version and additive diagnostics only."""
import json,sys
from pathlib import Path
from pypdf import PdfReader
w=Path(sys.argv[1])
for d in sorted(w.glob('*-old')):
 def read(p):
  obj=json.loads(next(p.glob('*.json')).read_bytes())
  a=obj['analysis']
  del a['version']
  for c in a['cases']:
   c.pop('maximum_charge_kg',None)
   c.pop('inventory_robust',None)
  return obj['project'],a
 newer=d.with_name(d.name[:-3]+'new')
 assert read(d)==read(newer),d
 if '-1-old' in d.name:
  a,b=[PdfReader(next(z.glob("*.pdf"))) for z in [d,newer]]
  for v in [a,b]:
   assert "SIMULATED" in v.pages[0].extract_text() and "80.81%" in ''.join(p.extract_text() for p in v.pages[:3])
   assert 'SIMULATED' in v.pages[-1].extract_text()
  print(d.name,len(a.pages),len(b.pages))
assert len(list(w.glob('*-old')))==40
print("40 default project and scientific results matched. Added diagnostics excluded.")
