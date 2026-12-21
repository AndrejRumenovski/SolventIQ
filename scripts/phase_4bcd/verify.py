"""Independent numerical reference using archived Rust predictions, not external replication."""
import csv, math, json, statistics as st
from collections import defaultdict as groups
from pathlib import Path
import numpy as np
B=Path('benchmarks/phase_4bcd')
D=Path('data/processed/phase_4bcd')
P=Path('data/processed/phase_2/final')
def read(p):
 with p.open(newline='') as f: yield from csv.DictReader(f)
def same(a,b):
 assert math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-11),(a,b)
def boot(v):
 # Pooled ratio, resampling all rows of each component together
 d=groups(lambda:np.zeros(2))
 for g,x,w in v:d[g]+=(x,w)
 a=np.array(list(d.values()))
 r=np.random.default_rng(7391).integers(0,len(a),(2000,len(a)))
 z=a[r].sum(axis=1)
 assert np.all(z[:,1]>0)
 return [len(a),a[:,0].sum()/a[:,1].sum(),*np.quantile(z[:,0]/z[:,1],[.025,.975])]
result={}
# Assess both original and newer methods, keeping different model populations separate.
legacy={r['id']:(r['group'],abs(float(r['truth'])-float(r['prediction']))) for r in read(P/'blind.csv') if r['cal']=='false' and r['model']=='extended'}
result['extended']=boot((g,e,1) for g,e in legacy.values())
same(result['extended'][1],0.7249567993500221)
nist=groups(list)
for r in read(P/'nist.csv'):nist[r['paper']].append(abs(float(r['y'])-float(r['direct']))<=float(r['halfwidth']))
assert sum(map(all,nist.values()))==136
result['articles']=boot((g,all(v),1) for g,v in nist.items())
a=groups(list)
for r in read(P/'mixtures.csv'):
 if r['cal']=='false' and r['method'] in ['mass_forest','mole_forest','mass_rk','mole_phase1']:
  y=float(r['y']);p=min(-1e-10,float(r['p_raw']));m=max(float(r['a']),float(r['b']))+0.1
  a[r['method']].append((r['group'],abs(p-y),y>m,p>m))
for k,v in a.items():
 result[k]=boot((g,e,1) for g,e,t,p in v)
 if k.endswith('forest'):
  result[k+'_recall']=boot((g,t and p,t) for g,e,t,p in v)
  result[k+'_precision']=boot((g,t and p,p) for g,e,t,p in v)
same(result['mole_phase1'][1],0.19099465937962218)
same(result['mass_rk'][1],0.20385929443456755)
# Assert no shared fold by DOI, block or component in the published memberships.
parts={r['solute']:r for r in read(Path('benchmarks/phase_2/partitions.csv'))}
assign=iter(read(P.parent/'assignments.csv'));mapping={};pure={}
for scope,path,j in [('pure','22648301/BigSolDBv2.2.csv',12),('mix','18660057/MixtureSolDB.csv',17)]:
 with open('data/raw/'+path) as inp:
  reader=csv.reader(inp);next(reader)
  for i,row in enumerate(reader,1):
   r=next(assign);assert int(r['ordinal'])==i
   if scope=='pure':pure[str(i)]=r['fold']
   doi=row[j].strip().lower().removeprefix('https://doi.org/').removeprefix('doi:').strip()
   for key in [('doi',doi),('block',parts[row[0]]['connectivity']),('g',r['group'])]:
    assert mapping.setdefault(key,r['fold'])==r['fold']
assert next(assign,None) is None
dev={r['id'] for r in read(D/'dev.csv')};assert {pure[i] for i in dev}=={'2'}
score=groups(dict);cal=groups(dict)
for r in read(D/'score.csv'):
 assert r['fold']==pure[r['id']] and r['id'] not in dev
 g=r['group']; arm=r['arm'];e=abs(float(r['truth'])-float(r['pred']))
 if r['fold']=='0':score[arm][r['id']]=(g,e)
 else:cal[arm][g]=max(e,cal[arm].get(g,0))
for k,v in score.items():
 assert v.keys()==legacy.keys()
 result['trial'+k]=boot((g,e,1) for g,e in v.values())
 q=sorted(cal[k].values())[math.ceil(.9*(len(cal[k])+1))-1]
 test=groups(list)
 for g,e in v.values():test[g].append(e<=q)
 assert set(test).isdisjoint(cal[k])
 same(st.mean(map(all,test.values())),json.load(open(B/'score.json'))[k]['bands']['group_coverage'])
result['trial16_minus_A']=boot((g,e-score['0'][i][1],1) for i,(g,e) in score['16'].items())
panels=groups(list)
for r in read(D/'conditional.csv'):
 if r['cal']=='false':panels[int(r['k']),r['panel']].append(r)
for k in [0,1,2,3,5,10]:
 for scope in ['fixed','available']:
  methods=['nearest','gp','half','local','weighted','affine','offset']
  values=groups(list);diag=groups(int)
  for (j,id),v in panels.items():
   if j!=k or (scope=='fixed' and (10,id) not in panels):continue
   assert len(v)==3
   g=v[0]['group'];y=[float(r['truth']) for r in v]
   best=y.index(max(y)); stats={}
   for m in methods:
    pred=[min(-1e-10,float(r[m])) for r in v]
    i=pred.index(max(pred)); hit=y[i]==max(y)
    mae=st.mean(abs(a-b) for a,b in zip(pred,y))
    stats[m]=(mae,hit)
    values[m].append((g,mae,1))
   for m in ['nearest','gp']:
    for ix,key in enumerate(['mae','hit']):
     values['half-'+m+'_'+key].append((g,stats['half'][ix]-stats[m][ix],1))
   values['nearest-gp_hit'].append((g,stats['nearest'][1]-stats['gp'][1],1))
   if k==10 and scope=='fixed':
    near=sorted(y)[2]-sorted(y)[1]<=.1
    diag[f"near={near},nearest={stats['nearest'][1]},gp={stats['gp'][1]}"]+=1
  if diag:result['discordance']=dict(diag)
  for r in read(B/'conditional.csv'):
   if r['scope']==scope and int(r['k'])==k:
    same(st.mean(x for g,x,_ in values[r['method']]),float(r['mae']))
  if scope=='fixed' or k==1:
   result[f'{scope}_{k}']={m:boot(val) for m,val in values.items()}
same(result['available_1']['gp'][1],.45089463714728195)
# Confirmation counts reconstructed from original warm predictions and target.
menus=groups(list)
for r in read(P/'menus.csv'):menus[r['menu']].append(r)
for name,bias,pad in [('optimistic',.05,0.),('box_exact',0.,.05)]:
 invalid=[];retain=[]
 for v in menus.values():
  r=max(v,key=lambda z:float(z['pred']));h=float(r['hot_x'])*10**(bias-pad);c=10**(float(r['y'])-bias+pad)
  yes=h*10**(2*pad)<1 and c<1 and 1-c*(1-h)/(h*(1-c))>=.75
  valid=float(r['truth'])>=.75
  invalid.append((r['group'],yes and not valid,yes))
  retain.append((r['group'],yes and valid,any(float(z['truth'])>=.75 for z in v)))
 result[name]=[boot(invalid),boot(retain)]
same(result['optimistic'][0][1],15/201);same(result['box_exact'][1][1],154/189)
active=groups(dict)
for r in read(D/'checks.csv'):
 if r['budget']=='2' and r['bias']=='exact' and float(r['pad'])==0:
  active[r['policy']][r['menu']]=(r['group'],int(r['hit']=='true'))
result['active_vs_highest']={k:boot((g,h-active['highest'][i][1],1) for i,(g,h) in v.items()) for k,v in active.items()}
traces=groups(dict)
for r in read(D/'profiles.csv'):
 assert r['id'] not in r['anchors'].split('|')
 y=float(r['y']);p=min(-1e-10,float(r['raw']));k=int(r['k'])
 traces[r['basis'],k,r['method']][r['id']]=(r['group'],abs(y-p))
for r in read(B/'profiles.csv'):
 v=traces[r['basis'],int(r['k']),r['method']]
 assert len(v)==int(r['rows'])
 same(st.mean(e for g,e in v.values()),float(r['mae']))
 if r['method']=='spline':
  other=traces[r['basis'],int(r['k']),'segments']
  assert other.keys()==v.keys()
  result[r['basis']+r['k']+'_spline_minus_segments']=boot((g,e-other[i][1],1) for i,(g,e) in v.items())
# Verify both projections without fitting or changing the test population.
for key in ['middle','cold']:
 data=[r for r in read(B/'leeds.csv') if r['task']==key];assert len(data)==16
 for name in ['direct','inverse']:
  errors=[]
  for r in data:
   x=[float(r[i]) for i in ['t1','t2','t']];y=[float(r[i]) for i in ['y1','y2','y']]
   if name=='inverse':x=[1/t for t in x]
   p=np.polyval(np.polyfit(x[:2],y[:2],1),x[2]);same(p,float(r[name]));errors.append(abs(y[2]-p))
  result[key+'_'+name]=st.mean(errors)
# Medians and non-interpolated observed tails, excluding paired warmup.
times=groups(list)
for r in read(B/'paired.csv'):
 if int(r['repeat'])>0:times[r['rows'],r['arm']].append(r)
kernels=groups(list)
for r in read(B/'kernels.csv'):kernels[r['kernel'],r['n'],r['threads']].append(float(r['ns'])/1e6)
def summary(v):return [min(v),st.median(v),max(v),st.pstdev(v)]
result['timing']={n+a:{i:summary([float(r[i])*scale for r in v]) for i,scale in [('wall_ns',1e-6),('peak_kib',1.),('analysis_us',.001),('snapshot_us',.001),('export_us',.001)]} for (n,a),v in times.items()}
result['kernels']={'/'.join(k):summary(v) for k,v in kernels.items()}
result['gpu']={k:st.median(float(r[k])*1000 for r in read(B/'gpu.csv')) for k in ['cpu_s','setup_s','gpu_copy_s','gpu_resident_s']}
print(json.dumps(result,indent=2,allow_nan=False))
