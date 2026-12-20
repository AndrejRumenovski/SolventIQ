"""Independent P3 cross-encoding validation. Read XML rather than production JSON."""
from pathlib import Path
import csv, math, statistics as stats, json, tarfile, xml.etree.ElementTree as et, re
from collections import Counter, defaultdict
from hashlib import file_digest
here=Path(__file__).parent
archive='data/raw/nist/ThermoML.v2020-09-30.tgz'
with open(archive,'rb') as f:
 digest=file_digest(f,'sha256').hexdigest()
assert digest==Path(archive+'.sha256').read_text().strip()
keys={r['raw']:r['std_inchikey'] for r in csv.DictReader(open('research/identity/independent_reference.csv'))}
seen=set(); solutes=set(); systems=set()
for src in ['data/raw/22648301/BigSolDBv2.2.csv','data/raw/18660057/MixtureSolDB.csv']:
 for r in csv.DictReader(open(src)):
  seen.add(r['Source'].lower().strip())
  a=keys[r['SMILES_Solute']];solutes.add(a)
  for name in ('SMILES_Solvent','SMILES_Solvent1','SMILES_Solvent2'):
   if name in r: systems.add((a,keys[r[name]]))
def numbers(tup):
 pts=sorted(set(tup))
 if len(pts)<5 or len({t for t,x in pts})!=len(pts):return
 c,cx=pts[0];h,hx=pts[-1]
 if h-c<20:return
 m,mx=min(pts,key=lambda p:abs(p[0]-(c+h)/2))
 if m-c<5 or h-m<5:return
 est=math.log(mx)+(math.log(hx)-math.log(mx))*(1/c-1/m)/(1/h-1/m)
 return abs(math.log(cx)-est)/math.log(10),abs(math.log10(cx/mx)),cx,hx,abs(math.log10(cx/mx)-(c-m)*math.log10(hx/mx)/(h-m))
c=Counter();results=[]; ids=set(); method=Counter()
with tarfile.open(archive,'r|gz') as tar:
 for member in tar:
  if member.name.endswith('.json'):c['JSON']+=1
  if not member.name.endswith('.xml'):continue
  c['XML']+=1
  data=tar.extractfile(member).read()
  ids.update(re.findall(rb'<sStandardInChIKey>([^<]+)</sStandardInChIKey>',data))
  pure=data.split(b'<ReactionData>')[0]
  c['blocks']+=pure.count(b'<PureOrMixtureData>')
  c['rows']+=pure.count(b'<NumValues>')
  if b'<ePhase>Crystal</ePhase>' not in data or b'<ePropName>Mole fraction</ePropName>' not in data:continue
  doc=et.fromstring(re.sub(rb' xmlns="[^"]+"',b'',data,count=1))
  doi=doc.findtext('Citation/sDOI',member.name[:-4]).lower().strip()
  if doi in seen:continue
  lookup={k.findtext('RegNum/nOrgNum'): k.findtext('sStandardInChIKey') for k in doc.findall('Compound')}
  for b in doc.findall('PureOrMixtureData'):
   ph={p.findtext('ePhase'):p.findtext('RegNum/nOrgNum') for p in b.findall('PhaseID')}
   if len(b.findall('PhaseID'))!=2 or set(ph)!={'Liquid','Crystal'}:continue
   comp=[v.text for v in b.findall('Component/RegNum/nOrgNum')]
   if len(comp)!=2 or ph['Crystal'] not in comp:continue
   a=lookup.get(ph['Crystal']);z=lookup.get(comp[1-comp.index(ph['Crystal'])])
   if not a or not z or a==z:continue
   if len(b.findall('Property'))!=1 or len(b.findall('Variable'))!=1:continue
   p=b.find('Property')
   if p.findtext('PropPhaseID/ePropPhase')!='Liquid' or p.findtext('ePresentation')!='Direct value, X':continue
   w=p.find('Property-MethodID')
   if w.findtext('RegNum/nOrgNum')!=ph['Crystal'] or w.findtext('PropertyGroup/CompositionAtPhaseEquilibrium/ePropName')!='Mole fraction':continue
   if b.findtext('Variable/VariableID/VariableType/eTemperature')!='Temperature, K':continue
   pair=[(float(r.findtext('VariableValue/nVarValue','nan')),float(r.findtext('PropertyValue/nPropValue','nan'))) for r in b.findall('NumValues')]
   res=numbers((t,x) for t,x in pair if t>0 and 0<x<1)
   if res:
    results.append((doi,a,z,*res))
    method[w.findtext('.//eMethodName','other')]+=1
radius=json.load(open('experiments/transfer/identified/results.json'))['two_point']['radius_90']
def metrics(data):
 errors=[r[3] for r in data]
 papers=defaultdict(list)
 for doi,s,v,e,b,cx,hx,direct in data:papers[doi].append(e)
 return dict(series=len(data),papers=len(papers),solutes=len({r[1] for r in data}),directed_systems=len({tuple(r[1:3]) for r in data}),systems_present_in_primary_or_component_pairs=sum(tuple(r[1:3]) in systems for r in data),mae=stats.mean(errors),baseline=stats.mean(r[4] for r in data),mae_macro_paper=stats.mean(stats.mean(v) for v in papers.values()),max=max(errors),coverage=stats.mean(max(v)<=radius for v in papers.values()),direct_T_mae=stats.mean(r[-1] for r in data),x_hot_ge_half=sum(r[-2]>=.5 for r in data))
out=dict(sha256=digest,counts=dict(c,inchikeys=len(ids)),standard_solutes=len(solutes),methods=method,all=metrics(results),unseen=metrics([r for r in results if r[1] not in solutes]))
(here/'external_check.json').write_text(json.dumps(out,indent=2)+'\n')
print(out)
expected=json.load(open('experiments/transfer/external.json'))
for actual,reported in [('all','novel_paper'),('unseen','novel_paper_and_solute')]:
 assert out[actual]['series']==expected[reported]['series']
 assert out[actual]['papers']==expected[reported]['articles']
 assert abs(out[actual]['mae']-expected[reported]['mae_logx'])<1e-10
 assert abs(out[actual]['coverage']-expected[reported]['article_coverage'])<1e-10
