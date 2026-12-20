"""Independent reference reconstruction. No model choice, tuning or production use."""
import csv,hashlib,itertools,json,statistics as stats,math
from collections import Counter,defaultdict
from pathlib import Path
from math import log10,ceil
import numpy as np
out=Path(__file__).parent
def read(p):
 with open(p,newline='') as f:yield from csv.DictReader(f)
def records(p):
 with open(p,newline='') as f:
  r=csv.reader(f); next(r)
  yield from r
def write(data):
 (out/'audit_checks.json').write_text(json.dumps(data,indent=2)+'\n')
def fold(s):return int(hashlib.sha256(s.encode()).hexdigest()[:16],16)%5
def connected(rows):
 graph=defaultdict(set)
 for s,d in rows:
  graph[s].add('@'+d);graph['@'+d].add(s)
 group={}
 for s in sorted(k for k in graph if not k.startswith('@')):
  q=[s]
  while q:
   k=q.pop()
   if k in group:continue
   group[k]=s;q.extend(graph[k])
 return {k:v for k,v in group.items() if not k.startswith('@')}
def norm(s):return s.strip().lower()
def assess(v):
 vals=list(v);return dict(n=len(vals),mae=stats.mean(vals),median=stats.median(vals),max=max(vals))
ah=Counter()
for r in read('DATASET_REGISTRY.csv'):
 p=Path(r['path'])
 assert p.stat().st_size==int(r['bytes'])
 with p.open('rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==r['sha256']
 ah['files']+=1;ah['bytes']+=p.stat().st_size
for i in ['22648301','18660057','5970538','15094979']:
 j=json.load(open(f'data/metadata/{i}.json'))
 for v in j['files']:
  with open(f'data/raw/{i}/'+v['key'],'rb') as f:assert hashlib.file_digest(f,'md5').hexdigest()==v['checksum'][4:]
  ah['record_md5_matches']+=1
checks={'archive':dict(ah)}
base='data/raw/22648301/BigSolDBv2.2'
raw=[(r[0],norm(r[12]),r[3],float(r[1]),float(r[4]),r[13]) for r in records(base+'.csv')]
graph=connected({(r[0],r[1]) for r in raw})
checks['pure']=dict(n=len(raw),solutes=len(graph),solvents=len({r[2] for r in raw}),papers=len({r[1] for r in raw}),systems=len({(r[0],r[2]) for r in raw}),article_systems=len({r[:3] for r in raw}),components=len(set(graph.values())))
chem={r['input']:float(r['mw']) for r in read('research/identity/molecule_validation_results.csv') if r['status']=='ok'}
ident={r['raw']:r['std_inchikey'] for r in read('research/identity/independent_reference.csv')}
methods={norm(r[0]) for r in records(base+'_methods.csv') if r[1]=='equilibrium'}
forms=defaultdict(list)
for r in records(base+'_solid_forms.csv'):
 forms[(r[2],norm(r[0]),r[3])].append((r[7],r[8]))
series=defaultdict(set)
for s,d,v,t,x,f in raw:
 if d in methods and forms.get((s,d,f))==[('xrd_before_after','none')] and '.' not in s+v and 0<x<1 and t>0:
  series[s,d,v,f].add((t,x))
def make(cases):
 panels=defaultdict(dict);cal=defaultdict(list);test=defaultdict(list)
 direct=[];control=[];hit=[0,0];mismatch=0;positive=0;err=0
 for (s,d,v,f),pts in cases:
  if len(pts)<5 or len({p[0] for p in pts})<len(pts):continue
  c,cx=min(pts);h,hx=max(pts)
  if h-c<20:continue
  m,mx=min(sorted(pts),key=lambda p:abs(p[0]-(c+h)/2))
  if min(m-c,h-m)<5:continue
  slope=math.log(hx/mx)/(1/h-1/m)
  y=math.log(mx)+slope*(1/c-1/m)
  pred=math.exp(y)
  e=abs(math.log(cx)-y)/math.log(10)
  if fold(graph[s])<2:cal[graph[s]].append(e);continue
  test[graph[s]].append(e)
  control.append(abs(math.log10(cx/mx)))
  direct.append(abs(log10(cx/mx)-(c-m)*log10(hx/mx)/(h-m)))
  q=lambda x:x/(1-x)
  rx=[1-q(a)/q(hx) for a in [cx,mx,pred]]
  panels[s,d,f,c,h][v]=(rx,hx,pred)
 rad=sorted(max(v) for v in cal.values())[ceil(.9*(len(cal)+1))-1]
 valid=0
 charge={k:Counter() for k in ['two_point','bound']}
 qc=Counter()
 for (s,*_),vs in panels.items():
  if len(vs)<3:continue
  valid+=1
  def best(j):return min(vs,key=lambda v:(-vs[v][0][j],v))
  optimum=vs[best(0)][0][0]
  for j in range(2):hit[j]+=vs[best(j+1)][0][0]==optimum
  if '-' in vs:continue
  def moles(v):return 1/vs[v][1]-1
  def unit(v,r):return moles(v)*chem[v]/(chem[s]*r)
  def rbound(v,sign=1):
   x=vs[v][2]*10**(sign*rad)
   return max(0,1-moles(v)*x/(1-x)) if x<vs[v][1] else 0
  def obs(v):return vs[v][0][0]
  if min(map(obs,vs))>0:
   positive+=1;mismatch+=best(0)!=min(vs,key=lambda v:(unit(v,obs(v)),v))
  feasible=[v for v in vs if obs(v)>=.75]
  for policy,z in charge.items():
   fx=lambda v:rbound(v) if policy=='bound' else vs[v][0][2]
   choices=[v for v in vs if fx(v)>=.75]
   z['feasible']+=bool(feasible)
   if not choices:
    z['missed']+=bool(feasible);continue
   z['selected']+=1
   win=min(choices,key=lambda v:(unit(v,fx(v)),v))
   z['violations']+=obs(win)<.75
   if feasible:z['hit']+=obs(win)>=.75 and unit(win,obs(win))==min(unit(v,obs(v)) for v in feasible)
  k=max(1,len(vs)//5)
  qc['checks']+=k
  fail=lambda v:abs(max(obs(v),0)-max(0,vs[v][0][2]))>.05
  qc['large']+=sum(map(fail,vs))
  for method,order in [('low',lambda v:max(vs[v][0][2],0)),('wide',lambda v:rbound(v)-rbound(v,-1))]:
   qc[method]+=sum(map(fail,sorted(vs,key=lambda v:(order(v),v))[:k]))
 a=assess(itertools.chain.from_iterable(test.values()))
 return dict(curve=a,direct_T_mae=stats.mean(direct),control=stats.mean(control),groups=len(test),coverage=stats.mean(max(v)<=rad for v in test.values()),radius=rad,panels=valid,top1_hits=hit,nonplaceholder_positive=positive,winner_conflicts=mismatch,at_75=charge,qc=qc)
checks['P1']=make(series.items())
checks['P1c']=make((k,v) for k,v in series.items() if k[2]!='-')
write(checks)
print(checks,flush=True)
def disjoint(parts):
 result={}
 for label,fn in [('solutes',lambda r:r[0]),('papers',lambda r:r[1]),('std_keys',lambda r:ident[r[0]]),('systems',lambda r:(r[0],r[2]))]:
  values=[{fn(r) for r in p} for p in parts]
  result[label]=[len(a&b) for a,b in itertools.combinations(values,2)]
 return result
def grouped():
 return [defaultdict(list),defaultdict(list)]
parts=[[],[],[]];train=defaultdict(list);evalrows={};cal,test=grouped();blind=[]
for i,r in enumerate(raw,1):
 s,d,v,t,x,f=r
 if s not in chem or v not in chem:continue
 k=min(2,fold(graph[s]))
 parts[k].append(r)
 if k==2:train[v].append(log10(x))
 else:evalrows[i]=(k,graph[s],v,log10(x))
overall=stats.median(itertools.chain.from_iterable(train.values()))
med={k:stats.median(v) for k,v in train.items()}
strict={int(r[0]) for r in records('research/quality/admissible_benchmark_datasets/pure.csv')};se=[];rf_above1=0
for r in read('data/processed/ml/joint_predictions.csv'):
 i=int(r['ordinal']);k,g,v,y=evalrows.pop(i)
 assert k==int(r['part']) and abs(y-float(r['truth']))<1e-9
 b=med.get(v,overall)
 assert abs(b-float(r['solvent']))<1e-9
 err=abs(y-float(r['rf']))
 (test if not k else cal)[g].append(err)
 if not k:
  blind.append(abs(y-b))
  if i in strict:se.append((err,abs(y-b)))
assert len(evalrows)==0
rad=sorted(max(v) for v in cal.values())[ceil(.9*(len(cal)+1))-1]
checks['P2C']=dict(overlap_test_cal_train=disjoint(parts),test_groups=len(test),radius=rad,coverage=stats.mean(max(v)<=rad for v in test.values()),rf=assess(itertools.chain.from_iterable(test.values())),baseline=stats.mean(blind),strict_rf=stats.mean(t[0] for t in se),strict_median=stats.mean(t[1] for t in se))
ridge=[];invalid=0
for r in read('experiments/pure_solvents/predictions.csv'):
 if r['axis']!='joint':continue
 s,d,v,t,x,f=raw[int(r['data_ordinal'])-1]
 assert fold(graph[s])==0 and abs(log10(x)-float(r['observed_logx']))<1e-9
 y=float(r['ridge_T']);ridge.append(abs(log10(x)-y));invalid+=y>=0
checks['P2B']=dict(joint=assess(ridge),unphysical=invalid)
mixdata=list(records('data/raw/18660057/MixtureSolDB.csv'))
edges={(r[0],norm(r[17])) for r in mixdata}
cg=connected(edges|{r[:2] for r in raw})
pairs=defaultdict(set);sweeps=defaultdict(list);overlap=0;endpoint=0;orig={r[:5] for r in raw}
def mixrow(r):
 s=r[0];d=norm(r[17]);t=float(r[1]);x=float(r[2])
 vs=sorted((r[n+2],r[n],float(r[n+4])) for n in (6,7))
 return s,d,t,x,vs
systems=set()
for r in mixdata:
 s,d,t,x,vs=mixrow(r);systems.add((s,vs[0][0],vs[1][0]))
 if r[18]=='True':
  v=next(z[0] for z in vs if z[2]==1);pairs[s,d,v,t].add(x);endpoint+=1
  overlap+=(s,d,v,t,x) in orig and v!='-'
  sweeps[s,d,t,tuple(p[:2] for p in vs),r[12]].append((v,x))
mask={int(r[0]):int(r[1]) for r in records('research/quality/admissible_benchmark_datasets/mixture.csv')}
dups=sum(fold(cg[mixdata[i-1][0]])!=k for i,k in mask.items())
checks['mix']=dict(n=len(mixdata),endpoints=endpoint,endpoint_overlap=overlap,solutes=len({s for s,d in edges}),dois=len({d for s,d in edges}),systems=len(systems),mask_fold_errors=dups)
res=defaultdict(lambda:defaultdict(list));seen=set()
for row in read('experiments/binary_mixtures/conditional_test.csv'):
 i=int(row['ordinal']);r=mixdata[i-1]
 assert i not in seen and mask[i]==0 and r[18]=='False'
 seen.add(i);s,d,t,x,vs=mixrow(r)
 p=sweeps[s,d,t,tuple(z[:2] for z in vs),r[12]];basis=r[12]
 assert len(set(v for v,y in p))==2
 u,v=[log10(next(iter(pairs[s,d,z[0],t]))) for z in vs]
 assert all(len(pairs[s,d,z[0],t])==1 for z in vs)
 y=log10(x);z=float(row['residual_log10_x']);a=vs[0][2]/sum(a[2] for a in vs)
 b=a*u+(1-a)*v;assert abs(b-float(row['log_blend']))<1e-9
 res[basis]['enhance'].append(int(y>max(u,v)+.1))
 res[basis]['correct'].append(int(min(y,z)>max(u,v)+.1))
 res[basis]['baseline'].append(abs(b-y));res[basis]['error'].append(abs(z-y))
for g,d in res.items():checks['mix'][g]=dict(n=len(d['error']),mae=stats.mean(d['error']),baseline=stats.mean(d['baseline']),enhanced=sum(d['enhance']),correct=sum(d['correct']))
scores={r[0]:list(map(float,r[1:7])) for r in records('reports/opportunity_inputs.csv')}
def points(f):
 w=np.array([25,20,20,15,10,10])*f
 return {k:20*sum(w*row)/sum(w) for k,row in scores.items()}
winners=Counter()
for f in itertools.product([.5,1.5],repeat=6):
 z=points(f);winners[max(z,key=z.get)]+=1
checks['decision']=dict(points=points(1),winners=winners)
annual=1000*90+220*125+9000+13500
startup=1400*90+160*125+150*100+15000
commercial={}
for label,*data in records('research/market/assumptions.csv'):
 fee,n,hours,support,sales,win,churn=map(float,data)
 cac=sales*90/win+1000
 service=600+90*support
 unit=fee-service-churn*cac
 capacity=int(500/(support+sales*churn/win))
 full=annual+startup/3
 new=int(500/(support+sales/win))
 commercial[label]=dict(roi=(85*n*hours)/(fee+850)-1,max_fee=85*n*hours/1.25-850,full_break_even=ceil(full/unit) if unit>0 else None,max_sites=capacity,min_fee=service+churn*cac+full/capacity,max_new=new,first_year_net_after_build=new*(fee-service-cac)-annual,first_year_net_including_build=new*(fee-service-cac)-annual-startup)
checks['commercial']=commercial
write(checks)
print(json.dumps({k:v for k,v in checks.items() if k not in ['archive','pure','P1','P1c']}))
shared={ident[r[0]] for r in parts[1]}&{ident[r[0]] for r in parts[2]}
drop={graph[r[0]] for r in parts[1] if ident[r[0]] in shared}
radii=sorted(max(v) for g,v in cal.items() if g not in drop)
checks['alias_sensitivity']=dict(shared_keys=sorted(shared),calibration_rows_affected=sum(ident[r[0]] in shared for r in parts[1]),train_rows_affected=sum(ident[r[0]] in shared for r in parts[2]),dropped_calibration_components=len(drop),remaining_groups=len(radii),new_radius=radii[ceil(.9*(len(radii)+1))-1])
write(checks)
ideal=[]
for r in records(base+'_gamma.csv'):
 t,x,tm,h,xi,lg=map(float,[r[i] for i in (6,7,8,10,13,15)])
 z=h*1000/8.314462618*(1/tm-1/t)
 ideal.append((abs(z-math.log(xi)),abs((z-math.log(x))-lg)))
checks['thermo']=dict(n=len(ideal),max_ln_ideal_err=max(a for a,b in ideal),max_ln_gamma_err=max(b for a,b in ideal))
expected=json.load(open('experiments/transfer/identified/results.json'))
assert abs(checks['P1c']['curve']['mae']-expected['two_point']['mae_logx'])<1e-10
assert checks['P1c']['top1_hits']==[321,321]
assert checks['P1c']['at_75']['two_point']['violations']==50
assert checks['P2C']['overlap_test_cal_train']['papers']==[0,0,0]
assert checks['P2C']['overlap_test_cal_train']['std_keys'][:2]==[0,0]
assert checks['mix']['mask_fold_errors']==0
assert checks['commercial']['reference']['full_break_even']==25
assert checks['thermo']['max_ln_gamma_err']<1e-10
write(checks)
