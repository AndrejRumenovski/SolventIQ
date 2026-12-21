"""Reference the bundled synthetic experiment, including both rendered profile descriptions."""
from pathlib import Path
from pypdf import PdfReader
from math import isclose
import json, sys
for folder, reciprocal in zip(sys.argv[1:], (False, True),strict=True):
    files=list(Path(folder).glob("Review-*.json"))
    assert files
    for file in files:
        record=json.loads(file.read_text())
        result=record['analysis']
        assert record['project']['synthetic']
        profile='local-reciprocal-logx/1' if reciprocal else 'local-logx/1'
        assert profile==result['core']['curve']==record['model']['id']
        weight=(1/280-1/270)/(1/290-1/270) if reciprocal else .5
        x=.005**(1-weight)*.013**weight
        assert isclose(result['cases'][1]['scenarios'][0]['cold_x'],x,rel_tol=1e-13)
        maximum=(10/.049-10)*.018015
        assert isclose(result['cases'][0]['maximum_charge_kg'],maximum,rel_tol=1e-13)
        doc=PdfReader(file.with_suffix('.pdf'))
        printed=' '.join(p.extract_text() for p in doc.pages)
        assert 'SIMULATED' in printed and '80.81%' in printed
        unit='1/K' if reciprocal else 'K'
        assert printed.count('Local interpolation uses')==1
        assert f'Local interpolation uses log10 x linear in {unit}.' in printed
        assert f'x {x:.7f}' in printed and f'Maximum charge within bounds {maximum:.6f} kg' in printed
        print(file.name,profile,x,maximum,'PDF and JSON verified')
