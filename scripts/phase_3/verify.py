"""Optional reference audit. Run with assertions enabled and the pinned reference environment."""
import csv, hashlib, json, math, statistics, io, subprocess, zipfile, re
from collections import defaultdict
from pathlib import Path
import numpy as np

assert __debug__
D = Path("data/processed/phase_3")
H = Path("data/processed/phase_2")
B = Path("benchmarks/phase_3")
stats = {}
def rows(p):
    with open(p, newline="") as f:
        yield from csv.DictReader(f)
def read(p):
    return json.loads(p.read_bytes())
def close(a,b):
    assert math.isclose(a,b,abs_tol=1e-10,rel_tol=1e-12),(a,b)
def digest(x):
    return hashlib.sha256(x.encode()).hexdigest()
def norm(x):
    return x.strip().lower().removeprefix("https://doi.org/").removeprefix("doi:").strip()
# Independent graph traversal from source rows and reference identifiers.
keys={r['raw']:r['std_inchikey'] for r in rows("research/identity/independent_reference.csv")}
graph=defaultdict(set)
assigned={}
docs={}
panels={}
pool=defaultdict(list)
pure={}
mix={}
overlap=defaultdict(int)
assign=iter(rows(H/'assignments.csv'))
flags=iter(rows(H/'flags.csv'))
for scope,file in [('pure','22648301/BigSolDBv2.2'),('mixture','18660057/MixtureSolDB')]:
    for i,r in enumerate(rows('data/raw/'+file+'.csv'),1):
        x=next(assign)
        assert (scope,i)==(x['scope'],int(x['ordinal']))
        raw=r['SMILES_Solute']
        key=keys[raw][:14]
        doi=norm(r['Source'])
        for term in ['daptomycin','meropenem','10.3390/pharmaceutics18060657','10.3390/molecules31111855']:
            overlap[scope+'_'+term]+=int(term in (r['Compound_Name']+' '+doi).lower())
        graph[key].add(doi)
        graph[doi].add(key)
        info=(int(x['group']),int(x['fold']))
        for token in [key,doi]:
            assert assigned.setdefault(token,info)==info
        y=math.log10(float(r['Solubility(mole_fraction)']))
        if scope=='mixture':
            mix[i]=(y,info)
            continue
        doc=docs.setdefault(doi,len(docs))
        panel=panels.setdefault((doi,raw,r['solid_form_label']),len(panels))
        t=float(r['Temperature_K'])
        sol=r['SMILES_Solvent']
        f=next(flags)
        assert int(f['ordinal'])==i
        pure[i]=(y,info,sol,doc,panel,t,f['broad']=='true')
        if info[1]<=1 and pure[i][-1] and all(f[k]=='false' for k in ['degradation_possible','transition','incompatible_temperature']):
            pool[panel,t].append(i)
assert next(assign,None) is next(flags,None) is None
visited=set()
groups=set()
for root in graph:
    if root in visited: continue
    stack=[root]
    members=set()
    while stack:
        u=stack.pop()
        if u in members: continue
        members.add(u)
        stack.extend(graph[u])
    visited.update(members)
    rep=min(x for x in members if len(x)==14 and x.isalpha() and x.isupper())
    g,fold=assigned[root]
    assert fold==int(digest("SIQ2/v1/"+rep)[:16],16)%5 and g not in groups
    groups.add(g)
stats.update(pure=len(pure),mix=len(mix),groups=len(groups),overlap=overlap)
assert len(groups)==1295
def order(i):
    _,_,sol,doc,p,t,_=pure[i]
    return digest(f"shot7391/{doc}/{p}/{str(t).removesuffix('.0')}/{sol}")[:16]
expected={}
for ids in pool.values():
    if len(ids)<4 or len({keys[pure[i][2]] for i in ids})!=len(ids):continue
    ids.sort(key=order)
    for q in (3,6):
        if len(ids)>q:expected[q,ids[0]]=ids
# Compare the full new three-query GP with the original trace (independently
# batch-solved by the archived audit), including calibration. Rebuild six-way hits.
historical={(r['panel'],r['k'],r['id']):float(r['p']) for r in rows(H/'final/learning.csv')
            if r['policy']=='integrated' and r['method']=='kriging'}
max_diff=0
refs={}
new=set()
by=defaultdict(list)
for r in rows(D/'panels.csv'):
    q,p,k,i=map(int,(r['queries'],r['panel'],r['k'],r['id']))
    ids=expected[q,p]
    assert i in ids[:q] and int(r['group'])==pure[i][1][0] and (r['cal']=='true')==(pure[i][1][1]==1)
    anchor=tuple(map(int,filter(None,r['references'].split('|'))))
    assert len(set(anchor))==len(anchor)==k and set(anchor)<=set(ids[q:])
    if r['method']!='random_gp':assert refs.setdefault((q,p,k),anchor)==anchor
    if k==0:new.add((q,p))
    close(float(r['y']),pure[i][0])
    if q==3 and r['method']=='gp':
        max_diff=max(max_diff,abs(float(r['score'])-historical.pop((str(p),str(k),str(i)))))
    if (q,k) in [(3,1),(6,0),(6,1)]:
        by[q,k,r['method'],p].append((i,float(r['score']),float(r['sd'])))
assert not historical and max_diff<1e-10 and new==set(expected)
stats.update(panel_sets=len(new),max_gp_delta=max_diff)
summary=read(B/'panels.json')
delta=defaultdict(list)
cal=defaultdict(float)
errors=defaultdict(list)
scores=defaultdict(list)
for (q,k,method,p),v in by.items():
    assert [i for i,_,_ in v]==expected[q,p][:q]
    g,f=pure[p][1]
    err=[abs(pure[i][0]-pred) for i,pred,_ in v]
    if (q,k,method)==(3,1,'gp'):
        for e,(_,_,scale) in zip(err,v):
            if f:cal[g]=max(cal[g],e/scale)
            else:errors[g].append(e/scale)
        if not f:
            delta[g].append(statistics.mean(err)-statistics.mean(abs(pure[i][0]-a) for i,a,_ in by[q,k,'offset',p]))
    if not f:
        pick=sorted(v,key=lambda z:z[1])[-1][0]
        scores[f'available_{q}_{k}_{method}'].append(pure[pick][0]==max(pure[i][0] for i,_,_ in v))
for k,hits in scores.items():close(statistics.mean(hits),summary[k]['hit'])
s=summary['available_3_1_gp']
radius=sorted(cal.values())[math.ceil(.9*(1+len(cal)))-1]
close(radius,s['scaled']['q'])
close(statistics.mean(max(v)<=radius for v in errors.values()),s['scaled']['group_coverage'])
means=[statistics.mean(v) for v in delta.values()]
close(statistics.mean(means),s['error_diff']['estimate'])
boot=np.random.default_rng(331).choice(means,(10000,len(means))).mean(axis=1)
stats['alternate_ci']=np.quantile(boot,[.025,.975]).tolist()
assert stats['alternate_ci'][1]<0
stats['planning']={k:math.ceil((2.8*s[k]['sd_numerator_residual']/effect)**2) for k,effect in [('error_diff',.02),('hit_diff',.01)]}
# Check every forest membership and raw target.
loss=defaultdict(list)
members=defaultdict(set)
for r in rows(D/'forest.csv'):
    i=int(r['id'])
    y,(g,f),*rest=pure[i]
    assert (g,f)==(int(r['group']),int(r['fold'])) and f<=1 and rest[-1]
    close(y,float(r['truth']))
    arm=r['arm']
    assert i not in members[arm]
    members[arm].add(i)
    if f==0:loss[arm].append(abs(y-float(r['prediction'])))
for k,a in read(B/'forest.json').items():
    close(statistics.mean(loss[k]),a['evaluation']['all']['mae'])
    assert members[k]==members['A3d' if k in ('A3d','E') else 'A']
assert members['A']=={i for i,v in pure.items() if v[1][1]<=1 and v[-1]}
# Molecular and mass event denominators from raw mixture labels.
events=defaultdict(lambda:[0,0,0,0,0])
for r in rows(D/'mix.csv'):
    i=int(r['id'])
    y,(g,f)=mix[i]
    assert g==int(r['group']) and (f==1)==(r['cal']=='true')
    close(y,float(r['y']))
    ids=[int(x) for x in r['anchors'].split('|') if x]
    assert i not in ids and all(mix[j][1]==(g,f) for j in ids)
    if f:continue
    p=float(r['p'])
    if r['task'].endswith('_line'):
        z=float(r['z'])
        close(p,z*float(r['a'])+(1-z)*float(r['b']))
    threshold=max(float(r['a']),float(r['b']))+.1
    e=events[r['task']]
    e[0]+=1;e[1]+=abs(p-y);e[2]+=y>threshold;e[3]+=y>threshold and threshold<p<0;e[4]+=y<=threshold and threshold<p<0
for k,v in read(B/'mix.json').items():
    n,total,pos,tp,fp=events[k]
    assert (n,pos,tp,fp)==(v['n'],v['positives'],v['tp'],v['fp'])
    close(total/n,v['mae'])
stats['mixture_arms']=len(events)
# Rebuild all policies and actual gross minima. Compare a one-sided adverse
# assay scenario separately, never feeding it into the registered choices.
menus=defaultdict(dict)
for r in rows(H/'final/menus.csv'):
    i=int(r['row'])
    close(pure[i][0],float(r['y']))
    t,m,h,mid,hot=map(float,(r['t'],r['mt'],r['ht'],r['mid'],r['hot_x']))
    pred=math.exp((mid*math.log(10)*(h-t)+math.log(hot)*(t-m))/(h-m))
    rec=lambda x:max(0,1-(1/hot-1)/(1/x-1)) if x<1 else 0
    close(rec(pred),float(r['pred']))
    close(rec(10**pure[i][0]),float(r['truth']))
    menus[int(r['menu'])][i]=(float(r['pred']),float(r['truth']),float(r['mass']),rec(10**(pure[i][0]+.05)))
checks=defaultdict(list)
for r in rows(D/'decisions.csv'):
    menu=menus[int(r['menu'])]
    name=r['arm']
    policy,b=name.rsplit('_',1)
    k=math.ceil(len(menu)/5) if b=='20pct' else int(b)
    seen=[]
    p={i:v[0] for i,v in menu.items()}
    truth={i:v[1] for i,v in menu.items()}
    def cheapest(pool,values,floor=.75):
        return min((i for i in pool if values[i]>=floor),key=lambda i:menu[i][2]/values[i],default=None)
    for j in range(k):
        avail=[i for i in menu if i not in seen]
        pick=None
        if policy in ('confirm','corrected') and cheapest(seen,p) is None:pick=cheapest(avail,p)
        if pick is None:pick=sorted(avail,key=p.get)[-1]
        seen.append(pick)
        p[pick]=truth[pick]
    assert seen==[int(i) for i in r['revealed'].split('|') if i]
    pick=cheapest(seen if policy in ('confirm','high_confirm') else menu,p,.8 if policy=='margin' else .75)
    assert (str(pick) if pick else '')==r['pick']
    oracle=cheapest(menu,truth)
    close(max(truth.values())-truth[max(p,key=p.get)],float(r['regret']))
    checks[name].append([pick is not None, bool(pick and truth[pick]>=.75),bool(pick and pick==oracle),bool(pick and menu[pick][3]<.75)])
diag=read(B/'diagnostics.json')
for k,v in read(B/'decision.json').items():
    selected,valid,wins,stress=map(sum,zip(*checks[k]))
    assert selected==v['selected'] and valid==v['valid'] and wins==diag[k]['minimum_hits']
    if k=='high_confirm_1':stats['adverse_005_log_failures']=stress
stats['reconstructed_choices']=sum(map(len,checks.values()))
# Separate PDF extraction ordering and a linear-system worksheet reference.
for prefix,id,fields,scale in [('ph','13304980',5,1e5),('mo','13257483',6,1e4)]:
    with zipfile.ZipFile(next(Path('data/raw/phase_3').glob(prefix+'*.zip'))) as f:
        raw=subprocess.check_output(['pdftotext','-raw','-','-'],input=f.read(f.namelist()[0])).decode()
    body=raw.split('Table S1.',1)[1].split('Table S2.' if fields==5 else 'Table S4.',1)[0]
    values=[]
    for line in body.splitlines():
        a=line.split()
        if len(a)==fields and all(re.fullmatch(r'[0-9]+[.][0-9]+',x) for x in a):
            values.extend(float(a[j])/scale for j in ([1] if fields==5 else [1,4]))
    published=[float(r['x']) for r in rows(D/'supplements.csv') if r['pmc']==id]
    stats['raw_pdf_'+id]=len(values)
    assert len(values)==len(published),(id,len(values),len(published))
    for a,b in zip(values,published):close(a,b)
    if fields==5:
        y=np.log10(np.array(values).reshape((8,8)))
        t=np.arange(278.15,314,5.)
        for name,i,j in [('cold',0,3),('interior',3,0)]:
            for key,axis in [('worksheet',t),('inverse',1/t)]:
                coef=np.linalg.solve(np.column_stack([np.ones(2),axis[[j,7]]]),y[:,[j,7]].T)
                close(np.mean(np.abs(coef[0]+coef[1]*axis[i]-y[:,i])),read(B/'source.json')['daptomycin'][name][key]['mae'])
for r in rows(B/'economics.csv'):
    n,h,p,o,s,l=[float(r[k]) for k in ['projects_per_account','net_hours','price','onboard_h','support_h','sales_h']]
    churn=1 if n==1 else .15
    contribution=p-600-90*(s+churn*l)-1000*churn
    close(contribution,float(r['contribution']))
    close((n*h*.8-o)*85,float(r['ceiling_roi25']))
    cap=math.floor(500/(s+l*churn))
    close(p-contribution+(140000+176000/3)/cap,float(r['provider_floor_at_capacity']))
    assert r['break_even']==(str(math.ceil((140000+176000/3)/contribution)) if contribution>0 else 'NA')
artifact=read(Path('experiments/phase_3/demo/expected.json'))
assert digest(artifact['original_config'])==artifact['config_sha256']
assert digest(artifact['original_csv'])==artifact['csv_sha256']
close(artifact['candidates'][0]['equilibrium']['recovery'],1-19/99)
print(json.dumps(stats,sort_keys=True,indent=2))
