"""Second calculation path. Same operator, source files, archived model predictions and machine."""
import csv, json, math, sys, hashlib, statistics
from collections import defaultdict
from pathlib import Path
from decimal import Decimal
import numpy as np
from pypdf import PdfReader
D=Path('benchmarks/phase_4')
def read(file):
    with open(file,newline='') as f:yield from csv.DictReader(f)
def near(x,y,eps=1e-11):
    assert abs(float(x)-float(y))<eps,(x,y)
menus=defaultdict(list)
for r in read('data/processed/phase_2/final/menus.csv'):menus[int(r['menu'])].append(r)
assert len(menus)==237
totals=[0]*4
g=defaultdict(lambda:np.zeros(4,dtype=int))
for mid,rows in sorted(menus.items()):
    assert len(set(r['group'] for r in rows))==1
    for row in rows:
        h=float(row['hot_x'])
        m=float(row['mid']);slope=(math.log10(h)-m)/(float(row['ht'])-float(row['mt']))
        prediction=m+slope*(float(row['t'])-float(row['mt']))
        near(prediction,row['direct'])
        def rec(h,c):return max(0,(h-c)/(h*(1-c)))
        near(rec(h,10**prediction),row['pred'])
        near(rec(h,10**float(row['y'])),row['truth'])
    r=max(rows,key=lambda r:float(r['pred']))
    passes=float(r['hot_x'])*10**.05<1 and rec(float(r['hot_x'])*10**.05,10**(float(r['y'])-.05))>=.75
    valid=float(r['truth'])>=.75
    g[int(r['group'])]+=[passes and not valid,passes,passes and valid,any(float(t['truth'])>=.75 for t in rows)]
v=np.array([g[k] for k in sorted(g)])
arm=next(r for r in read(D/'robustness.csv') if r['scenario']=='optimistic')
assert list(v.sum(0))==[int(arm[k]) for k in ('failed','selected','valid','feasible')]
seed=495193
def draw():
    global seed
    seed=(seed*6364136223846793005+1)%(2**64)
    return (seed//(2**32))%len(v)
roll=v[np.array([draw() for _ in range(2000*len(v))]).reshape(2000,-1)].sum(axis=1)
for i,n in ((0,'failure'),(2,'retention')):
    z=np.sort(roll[:,i]/roll[:,i+1])
    near(z[49],arm[n+'_low']);near(z[1949],arm[n+'_high'])
p=defaultdict(dict);cal=defaultdict(dict);groups=[set(),set()]
for r in read('data/processed/phase_3/panels.csv'):
    if r['queries']!='3' or r['method']!='gp':continue
    k=int(r['k']);grp=r['group'];is_cal=r['cal']=='true';groups[is_cal].add(grp)
    e=abs(float(r['score'])-float(r['y']))/float(r['sd'])
    if is_cal:cal[k][grp]=max(cal[k].get(grp,0),e)
    else:p[k].setdefault(r['panel'],[]).append(r)
assert groups[0].isdisjoint(groups[1])
assert len(p[10])==258
for row in read(D/'conditioning.csv'):
    if row['method']!='gp':continue
    k=int(row['k']);errors=[];hit=[];covered=defaultdict(lambda:True);width=[]
    cut=sorted(cal[k].values())[math.ceil(.9*(len(cal[k])+1))-1]
    for i in p[10]:
        q=p[k][i];ids=set(r['id'] for r in q);refs=set(filter(None,q[0]['references'].split('|')))
        assert len(q)==len(ids)==3 and ids.isdisjoint(refs) and len(refs)==k
        assert ids==set(r['id'] for r in p[10][i])
        assert q[0]['references'].split('|')[:k]==p[10][i][0]['references'].split('|')[:k]
        y=np.array([float(r['y']) for r in q]);pred=np.array([float(r['score']) for r in q]);sd=np.array([float(r['sd']) for r in q])
        errors.extend(abs(pred-y));hit.append(y[pred.argmax()]==y.max());width.extend(2*cut*sd)
        covered[q[0]['group']] &= (abs(pred-y)<=cut*sd).all()
    near(np.mean(errors),row['mae']);near(np.mean(hit),row['hit'])
    val=next(v for v in read(D/'width.csv') if int(v['k'])==k and v['stratum']=='all')
    near(np.mean(width),val['width']);near(sum(covered.values()),val['covered_groups'])
fits=0
for r in read(D/'economics.csv'):
    def x(k):return Decimal(r[k])
    cap=Decimal(68)*x('net_hours')*x('campaigns')*x('usage')-85*x('adoption_h')
    near(cap,r['buyer_cap'])
    burden=x('annual_replacement')*(x('sales_h')+x('onboard_h'))+x('support_h')
    seats=600//burden
    cost=Decimal(100)+90*burden+300*x('annual_replacement')
    low=cost+Decimal(596000)/(3*seats)
    near(low,r['provider_floor'],.006)
    fits+=int(low<=x('fee')<=cap)
    assert (low<=x('fee')<=cap)==(r['fee_fits']=='true')
folder=Path(sys.argv[1]);j=json.load(next(folder.glob('*.json')).open())
a=j['analysis'];pdf=PdfReader(next(folder.glob('*.pdf')))
txt=' '.join(p.extract_text() for p in pdf.pages)
assert all('SIMULATED' in z.extract_text() for z in pdf.pages)
assert '80.81%' in txt and 'CONFLICT' in txt and '0.054' in txt
near(a['cases'][0]['scenarios'][0]['dissolved_mol'],190/99)
near(a['cases'][1]['scenarios'][0]['cold_x'],math.sqrt(.005*.013))
for c in a['cases']:
    for fit in c['fits']:
        t,y=np.array(c['points']).T
        m,b=np.polyfit(1/t if fit['inverse'] else t,np.log10(y),1)
        near(m,fit['slope'],1e-8);near(b,fit['intercept'])
    for mass in c['scenarios']:
        near(mass['crystal_mol']+mass['dissolved_mol'],10.)
assert len(a['rows'])==22 and len(a['issues'])==5
print(json.dumps(dict(menu_components=len(g),optimistic=list(map(int,v.sum(0))),bootstrap_samples=len(roll),groups_eval=len(groups[0]),groups_cal=len(groups[1]),fixed_panels=len(p[10]),pricing_matches=fits,pdf_pages=len(pdf.pages),rows=len(a['rows'])),sort_keys=True))

# Confirm every corner is within (0,1) before evaluating the adverse extreme.
for name,sign in [('box_exact',0),('box_optimistic',1)]:
    choices=[]
    for rows in menus.values():
        r=max(rows,key=lambda r:float(r['pred']))
        h=float(r['hot_x'])*10**(.05*sign)
        c=10**(float(r['y'])-.05*sign)
        if max(h,c)*10**.05>=1:continue
        if rec(h/10**.05,c*10**.05)>=.75:choices.append(float(r['truth'])>=.75)
    score=next(z for z in read(D/'robustness.csv') if z['scenario']==name)
    assert len(choices)==int(score['selected']) and sum(choices)==int(score['valid'])
