"""Report tables assembled from preserved research outputs."""
import csv, json
from pathlib import Path
R=Path('reports/phase_4bcd')
B=Path('benchmarks/phase_4bcd')
ref=json.load(open(B/'reference.json'))
def read(p):return list(csv.DictReader(p.open()))
def table(name,headers,rows):
 with (R/(name+'.csv')).open('w',newline='') as out:
  w=csv.writer(out,lineterminator='\n');h=headers.split('|');w.writerow(h)
  for row in rows:
   assert len(h)==len(row),(name,row)
   w.writerow(row)
def ci(a):
 return f'[{a[2]:.5f}, {a[3]:.5f}]'
rows=[]
def gate(cap,old,x,pop,g,interval,control,verdict,ready,app,limit,lower=True):
 delta=(old-x if lower else x-old) if isinstance(old,float) and isinstance(x,float) else None
 rows.append([cap,old,x,round(delta,7) if delta is not None else 'NA',f'{100*delta/old:.2f}%' if delta is not None and old else 'NA',pop,g,interval,control,verdict,ready,app,limit])
for key,cap,pop,control,low in [
 ('extended','Blind MAE <.50','24129 pure rows','extended',True),
 ('mole_phase1','Mole endpoint MAE <.15','5459 interiors','Phase 1 regression',True),
 ('mass_rk','Mass endpoint MAE <.15','10544 interiors','RK',True),
 ('mole_forest_recall','Mole enhancement recall >.70','564 positives','endpoint forest',False),
 ('mole_forest_precision','Mole enhancement precision >=.50','877 alerts','endpoint forest',False),
 ('mass_forest_recall','Mass enhancement recall >.70','617 positives','endpoint forest',False),
 ('mass_forest_precision','Mass enhancement precision >=.50','623 alerts','endpoint forest',False),
 ('articles','Simultaneous >=.90 at useful width','665 historical cold series','direct T',False)]:
 v=ref[key];x=round(v[1],7)
 gate(cap,x,x,pop,v[0],ci(v),control,'historical replay','UNPROVEN' if key=='articles' else 'FAILED','disabled','useful width not approved' if key=='articles' else 'historical only',low)
v=ref['available_1']['gp']
gate('Broad one reference MAE <.40',.4508946,.4508946,'2367 panels',203,ci(v),'Gaussian','half .45739 worse','FAILED','disabled','offset .4754')
gate('RF control vs G19 MAE','.724957 historical',.7482306,'24129 rows / 52739 training',247,'vs matched A '+ci(ref['trial16_minus_A']),'A .79976','matched gain .05153 or 6.44%','FAILED','research','smaller training split')
for label,y,z,i,low in [('Ten references MAE',.2056655,.1905881,'mae',True),('Ten references hit',.7131783,.7286822,'hit',False)]:
 gate(label,y,z,'258 fixed panels',33,'new minus old '+ci(ref['fixed_10']['half-nearest_'+i]),'nearest','exploratory MAE gain' if low else 'inconclusive','RESEARCH','disabled','33 components and old outcomes',low)
for key,cap,i in [('optimistic','Invalid <.05',0),('box_exact','Valid retention >=.90',1)]:
 v=ref[key][i];x=round(v[1],7)
 gate(cap,x,x,'237 menus, '+key,160,ci(v),'highest-first','historical replay','FAILED','bounds review only','different stress scenarios',i==0)
gate('Active practical margin','inconclusive','-0.004219 hit delta','237 menus, two checks',160,ci(ref['active_vs_highest']['high_spread']),'highest first','inconclusive','FAILED','missing evidence only','perfect simulated checks')
for basis in ['mass','mole']:
 a={r['method']:r for r in read(B/'profiles.csv') if r['basis']==basis and r['k']=='2'}
 v=ref[basis+'2_spline_minus_segments']
 gate(basis+' two interiors MAE','anchor policy differs',round(float(a['spline']['mae']),7),a['spline']['rows']+' hidden',v[0],'spline minus segment '+ci(v),'segments '+a['segments']['mae'][:7],f'matched gain {-v[1]:.5f}','RESEARCH','disabled','separate target from endpoints')
gate('Leeds middle MAE','NA',.025996,'16 pairs',1,'single source','1/T .02640','inconclusive','CASE','interpolation','derived temperatures')
gate('Measured equilibrium','4 balances','4 balances','synthetic worksheet',0,'numeric checks','Calc','agreed to 1e-11','ARITHMETIC ONLY','supported review','no yield')
table('SCIENTIFIC_ACCEPTANCE_MATRIX','Capability|Phase 4A baseline|Phase 4BCD result|Absolute improvement|Relative improvement|Evaluation population|Independent group count (proxy)|Statistical uncertainty 95%|Strongest matched comparator|Competitive result|Scientific readiness|Product integration status|Remaining limitations',rows)
perf=[]
for n in [22,1000,5000,20000]:
 a,b=[ref['timing'][str(n)+k] for k in ['old','new']]
 for key,part in [('wall_ns','process'),('analysis_us','analysis'),('snapshot_us','snapshot'),('export_us','export')]:
  x,y=a[key][1],b[key][1]
  perf.append([f'{part} {n}',x,y,f'{x/y:.3f}',a['peak_kib'][1],b['peak_kib'][1],'none','NA','default numeric equality','RSS process-wide, synthetic rows, tmpfs'])
for old,new,n in [('solve','prepared_solve',10000),('nrtl','prepared',100000)]:
 x,y=[ref['kernels'][f'{k}/{n}/1'][1] for k in [old,new]]
 perf.append([f'{old} {n}',x,y,x/y,'NA','NA','none','NA','exact on fixture','prepare excluded'])
for k,v in ref['kernels'].items():
 if k.startswith(('nrtl','prepared','solve')):continue
 x=ref['kernels'][k.rsplit('/',1)[0]+'/1'][1] if k.startswith('batch_') else None
 perf.append([k,x or 'NA',v[1],x/v[1] if x else 'NA','NA','NA','none','NA','repeated checksum','warm kernel only'])
gpu=ref['gpu'];perf.append(['GPU 1048576',gpu['cpu_s'],gpu['gpu_copy_s'],gpu['cpu_s']/gpu['gpu_copy_s'],'NA','NA','none','NA','max delta 0','setup extra'])
for t in read(B/'score_trials.csv'):
 for k in ['encode_s','train_s','predict_s','reload_s','serialize_s']:
  perf.append([f"trial {t['trial']} {k[:-2]}",'NA',1000*float(t[k]),'NA','NA','NA','none','NA','reload equal','single trial, different models'])
table('PERFORMANCE_REGRESSION_MATRIX','Workload|Baseline ms|Optimized or measured ms|Speedup|Baseline KiB|Optimized KiB|Matched competitor|Competitor ms|Numerical equivalence|Benchmark limitations',[[round(v,6) if type(v)==float else v for v in row] for row in perf])
c=read(Path('research/competitors/competitor_matrix.csv'))
def extra(id,name,meth,target,inputs,url):
 row=dict.fromkeys(c[0],'unverified');row.update(id=id,alternative=name,method=meth,solvent_screen=target,integration=inputs,source_urls=url,category='control');c.append(row)
extra('19','LibreOffice Calc','spreadsheet','measured balance','mapped rows','https://www.libreoffice.org/discover/calc/')
extra('20','FeOs','PC-SAFT','liquid fugacity for SLE','parameters and fusion','https://docs.rs/feos/latest/feos/')
extra('21','Solvmate','ranking','candidate ranking','structures','https://doi.org/10.1039/D4DD00138A')
meta={'01':('Premium+ screening','not run','https://dwsim.org/help/main/63-results.html'),'05':('proprietary','not run','https://hansen-solubility.com/buy-HSPiP-software.php'),'07':('MIT snapshot, no production clearance','executed','https://zenodo.org/records/13943074'),'08':('commercial','not run','https://www.aspentech.com/en/products/engineering/aspen-plus'),'09':('commercial','not run','https://www.mt.com/us/en/home/products/L1_AutochemProducts/scale-up-systems/dynochem.html'),'19':('open source, separate installation','executed','https://www.libreoffice.org/discover/calc/'),'20':('MIT or Apache-2.0, parameters unresolved','executed probe','https://docs.rs/feos/latest/feos/')}
inventory=[];sources=[];matrix=[]
for a in c:
 i=a['id'];name=a['alternative'];lic,run,url=meta.get(i,('unverified','not run',''))
 if i=='05':a['pricing']='USD 1650 online single, 1450 each 2–5, 1350 each 6+'
 if i=='19':a['pricing']='free download'
 inventory.append([*a.values(),lic,run,'older BigSolDB possible' if i=='07' else 'unverified or inapplicable','Linux CPU here' if i in ['07','19','20'] else 'unverified','see results for local measurements, published matched accuracy unverified'])
 for u in dict.fromkeys(a['source_urls'].split()+[url]):
  if u.startswith('http'):sources.append([i,name,u,'4BCD source check' if u==url else 'preserved source register'])
 if i not in ['07','19','20']:
  verdict='BLOCKED BY ACCESS' if i in ['01','02','03','04','05','08','09','10','11','12'] else 'SCIENTIFICALLY INCOMPARABLE' if i in ['06','15','17','18'] else 'UNVERIFIED'
  matrix.append([a['category'],name,'NA','NA','no common evaluation','unestablished','NA','NA','NA','documentation only',verdict])
table('COMPETITOR_INVENTORY','|'.join(c[0].keys())+'|license notes|direct availability|exposure|tested platform and compute|benchmark caveat',inventory)
table('COMPETITOR_SOURCE_REGISTER','id|alternative|primary URL|evidence',sources)
direct_start=len(matrix)
for key in ['matched','possible_v1','outside_v1','absent_v2']:
 a=json.load(open('benchmarks/phase_2/fastsolv.json'))[key];b=json.load(open('benchmarks/phase_2/fastsolv_delta.json'))[key]
 matrix.append(['blind MAE','FastSolv',a['fastsolv'],a['extended'],f"{key} {a['n']} rows {b['components']} groups",'same SMILES and K, approximate target map',f"macro SIQ minus external {b['macro']:.4f} {b['ci']}",'unmatched','unmatched','executed, exposure unresolved','STATISTICALLY INCONCLUSIVE' if key in ['outside_v1','absent_v2'] else 'BLOCKED BY DATA'])
for key,e in json.load(open(B/'external.json')).items():
 for j,model in enumerate(['extended','G19']):
  p=e['paired_ci_vs_fastsolv_in_extended_G19_order']['hit'][j]
  matrix.append([f'first hit vs {model}','FastSolv',e['fastsolv']['hit'],e[model]['hit'],f"{key} {e['panels']} panels {e['panel_groups']} groups",'same complete triplets with no references',f'delta versus external {p}','unmatched','unmatched','secondary, exposure unknown','STATISTICALLY INCONCLUSIVE' if p[0]<=0<=p[1] else 'BLOCKED BY DATA'])
matrix.extend([['SLE MAE','FeOs .11 zero k','.22476','.44420 residual','104 dev rows, two solutes','fusion shared, activity assumptions differ','insufficient solutes','unmatched','unmatched','executed, no binary parameters','BLOCKED BY DATA'],['measured balances','LibreOffice Calc','4 reproduced','4 reproduced','22 synthetic values','yes on arithmetic','numeric within 1e-11','different outputs','NA','executed','PRACTICALLY EQUIVALENT'],['ten-reference hit','nearest correction','.71318','.72868','33 components','identical','[-.01487,.04670]','not timed alone','NA','historical','STATISTICALLY INCONCLUSIVE']])
headers='Task|Competitor|Competitor result|SolventIQ result|Evaluation population|Input parity|Statistical uncertainty|Runtime parity|Memory|Evidence quality|Verdict'
table('COMPETITIVE_SUPERIORITY_MATRIX',headers,matrix);table('SCIENTIFIC_COMPETITOR_RESULTS',headers,matrix[direct_start:])
table('PERFORMANCE_COMPETITOR_RESULTS','task|method|ms|RSS KiB|scope|verdict',[[r['arm'],'synthetic process',r['median_5_ms'],'NA','5 trials, different reports','SCIENTIFICALLY INCOMPARABLE'] for r in read(B/'workflow.csv')]+[['FastSolv','external run',119360,1476796,'cached descriptors, includes overlap audit','UNVERIFIED'],['FeOs','parameter probe',730,85908,'includes parameter audit','UNVERIFIED']])
