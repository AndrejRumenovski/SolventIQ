"""Independent external reference only. No SolventIQ training, inference or metrics."""
import csv,time
from pathlib import Path
import numpy as np
import torch
from rdkit import Chem
from solvation_predictor import calculate_solubility as sp, inp
torch.manual_seed(1421)
torch.serialization.add_safe_globals([inp.InputArguments, (np._core.multiarray._reconstruct,'numpy.core.multiarray._reconstruct'),np.ndarray,np.dtype,np.dtypes.Float64DType,np.dtypes.Float32DType,bytes])
start=time.monotonic()
models=sp.load_models(load_h=False,load_solute=False)
for d,models_list,n in [('Gsolv',models.g_models,10),('Saq',models.saq_models,30)]:
    assert len(models_list[2])==n
    for i,m in enumerate(models_list[2]):
        p=Path(sp.__file__).parent/'trained_models'/d/(('model_Gsolv_' if d=='Gsolv' else 'model_')+str(i)+'.pt')
        w=torch.load(p,map_location='cpu',weights_only=True)['state_dict']
        assert set(w)==set(m.state_dict()),(d,i,set(w)^set(m.state_dict()))
        assert all(torch.equal(v,w[k]) for k,v in m.state_dict().items())
print('strict 40 CPU models s',time.monotonic()-start,flush=True)
data=Path('data/processed/phase_2/final')
ids={int(r['id']) for r in csv.DictReader(open(data/'fastsolv.csv'))}
def ok(s):
    m=Chem.MolFromSmiles(s)
    return m and '.' not in s and Chem.GetFormalCharge(m)==0 and all(a.GetSymbol() in 'H B C N O S P F Cl Br I'.split() for a in m.GetAtoms())
xs=[]
for i,r in enumerate(csv.DictReader(open('data/raw/22648301/BigSolDBv2.2.csv')),1):
    if i in ids and float(r['Temperature_K'])==298.15:
        a,b=r['SMILES_Solvent'],r['SMILES_Solute']
        if ok(a) and ok(b):xs.append((i,a,b))
print('rows',len(xs),flush=True)
def predict(z):
    frame=sp.convert_arrays_to_df([r[1] for r in z],[r[2] for r in z])
    res=sp.calculate_solubility(df=frame,models=models,calculate_aqueous=True)
    independent=res.logs_aq_298+(res.gsolv_aq_298-res.gsolv_298)*4184./(8.314*298.*2.303)
    assert np.allclose(res.logs_298_from_aq,independent,rtol=1e-6,atol=1e-5)
    return np.asarray(res.logs_298_from_aq).reshape(-1)
start=time.monotonic()
out=predict(xs)
assert len(out)==len(xs)
print('prediction s',time.monotonic()-start,flush=True)
check=predict(xs[:16])
assert np.allclose(out[:16],check,atol=2e-5,rtol=1e-6), (check,out[:16])
print('repeat max',max(abs(out[:16]-check)))
with open('data/processed/phase_4e/solprop.csv','w') as h:
    w=csv.writer(h)
    w.writerow(['id','logS298'])
    for row,p in zip(xs,out):w.writerow([row[0],p])
