"""Independent test reference. No training. Read frozen Rust traces and original observations."""
import hashlib,csv,math,json,collections,statistics
from pathlib import Path
import numpy as np
from rdkit import Chem,rdBase
D=Path('data/processed/phase_2')
T=D/'final'
B=Path('benchmarks/phase_2')
O=B/'final'
def rows(p):
 with open(p) as f: yield from csv.DictReader(f)
def load(p):
 with open(p) as f:return json.load(f)
def raw(p):
 with open(p) as f:
  r=csv.reader(f);next(r);yield from r
def check(a,b,tol=1e-10):
 assert abs(a-b)<tol,(a,b)
def hash64(s):return int.from_bytes(hashlib.sha256(s.encode()).digest()[:8],'big')
def doi(s):return s.strip().lower().removeprefix("https://doi.org/").removeprefix("doi:").strip()
mean=statistics.fmean
log=math.log10
g=collections.defaultdict(set)
keys={r['solute']:r for r in rows(B/'partitions.csv')}
blocks={s:Chem.MolToInchiKey(Chem.MolFromSmiles(s)) for s in keys}
assert all(k==keys[s]['standard_key'] for s,k in blocks.items())
assert hashlib.sha256((D/'assignments.csv').read_bytes()).hexdigest()==(B/'split.sha256').read_text().strip()
docs={};panels={};groups={};raw_y={};cond={};mix={};assignment=iter(rows(D/'assignments.csv'))
for name,path,j in [('pure','22648301/BigSolDBv2.2.csv',12),('mixture','18660057/MixtureSolDB.csv',17)]:
 for i,r in enumerate(raw('data/raw/'+path),1):
  s=r[0];p=doi(r[j]);k=blocks[s][:14]
  g[k].add(p);g[p].add(k);docs.setdefault(p,len(docs))
  a=next(assignment);group=int(a['group'])
  assert a['scope']==name and i==int(a['ordinal']) and a['fold']==keys[s]['fold'] and group==int(keys[s]['component'])
  groups.setdefault(p,group);assert groups[p]==group
  if name=='pure':
   pn=panels.setdefault((p,s,r[13]),len(panels));cond[i]=(pn,float(r[1]),r[3],docs[p],s,group)
   raw_y[i]=log(float(r[4]))
  else:mix[i]=(log(float(r[2])),group,r[12],s,p,r[8],r[9],float(r[1]),float(r[10]),float(r[11]))
assert next(assignment,None) is None
seen=set();components=0
for k in g:
 if k in seen:continue
 walk=[k];cc=set()
 while walk:
  v=walk.pop()
  if v in cc:continue
  cc.add(v);walk.extend(g[v]-cc)
 seen.update(cc);rep=min(cc-docs.keys())
 assert len({groups[q] for q in cc if q in docs})==1
 for s,r in keys.items():
  if blocks[s][:14] in cc:
   assert r['representative']==rep and int(r['fold'])==hash64('SIQ2/v1/'+rep)%5
 components+=1
out=dict(components=components,publications=len(docs),raw_solutes=len(keys),rdkit=rdBase.rdkitVersion,assignments=len(raw_y)+len(mix))
flags=collections.Counter()
by=collections.defaultdict(list)
for r in rows(D/'flags.csv'):
 for k,v in r.items():
  if v=='true':flags[k]+=1
 if all(r[a]=='false' for a in ['transition','incompatible_temperature','degradation_possible']) and r['broad']=='true':
  i=int(r['ordinal']);by[cond[i][:2]].append(i)
out['flags']=dict(flags)
base={};scores=collections.defaultdict(list)
for r in rows(T/'blind.csv'):
 i=int(r['id']);check(float(r['truth']),raw_y[i]);assert int(r['group'])==cond[i][-1]
 if r['cal']=='false':
  assert keys[cond[i][4]]['fold']=='0'
  p=float(r['prediction']);scores[r['model']].append(abs(raw_y[i]-p))
  if r['model']=='blend':base[i]=p
for k,x in scores.items():check(mean(x),load(O/'blind.json')[k]['mae'])
out['blind_mae']={k:mean(x) for k,x in scores.items()}
ff=load(D/'features.json')
def prior(i,j):
 a,b=(ff[cond[t][2]] for t in (i,j));d=sum(((x-y)/s)**2 for x,y,s in zip(a['descriptors'],b['descriptors'],[100,7,1,2,40,2,3,1]))
 pairs=list(zip(a['fingerprint'],b['fingerprint']))
 jac=sum((x&y).bit_count() for x,y in pairs)/max(1,sum((x|y).bit_count() for x,y in pairs))
 return .42+.19*math.exp(-.22*d)+.09*jac
trace={}
for r in rows(T/'learning.csv'):
 if r['policy']=='integrated' and r['method']=='kriging' and r['cal']=='false':
  trace[int(r['panel']),int(r['k']),int(r['id'])]=float(r['p'])
def order(i):
 p,t,b,d,*_=cond[i]
 return hash64(f'shot7391/{d}/{p}/{str(t).removesuffix(".0")}/{b}')
tested=0;largest=0.;curve=collections.defaultdict(list)
for (pn,temp),pool in by.items():
 if len(pool)<4 or pool[0] not in base:continue
 pool.sort(key=order)
 if (pool[0],0,pool[0]) not in trace:continue
 c=np.array([[prior(i,j) for j in pool] for i in pool]);n=len(pool);jj=[]
 for k in range(min(n-3,10)+1):
  a=c[np.ix_(jj,jj)]+np.eye(k)*.0324
  gain=np.linalg.solve(a,c[jj,:]).T
  cov=c-gain@c[jj,:]
  y= np.array([base[i] for i in pool])+gain@np.array([raw_y[pool[j]]-base[pool[j]] for j in jj])
  if k in (0,1,2,3,5,10):
   for j,i in enumerate(pool[:3]):
    p=min(-1e-10,y[j]);e=abs(p-trace[pool[0],k,i]);largest=max(e,largest);tested+=1
    assert e<1e-8,(pool[0],i,k,p,e)
    curve['available',k].append(abs(raw_y[i]-p))
    if n>=13:curve['fixed',k].append(abs(raw_y[i]-p))
  if k<n-3:jj.append(max((j for j in range(3,n) if j not in jj),key=lambda j:sum(cov[:3,j]**2)/(cov[j,j]+.0324)))
assert tested==len(trace),(tested,len(trace))
for r in rows(O/'learning.csv'):
 if r['policy']=='integrated' and r['model']=='kriging':check(mean(curve[r['population'],int(r['k'])]),float(r['mae']))
out['gp']={'checked':tested,'max_error':float(largest)}
print('GP',out['gp'],flush=True)

def ci(d):
 x=np.array([mean(v) for v in d.values()])
 y=np.random.default_rng(317221).choice(x,(2000,len(x))).mean(axis=1)
 return [len(x),mean(x),*np.quantile(y,[.025,.975]).tolist()]
mm=collections.defaultdict(dict);zseen=set();ends=collections.defaultdict(set)
for i,(y,q,b,s,p,u,v,t,z,h) in mix.items():
 if z==1 or h==1:ends[s,p,t,u if z==1 else v].add(y)
for r in rows(T/'mixtures.csv'):
 if r['cal']=='true':continue
 i=int(r['id']);m=r['method'];y,q,b,s,p,u,v,t,z,h=mix[i]
 assert keys[s]['fold']=='0' and int(r['group'])==q and m.split('_')[0]==b
 check(y,float(r['y']));a,bb=map(float,(r['a'],r['b']))
 if u>v:u,v=v,u;z,h=h,z
 check(z/(h+z),float(r['z']),1e-8)
 for k,f in ((u,a),(v,bb)):
  assert len(ends[s,p,t,k])==1
  check(f,next(iter(ends[s,p,t,k])))
 key=(m,r['sweep'],r['z']);assert key not in zseen;zseen.add(key)
 mm[m][i]=(abs(y-min(-1e-10,float(r['p_raw']))),y>max(a,bb)+.1,r['event']=='true',q)
mb=load(O/'mixtures.json');out['mixture_deltas']={}
for m,d in mm.items():
 check(mean(v[0] for v in d.values()),mb[m]['regression']['mae'])
 assert sum(int(v[1] and v[2]) for v in d.values())==mb[m]['tp']
 b=m.split('_')[0];control=mm[b+('_one_constant_excess' if '_one_' in m else '_phase1')]
 assert d.keys()==control.keys()
 pairs=collections.defaultdict(list)
 for i,(e,_,_,group)in d.items():pairs[group].append(e-control[i][0])
 out['mixture_deltas'][m]=ci(pairs)
data=collections.defaultdict(list)
for r in rows(D/'external.csv'):
 assert doi(r['doi']) not in docs
 data[r['id']].append(r)
bad=set();papers=set();err=[];unk=set();ext=load(O/'external.json')['all']
for k,v in data.items():
 v.sort(key=lambda a:float(a['T']))
 t,h=float(v[0]['T']),float(v[-1]['T']);paper=v[0]['doi'];papers.add(paper)
 if v[0]['solute'][:14] not in g:unk.add(k)
 mid=min(v,key=lambda a:abs(float(a['T'])-(t+h)/2));m=float(mid['T']);s=log(float(mid['x']))
 p=s+(t-m)/(h-m)*(log(float(v[-1]['x']))-s);e=abs(p-log(float(v[0]['x'])));err.append(e)
 if e>ext['q']*(1+(m-t)/20):bad.add(paper)
check(mean(err),ext['direct']['mae']);check(1-len(bad)/len(papers),ext['article_coverage'])
out['nist']={'mae':mean(err),'missed_articles':len(bad),'papers':len(papers),'unseen_connectivity':len(unk)}
cool=load(O/'cooling.json');menus=collections.defaultdict(list)
solvent_ratio=collections.defaultdict(list)
for r in rows(T/'menus.csv'):
 a,b,c,d,m,h,y,p=map(float,(r['t'],r['mt'],r['ht'],r['mid'],r['mass'],r['hot_x'],r['y'],r['direct']))
 check(y,raw_y[int(r['row'])]);check(p,d+(log(h)-d)*(a-b)/(c-b))
 def rec(y):return max(0,1-(1-h)/h/(10**(-y)-1)) if y<0 else 0
 check(rec(p),float(r['pred']));check(rec(y),float(r['truth']))
 solvent_ratio[r["menu"]].append((1-h)/h)
 menus[r['menu']].append((m,rec(y),rec(p),p,1+(b-a)/20))
for method,margin in [('raw',0),('m05',.05),('m10',.10),('bound',0)]:
 count=fail=feas=0;reg=[]
 for menu in menus.values():
  ok=[m/y for m,y,*_ in menu if y>=.75];feas+=bool(ok)
  # Raw and fixed margin use the same forecasts. Bound needs reconstructed solvent ratio.
  cand=[]
  for i,(m,y,p,z,scale) in enumerate(menu):
   if method=='bound':
    if p==0:continue
    solvent=(1-p)*(10**(-z)-1);z+=scale*cool['radius'];p=1-solvent/(10**(-z)-1) if z<0 else 0
   if p>=.75+margin:cand.append((m/p,i))
  if cand:
   count+=1;m,y,*_=menu[min(cand)[1]];fail+=y<.75
   if y>=.75:reg.append(m/y-min(ok))
 c=cool['screens']['1_0.75_'+method]
 assert (count,fail,feas)==(c['selected'],c['violations'],c['feasible'])
 out['kg_regret_'+method]=[float(x) for x in np.quantile(reg,[.5,.9,1])]
paths=collections.defaultdict(dict)
for r in rows(T/'paths.csv'):
 if r['budget']=='20pct':paths[r['menu']][r['policy']]=r
out['paired_loss']={}
for comp in ('high','low','random','uniform','ei','constraint'):
 for what in ('hit','regret','failed','valid'):
  pairs=collections.defaultdict(list)
  for k,r in paths.items():
   check(float(r['loss']['checks']),math.ceil(len(menus[k])/5))
   check(float(r['loss']['checks']),float(r[comp]['checks']))
   pairs[r['loss']['group']].append(float(r['loss'][what])-float(r[comp][what]))
  out['paired_loss'][comp+'_'+what]=ci(pairs)
for k,r in paths.items():
 menu=menus[k];state=[x[2] for x in menu];reveal=set()
 for _ in range(math.ceil(len(menu)/5)):
  def value(j):
   _,_,p,z,sc=menu[j];best=max(x for i,x in enumerate(state) if i!=j)
   solvent=solvent_ratio[k][j]
   samples=[max(0,1-solvent/(10**(-zz)-1)) if zz<0 else 0 for zz in (z+sc*q for q in cool['training_quantiles'])]
   return sum(max(0,best-x) if p>=best else max(0,x-best) for x in samples),j
  # Zero-recovery truncation loses the original solvent ratio. Read the hot observation directly.
  j=max((i for i in range(len(menu)) if i not in reveal),key=value)
  reveal.add(j);state[j]=menu[j][1]
 best=max(range(len(menu)),key=state.__getitem__)
 check(max(x[1] for x in menu)-menu[best][1],float(r['loss']['regret']))
out['panels_replayed']=len(paths)
out['feos']={}
f=[r for r in rows(B/'feos.csv') if r['zero_k']]
for k in ['ideal','direct','residual','zero_k']:out['feos'][k]=mean(abs(float(r['y'])-float(r[k])) for r in f)
out['feos']['converged']=len(f)
(O/'reference_check.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
print('Verified',out['nist'],out['feos'],out['paired_loss']['high_hit'])
