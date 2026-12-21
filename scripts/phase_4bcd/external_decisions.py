"""Supplementary external benchmark. No fitting, calibration or model changes."""
from collections import defaultdict
import csv,json,math,statistics as st
from pathlib import Path
from functools import cache
from rdkit import Chem
import numpy as np
def read(path):
    with open(path) as f:yield from csv.DictReader(f)
@cache
def block(s):
    return Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14]
old=list(read('data/raw/phase_2/6984601/BigSolDB.csv'))
blocks={block(r['SMILES']) for r in old}
papers={r['Source'].strip().lower() for r in old}
src={str(i):(r['SMILES_Solute'],r['Source'].strip().lower()) for i,r in enumerate(read('data/raw/22648301/BigSolDBv2.2.csv'),1)}
d=Path('data/processed/phase_2/final')
base={r['id']:(r['group'],float(r['truth']),float(r['prediction'])) for r in read(d/'blind.csv') if r['model']=='extended' and r['cal']=='false'}
trial={r['id']:float(r['pred']) for r in read('data/processed/phase_4bcd/score.csv') if r['arm']=='16' and r['fold']=='0'}
assert base.keys()==trial.keys()
queries=defaultdict(list)
for r in read('data/processed/phase_4bcd/conditional.csv'):
    if r['cal']=='false' and r['k']=='0':
        i=r['id']
        assert base[i][0]==r['group'] and math.isclose(float(r['truth']),base[i][1],abs_tol=1e-12)
        queries[r['panel']].append(i)
assert len(queries)==2367 and all(len(set(p))==3 for p in queries.values())
strata=defaultdict(dict)
for r in read(d/'fastsolv.csv'):
    i=r['id']
    s,paper=src[i]
    g,y,p=base[i]
    assert abs(y-float(r['truth']))<1e-12
    pred=[float(r['mapped_prediction']),p,trial[i]]
    assert all(map(math.isfinite,pred))
    tags=['matched','possible_v1' if block(s) in blocks or paper in papers else 'outside_v1']
    if r['legacy_block']=='False': tags.append('absent_v2')
    for tag in tags:
        assert i not in strata[tag]
        strata[tag][i]=(g,y,pred)
def paired(groups):
    a=np.array([np.r_[np.sum(v,axis=0),len(v)] for v in groups.values()])
    idx=np.random.default_rng(7391).integers(0,len(a),(2000,len(a)))
    z=a[idx].sum(axis=1)
    delta=(z[:,1:-1]-z[:,0:1])/z[:, -1:]
    return np.quantile(delta,[.025,.975],axis=0).T.tolist()
original=json.load(open('benchmarks/phase_2/fastsolv.json'))
result={}
for tag,rows in strata.items():
    arms=['fastsolv','extended','G19']
    errors,hits,regrets,short= (defaultdict(list) for _ in range(4))
    for g,y,p in rows.values():errors[g].append([abs(y-m) for m in p])
    for panel in queries.values():
        if not all(i in rows for i in panel):continue
        (g,)=set(rows[i][0] for i in panel)
        truth=[rows[i][1] for i in panel]
        orders=[sorted(range(3),key=lambda j:-rows[panel[j]][2][k]) for k in range(3)]
        lost=[max(truth)-truth[o[0]] for o in orders]
        hits[g].append([int(x==0) for x in lost])
        short[g].append([int(max(truth[i] for i in o[:2])==max(truth)) for o in orders])
        regrets[g].append(lost)
    assert len(rows)==original[tag]['n']
    entry={'rows':len(rows),'groups':len(errors),'panels':sum(map(len,hits.values())),'panel_groups':len(hits)}
    entry['excluded_panels']=len(queries)-entry['panels']
    for k,arm in enumerate(arms):
        by_group=[st.mean(r[k] for r in gg) for gg in errors.values()]
        e=[r[k] for gg in errors.values() for r in gg]
        out={'mae':st.mean(e),'rmse':math.sqrt(st.mean(x*x for x in e)),'median':st.median(e),
             'macro':st.mean(by_group),'worst_group':max(by_group),'nonnegative_logx':sum(int(p[k]>=0) for g,y,p in rows.values())}
        if k<2:assert abs(out['mae']-original[tag][arm])<1e-11
        for key,groups in [('hit',hits),('top2',short),('regret',regrets)]:
            out[key]=st.mean(r[k] for gg in groups.values() for r in gg)
        entry[arm]=out
    entry['paired_ci_vs_fastsolv_in_extended_G19_order']={k:paired(v) for k,v in [('mae',errors),('hit',hits),('top2',short),('regret',regrets)]}
    result[tag]=entry
print(json.dumps(result,indent=2,allow_nan=False))
