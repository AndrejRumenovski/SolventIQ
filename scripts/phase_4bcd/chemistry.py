"""External descriptor and worksheet checks, separate from Rust production code."""
from rdkit import Chem
from rdkit.Chem import Descriptors,rdMolDescriptors as mol
from pathlib import Path
from functools import lru_cache
import csv,json,collections,openpyxl,math
@lru_cache(None)
def key(s):
 m=Chem.MolFromSmiles(s)
 if m:return Chem.MolToInchiKey(m).split('-')[0]
def rows(name):
 with open(name) as f:yield from csv.DictReader(f)
v=json.load(open('data/processed/phase_2/features.json'))
deltas=collections.defaultdict(list)
for s,e in v.items():
 m=Chem.MolFromSmiles(s)
 assert m is not None
 for label,raw,ref in zip(['mw','heavy','donors','acceptors','tpsa_sp','logp','rotors','charge'],e['descriptors'],[Descriptors.MolWt(m),m.GetNumHeavyAtoms(),mol.CalcNumHBD(m),mol.CalcNumHBA(m),mol.CalcTPSA(m,includeSandP=True),Descriptors.MolLogP(m),mol.CalcNumRotatableBonds(m),Chem.GetFormalCharge(m)]):
  deltas[label].append(abs(raw-ref))
solute=set();pairs=set()
for p in ['data/raw/22648301/BigSolDBv2.2.csv','data/raw/18660057/MixtureSolDB.csv']:
 for r in rows(p):
  s=key(r['SMILES_Solute']);solute.add(s)
  if 'SMILES_Solvent' in r:pairs.add((s,key(r['SMILES_Solvent'])))
sheet=list(openpyxl.load_workbook('data/raw/phase_4bcd/leeds.xlsx',read_only=True,data_only=True)['Tc,l & Te'].values)
exposure=collections.Counter()
for r in rows('benchmarks/phase_4bcd/leeds.csv'):
 carbon=int(r['carbon']);s=key('C'*carbon)
 ix=4 if r['solvent']=='Cc1ccccc1' else 9
 start=next(i for i,v in enumerate(sheet) if v[3]=='C'+str(carbon))
 a=sorted((float(v[ix+3])+273.15,math.log10(float(v[ix]))) for v in sheet[start:start+5])
 assert len({z[0] for z in a})==5
 for suffix,i in zip(['','1','2'],[2,0,4] if r['task']=='middle' else [0,2,4]):
  assert abs(float(r['t'+suffix])-a[i][0])<1e-9 and abs(float(r['y'+suffix])-a[i][1])<1e-9
 if r['task']=='cold':exposure[str((s in solute,(s,key(r['solvent'])) in pairs))]+=1
print(json.dumps(dict(leeds_exposure_solute_pair=exposure,descriptor_checks={k:dict(n=len(a),mean=sum(a)/len(a),max=max(a),above_tolerance=sum(x>(.05 if k=='mw' else 1e-6) for x in a)) for k,a in deltas.items()}),indent=2))
