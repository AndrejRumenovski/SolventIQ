"""Independent overlap screening and paired bootstrap for the archived external predictor."""
import csv,json,statistics
from pathlib import Path
import collections
import numpy as np
from rdkit import Chem
root=Path('data/processed/phase_2/final')
def rows(f):return csv.DictReader(open(f))
old=list(rows('data/raw/phase_2/6984601/BigSolDB.csv'))
block=lambda s:Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14]
blocks={block(s) for s in {r['SMILES'] for r in old}}
docs={r['Source'].lower().strip() for r in old}
source={i:(r['SMILES_Solute'],r['Source'].strip().lower())for i,r in enumerate(rows('data/raw/22648301/BigSolDBv2.2.csv'),1)}
models={int(r['id']):(r['group'],float(r['prediction'])) for r in rows(root/'blind.csv') if r['model']=='extended' and r['cal']=='false'}
cache={s:block(s) for s in {source[i][0] for i in models}}
res=collections.defaultdict(lambda:collections.defaultdict(list))
for r in rows(root/'fastsolv.csv'):
 i=int(r['id']);g,p=models[i];s,d=source[i];y=float(r['truth']);f=float(r['mapped_prediction'])
 known=cache[s] in blocks or d in docs
 for k in ['matched','possible_v1' if known else 'outside_v1','in_v2' if r['legacy_block']=='True' else 'absent_v2']:
  res[k][g].append(abs(y-p)-abs(y-f))
out={}
for k,gg in res.items():
 diffs=[statistics.fmean(v) for v in gg.values()]
 boot=np.random.default_rng(7391).choice(diffs,(2000,len(diffs))).mean(axis=1)
 out[k]=dict(components=len(gg),macro=statistics.fmean(diffs),ci=np.quantile(boot,[.025,.975]).tolist())
Path('benchmarks/phase_2/fastsolv_delta.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')

