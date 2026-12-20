"""Assemble the scientific supplement, historical report, navigation and evidence bundle."""
import json,csv,os,math
from pathlib import Path
os.environ['SOURCE_DATE_EPOCH']='1797793200'
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics as fm
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph
from xml.sax.saxutils import escape
for name,fn in [('r','NotoSans-Regular'),('b','NotoSans-Bold'),('d','NotoSerif-Regular'),('db','NotoSerif-Bold')]:
 fm.registerFont(TTFont(name,'/usr/share/fonts/truetype/noto/'+fn+'.ttf'))
fm.registerFontFamily('r',normal='r',bold='b')
C=HexColor
ink='#102E38';muted='#405C63';teal='#006D65';mint='#D8F0E8';amber='#AD4625';paper='#F9FBF9';faint='#E8EFED';white='#FFFFFF';rule='#C6D7D2';sea='#83E2C2'
W,H=612,792
def box(x,t,w,h,color):
 c.setFillColor(C(color));c.rect(x,H-t-h,w,h,stroke=0,fill=1)
def line(x,t,xx,tt,color=rule,size=.65):
 c.setStrokeColor(C(color));c.setLineWidth(size);c.line(x,H-t,xx,H-tt)
def text(x,t,s,font='r',size=10,color=ink,align='left'):
 c.setFillColor(C(color));c.setFont(font,size);s=str(s)
 if align=='right':x-=fm.stringWidth(s,font,size)
 if align=='center':x-=fm.stringWidth(s,font,size)/2
 if x<0 or x+fm.stringWidth(s,font,size)>W:print('WIDTH',idx,s)
 c.drawString(x,H-t,s)
def para(x,t,w,s,sz=10.5,lead=15,font='r',color=ink):
 p=Paragraph(s,ParagraphStyle('p',fontName=font,fontSize=sz,leading=lead,textColor=C(color),spaceAfter=0,splitLongWords=1))
 h=p.wrap(w,800)[1];p.drawOn(c,x,H-t-h);return h
from io import BytesIO
import re
from pypdf import PdfReader, PdfWriter
from pypdf.annotations import Link
from pypdf.generic import Fit
L,R,B=43,569,526
BASE=Path('benchmarks/phase_2')
F=BASE/'final'
D=Path('reports/phase_2')
ROOT=Path('research/phase_2')
fm.registerFont(TTFont('sym','/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'))
def read(path):
 with open(path,encoding='utf-8-sig') as f:
  return list(csv.DictReader(f,delimiter='\t' if str(path).endswith('.tsv') else ','))
def dec(x,n=4):return '-' if x is None or x=='' else f'{float(x):.{n}f}'
def pct(x):return '-' if x is None else f'{100*float(x):.1f}%'
def cnt(x):return f'{int(x):,}'
def clean(s):
 return str(s).translate(str.maketrans({'–':'-','—':'-','‑':'-','−':'-',chr(96):''})).strip()
def rich(s):
 s=escape(clean(s))
 s=re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',s)
 s=re.sub(r'\[([^]]+)\]\(([^)]+)\)',lambda m:('<link color="'+teal+'" href="'+m[2]+'">'+m[1]+'</link>') if m[2].startswith('https://') else m[1],s)
 return re.sub(r'[ᐟ→∂√∫≈≠≤≥]',r'<font name="sym">\g<0></font>',s)
def make(s,w=B,sz=10.2,lead=14.7,font='r',col=ink,markup=False):
 p=Paragraph(s if markup else rich(s),ParagraphStyle('p',fontName=font,fontSize=sz,leading=lead,textColor=C(col),splitLongWords=1))
 return p,p.wrap(w,1000)[1]
def fit(s,font,size,width):
 size=min(size,width/fm.stringWidth(str(s) or ' ',font,1))
 assert size>=6.6,(s,width,size)
 return size
def newcanvas():
 global buf,c
 buf=BytesIO();c=Canvas(buf,pagesize=(W,H),invariant=1,pageCompression=1)
def finish():
 c.save();buf.seek(0);return PdfReader(buf)
def header(group,title,desc='',again=False):
 global y,idx
 idx+=1
 box(0,0,W,H,paper);box(L,30,10,10,teal)
 text(L+17,39,'SOLVENTIQ    /    SCIENTIFIC SUPPLEMENT','b',8.4,teal)
 text(R,39,group.upper(),'b',8.4,muted,'right');line(L,53,R,53)
 lab=title+('   /   continued' if again else '')
 text(L,85,lab,'db',fit(lab,'db',19.7,B))
 y=101
 if desc:y+=para(L,y,B,rich(desc),10.3,14.6,color=muted)+12
 if not again:marks.append((idx,title))
def footer(src):
 if y>737:raise RuntimeError((idx,y,src))
 line(L,742,R,742);text(L,759,src,'r',fit(src,'r',7.8,441),muted);text(R,759,f'S   /   {idx:02d}','b',8.4,teal,'right')
 print(f'S{idx:02d} {y:5.1f} {src[:52]}')
 c.showPage()
def begin(key):sections.append((key,idx+1))
def md(path,heading=None):
 txt=Path(path).read_text().strip()
 return re.sub(r'^# [^\n]+', '## '+heading,txt) if heading else txt
def mdpages(group,title,src,txt):
 global y
 header(group,title)
 lines=txt.splitlines();i=0;pre=False
 def room(h):
  if y+h>727:
   footer(src);header(group,title,again=True)
 while i<len(lines):
  z=lines[i];i+=1
  if not z.strip():continue
  if z.startswith(chr(96)*3):pre=not pre;continue
  if z.startswith('#'):
   if z.startswith('# '):continue
   p,h=make(z.lstrip('# '),B,11.6,15.4,'b',teal)
   nxt=next((r for r in lines[i:] if r.strip()),'')
   need=min(300,make(nxt)[1]+14) if nxt and not nxt.startswith(('#','|','    ')) else 105
   room(h+need);p.drawOn(c,L,H-y-h);y+=h+8;continue
  if z.startswith('|'):
   data=[z]
   while i<len(lines) and lines[i].startswith('|'):data.append(lines[i]);i+=1
   rows=[[v.strip() for v in s.strip('|').split('|')] for s in data if not re.match(r'^\|\s*[: -]+\|',s)]
   n=len(rows[0]);assert all(len(row)==n for row in rows),(title,rows[0])
   widths=([156,B-156] if n==2 else [114,164,248] if n==3 else [126]+[(B-126)/(n-1)]*(n-1))
   if n==3 and 'Observations' in rows[0]:widths=[173,84,269]
   if n==3 and 'controlled' in rows[0][1]:widths=[100,205,221]
   def draw(row,j,measure=False):
    global y
    cells=[make(s,w-13,8.6,11.55,'b' if j==0 else 'r',white if not j else ink) for s,w in zip(row,widths)]
    h=max(h for p,h in cells)+10
    if measure:return h
    box(L,y,B,h,ink if j==0 else white if j%2 else faint);x=L
    for (p,hh),w in zip(cells,widths):
     p.drawOn(c,x+6.5,H-y-5-hh);x+=w
    y+=h
   room(draw(rows[0],0,True)+draw(rows[1],1,True)+4)
   for j,row in enumerate(rows):
    if y+draw(row,j,True)>725:
     footer(src);header(group,title,again=True);draw(rows[0],0)
    draw(row,j)
   y+=10;continue
  if pre or z.startswith('    '):
   chunk=[z.strip()]
   while i<len(lines) and (lines[i].startswith('    ') or (pre and not lines[i].startswith(chr(96)*3))):
    chunk.append(lines[i].strip());i+=1
   p,h=make('<br/>'.join(rich(s)for s in chunk),B-26,9.3,13.2,markup=True)
   room(h+23);box(L,y,B,h+14,faint);box(L,y,2.5,h+14,teal);p.drawOn(c,L+12,H-y-h-7);y+=h+23;continue
  item=z.startswith('- ')
  if item:z=z[2:]
  p,h=make(z,B-(14 if item else 0),9.8,13.3) if title=='What a pilot must demonstrate' else make(z,B-(14 if item else 0))
  room(h+9)
  if item:box(L+2,y+5,4.5,4.5,teal)
  p.drawOn(c,L+(14 if item else 0),H-y-h);y+=h+9
 footer(src)
def grid(head,rows,widths,rh=20,size=8.6,left=(0,),bands=1):
 global y
 assert sum(widths)==B,(sum(widths),head)
 for k,row in enumerate([head]+list(rows)):
  assert len(row)==len(widths)
  h=20 if not k else rh
  box(L,y,B,h,ink if not k else (white if ((k-1)//bands)%2==0 else faint))
  x=L
  for i,(cell,w) in enumerate(zip(row,widths)):
   le=i in left;f='b' if not k else 'r'
   text(x+5 if le else x+w-5,y+h/2+(size*.34),cell,f,fit(cell,f,min(size,8.1) if not k else size,w-9),white if not k else ink,'left' if le else 'right')
   x+=w
  y+=h
 line(L,y,R,y);y+=10
def caption(s):
 global y
 y+=para(L,y,B,rich(s),9.1,12.6,color=muted)+6
def sub(s):
 global y
 text(L,y+11,s,'b',10.5,teal);y+=19
def chapter(group,title,path):mdpages(group,title,str(path),md(path))
def assemble(mainpath,out):
 global marks,idx,sections,y
 marks=[];sections=[];idx=0;newcanvas()
 begin('Experimental design and methods')
 mdpages('01   /   Design','Frozen evaluation protocol','benchmarks/phase_2/protocol.md and engineering.md',md(BASE/'protocol.md')+'\n'+md(BASE/'engineering.md','Temperature, mixtures and decision design'))
 mdpages('01   /   Design','Molecular fit and reference budgets','benchmarks/phase_2/models.md and start.md',md(BASE/'models.md')+'\n'+md(BASE/'start.md','Baseline preservation'))
 chapter('01   /   Design','Matched experiments and their limitations',ROOT/'methods.md')
 begin('Equations and crystallization')
 chapter('02   /   Physical basis','Equilibrium equations and numerical limits','research/thermodynamics/thermodynamic_equations.md')
 chapter('02   /   Physical basis','Crystallization and material balances','research/crystallization/crystallization_science_review.md')
 chapter('02   /   Physical basis','Original equilibrium engineering tests','research/crystallization/crystallization_feasibility.md')
 begin('Dataset inventory and provenance')
 chapter('03   /   Evidence','Additional data and provenance',ROOT/'inventory.md')
 chapter('03   /   Evidence','Chemical identity and reference checks','research/identity/identity_resolution_report.md')
 chapter('03   /   Evidence','Original measurement quality audit','research/quality/data_quality_report.md')
 chapter('03   /   Evidence','Literature extraction and reuse','research/literature/scientific_review.md')
 for phase,fn in [(1,'DATASET_REGISTRY.csv'),(2,ROOT/'acquisition.tsv')]:
  records=read(fn)
  assert len(records)==(73 if phase==1 else 65)
  parts=math.ceil(len(records)/17)
  for k in range(parts):
   header('03   /   Source ledger',f'Phase {phase} file inventory   /   {k+1} of {parts}','Select a file name for the recorded publisher URL. Each digest covers one file. The attached source ledger preserves exact URLs, source identifiers and byte counts.')
   for j,r in enumerate(records[k*17:(k+1)*17]):
    path=r.get('path') or r['local_path']
    name=path.removeprefix('data/raw/').removeprefix('phase_2/')
    license_id=r.get('license') or r['rights']
    label=f'{phase}.{17*k+j+1:02d}'
    box(L,y,B,32.6,white if j%2==0 else faint)
    text(L+6,y+12,label,'b',8,muted)
    text(L+34,y+12,name,'b',fit(name,'b',8.6,367),teal)
    c.linkURL(r['url'],(L+33,H-y-16,R-115,H-y),relative=0)
    text(R-7,y+12,cnt(r['bytes'])+' B','r',8.4,ink,'right')
    text(L+34,y+25,r['sha256'],'r',7.5,muted)
    text(R-7,y+25,license_id,'r',fit(license_id,'r',7.7,179),muted,'right')
    y+=32.6
   y+=7;caption('Second line shows SHA-256 and the recorded license or review status. Code, weights, metadata and experimental tables have different uses. A file count cannot establish independent sample size.')
   footer(str(fn))
 begin('All 108 model scores')
 scores=read(D/'scores.csv')
 assert len(scores)==108
 studies=[
 ('Blind prediction and graph models',[('blind','Blind molecular controls'),('graph','Graph aggregation')]),
 ('Measured thermal properties',[('thermal','Measured thermal inputs'),('thermal_conditioned','Reference-conditioned thermal inputs')]),
 ('Steric information',[('steric','Conformer-eligible cohort'),('steric_conditioned','Reference-conditioned conformer cohort')]),
 ('Thermal and steric information',[('thermal_steric','Joint eligibility'),('thermal_steric_conditioned','Reference-conditioned joint cohort')]),
 ('Binary mixtures',[('mixtures','Composition on mass and mole bases')]),
 ('Two temperature measurements',[('temp2_'+k,n)for k,n in [('cold','Cold extrapolation'),('middle','Interior interpolation'),('hot','Hot extrapolation')]]),
 ('Three temperature measurements',[('temp3_'+k,n)for k,n in [('cold','Cold extrapolation'),('middle','Interior interpolation'),('hot','Hot extrapolation')]])]
 nscore=0
 for title,tasks in studies:
  header('04   /   Model comparisons',title,'Errors measure log10 mole fraction. Macro MAE gives equal weight to each connected component. Width and coverage refer to the 90% component-calibrated interval.')
  for task,name in tasks:
   sub(name)
   rows=[[r['model'],cnt(r['n']),r['components'],*[dec(r[key])for key in ['row_mae','macro_mae','rmse','mean_component_interval_width']],pct(r['group_coverage'])]for r in scores if r['task']==task]
   nscore+=len(rows)
   grid(['Model','Rows','Groups','MAE','Macro','RMSE','Width','Cover'],rows,[153,58,50,52,52,55,52,54],19 if task=='mixtures' else 21,8.7)
  caption('Model names match the machine-readable score file. Compare only arms with identical eligible cases and reference budgets. Zero and one mark reference counts on the conditioned cohort.' if tasks[0][0]!='mixtures' else 'Models containing “one” receive a measured interior composition. All others use endpoints alone. The detector uses the forest for regression. Its separate event classification is reported in the peak analysis.')
  if title=='Thermal and steric information':
   sub('How to read the matched comparisons')
   caption('The same eligible geometries and thermal records must be present for both arms. The direct structural model and the residual model use different physical information. Compare residual and residual_volume to isolate the incremental effect of the geometric descriptors.')
  footer('reports/phase_2/scores.csv   /   All scored rows from the registered final model tables')
 assert nscore==108
 header('04   /   Model comparisons','Binary peaks and decision errors','Enhancement requires a 0.1 log-unit improvement over the better measured endpoint. False positives are counted on the same withheld grid. Maximum location includes both endpoints.')
 mix=json.loads((F/'mixtures.json').read_text())
 for basis in ['mass','mole']:
  sub(basis.title()+' fractions')
  rows=[[k[len(basis)+1:],str(r['tp'])+'/'+str(r['positive']),r['fp'],pct(r['precision']),pct(r['recall']),str(r['maxima_correct'])+'/'+str(r['sweeps']),dec(r['composition_mae'],3),dec(r['recovery_mae'],3)]for k,r in mix.items() if k.startswith(basis+'_')]
  grid(['Model','Hits / true','FP','Precision','Recall','Best / grids','MAE z','MAE R'],rows,[134,63,36,58,53,79,51,52],19,8.4)
 caption('MAE z measures absolute composition error on the stated basis. MAE R measures error in theoretical fractional recovery after accounting for dilution. A dash denotes undefined precision because the model raised no alerts.')
 footer('benchmarks/phase_2/final/mixtures.json')
 begin('All 480 few-shot results')
 learning=read(F/'learning.csv');assert len(learning)==480
 policies={'integrated':'Integrated variance reduction','similar':'Similar solvents','diverse':'Diverse solvents','entropy':'Highest marginal variance','random':'Seeded random selection'}
 nr=0
 for cohort in ['fixed','available']:
  for policy,name in policies.items():
   sel=[r for r in learning if r['population']==cohort and r['policy']==policy]
   assert len(sel)==48
   desc='The same 258 panels from 33 compounds support every budget.' if cohort=='fixed' else 'All eligible panels at each budget. The population changes as more references are required.'
   header('05   /   Few-shot results',name+'   /   '+('fixed' if cohort=='fixed' else 'available'),desc+' Each panel has three hidden queries. The 95% interval compares component MAE to the matched offset.')
   rows=[]
   for r in sel:
    rows.append([r['k'],r['model'],r['panels'],r['groups'],dec(r['mae']),dec(r['rmse']),pct(r['top1']),dec(r['interval_width'],2),pct(r['group_coverage']),f"{dec(r['lo'],3)} to {dec(r['hi'],3)}"])
   nr+=len(rows)
   grid(['K','Method','Panels','Groups','MAE','RMSE','Top 1','Width','Cover','95% vs offset'],rows,[21,82,43,44,46,46,46,40,47,111],10.8,7.7,(0,1),8)
   caption('K counts revealed measurements. Width is the mean full 90% interval in log10 x. Cover measures simultaneous component coverage. The attached learning.csv includes raw invalid counts, panel coverage and the solvent-median comparison.')
   footer('benchmarks/phase_2/final/learning.csv   /   '+cohort+'   /   '+policy)
 assert nr==480
 begin('Cooling and experimental decisions')
 cool=json.loads((F/'cooling.json').read_text())
 header('06   /   Process decisions','Recovery floors and loading sensitivity','The same 237 menus are screened at two initial saturation fractions and three recovery floors. Risk is failed choices per selection. Retention is valid choices per feasible menu.')
 for load in ['1','0.8']:
  sub('Initial loading at '+pct(load)+' of hot saturation')
  rows=[]
  for floor in ['0.5','0.75','0.9']:
   for k,name in [('raw','Direct T'),('inv','Reciprocal T'),('m05','+5 points'),('m10','+10 points'),('bound','Upper bound')]:
    r=cool['screens']['_'.join([load,floor,k])]
    rows.append([pct(floor),name,r['feasible'],r['selected'],r['violations'],r['valid'],pct(r['risk']),pct(r['retention']),r['abstained']])
  grid(['Floor','Rule','Feasible','Chosen','Failed','Valid','Risk','Retained','Abstain'],rows,[49,96,58,57,50,46,50,64,56],14.6,8.5,(0,1),5)
 caption('Moving the floor changes which menus are feasible. Only the saturated 75% comparison determines the registered gate. No individual chemical is approved by this historical exercise.')
 footer('benchmarks/phase_2/final/cooling.json   /   screens')
 for i,budgets in enumerate([['0','1','2','3'],['5','10','20pct','all']]):
  header('06   /   Process decisions','Sequential cold checks   /   '+str(i+1)+' of 2','Each policy starts from two measured temperatures per solvent. Only checked cold outcomes are revealed. The random row averages 32 paths. Other policies follow fixed choices.')
  rows=[]
  for b in budgets:
   for pol in ['random','uniform','diverse','high','low','uncertainty','information','ei','loss','constraint']:
    r=cool['policies'][b+'_'+pol]
    rows.append([b.replace('pct','%'),pol,dec(r['checks'],2),pct(r['hit']),pct(r['top3']),dec(r['regret'],5),pct(r['failed']),pct(r['valid']),pct(r['missed'])])
  grid(['Budget','Policy','Checks','Best','Top 3','Regret','Failed','Valid','Missed'],rows,[50,89,53,53,53,60,56,55,57],12.4,8.1,(0,1),10)
  caption('Checks are the mean per menu, capped by available candidates. Regret is recovery lost against the true best. Failed, valid and missed are fractions of all menus under the separate 75% floor decision. Missed means abstaining despite an available feasible option.')
  footer('benchmarks/phase_2/final/cooling.json   /   policies and workload.csv')
 begin('Statistical checks and audit')
 ver=json.loads((F/'reference_check.json').read_text())
 for k,title,desc in [('paired_loss','Decision loss against six control policies','Fixed 20% budget. Each difference is the loss policy minus the control. Positive is favorable for hits and valid choices. Negative is favorable for regret and failures.'),('mixture_deltas','Matched mixture error differences','Differences are signed log10 MAE relative to the historical formulation for endpoint-only arms and constant excess for one-interior-point arms. Negative favors the listed model.')]:
  header('07   /   Verification',title,desc)
  rows=[[model,v[0],dec(v[1],5),dec(v[2],5),dec(v[3],5)] for model,v in ver[k].items()]
  grid(['Comparison','Groups','Mean delta','95% low','95% high'],rows,[211,66,83,83,83],19,9.2,bands=4 if k=='paired_loss' else 1)
  caption('The independent Python reference averages paired differences within each connected component, then weights components equally. Percentile endpoints use 2,000 resamples of whole components. These exploratory intervals have no multiplicity correction.')
  footer('benchmarks/phase_2/final/reference_check.json   /   '+k)
 chapter('07   /   Verification','Reproduction and numerical verification',D/'verification.md')
 chapter('07   /   Verification','Phase 1 independent audit','research/audit/independent_audit.md')
 begin('Competitive and commercial research')
 chapter('08   /   Market evidence','Direct comparison and exposure audit',ROOT/'competition.md')
 chapter('08   /   Market evidence','Competitive positioning','research/competitors/competitive_positioning.md')
 chapter('08   /   Market evidence','What a pilot must demonstrate','research/competitors/differentiation_strategy.md')
 competitors=read('research/competitors/competitor_matrix.csv')
 for k in range(0,len(competitors),2):
  header('08   /   Market evidence','Alternative workflows   /   '+str(1+k//2)+' of 9','Public documentation and open comparisons. Unreported capabilities remain unknown. A documented feature is not a measured accuracy result.')
  for r in competitors[k:k+2]:
   sub(r['alternative'])
   for label,keys in [('Approach',['method','solvent_screen']),('Mixtures and T',['mixture','temperature','crystallization']),('Implementation',['uncertainty','api','deployment']),('Commercial',['pricing','customer_evidence']),('Comparison',['integration','scientific_limitation','differentiation_test'])]:
    a,h=make(' '.join(r[s].rstrip('.')+'.' for s in keys),411,8.8,11.7)
    line(L,y,R,y)
    text(L+2,y+13,label,'b',8.5,muted)
    a.drawOn(c,L+112,H-y-h-4);y+=h+8
   refs=' &nbsp; / &nbsp; '.join(f'<link color="{teal}" href="{escape(url)}">Source {i+1}</link>'for i,url in enumerate(r['source_urls'].split()) if url.startswith('https://'))
   y+=para(L+112,y,411,refs,8.5,11.4)+15
  footer('research/competitors/competitor_matrix.csv   /   Public capabilities and unresolved tests')
 chapter('08   /   Market evidence','Laboratory workflows and market scenarios','research/market/market_analysis.md')
 chapter('08   /   Market evidence','Commercial strategy and buying hypotheses','research/market/commercial_strategy.md')
 chapter('08   /   Market evidence','Customer pain points','research/market/customer_pain_points.md')
 chapter('08   /   Market evidence','Original discovery and interview design','research/market/customer_discovery_plan.md')
 prospects=read('research/market/customer_prospects.csv')
 for k in range(0,len(prospects),7):
  header('08   /   Market evidence','Potential pilot organizations   /   '+str(k//7+1)+' of 3','Candidates for future authorized conversations. Source links open the public evidence. No outreach, buying intent or agreed price is implied.')
  for r in prospects[k:k+7]:
   sub(r['tier']+'    /    '+r['organization']+'    -    '+r['segment'])
   caption('['+r['observed_signal']+']('+r['evidence_url']+')')
   caption('**Discovery test**  '+r['discovery_test'])
   line(L,y,R,y);y+=5
  footer('research/market/customer_prospects.csv   /   Original evidence and discovery hypotheses')
 chapter('08   /   Market evidence','Rights and patent review','research/intellectual_property/rights_review.md')
 chapter('08   /   Market evidence','Proposed pilot and return on investment',D/'pilot.md')
 begin('Risk register and Phase 3 handoff')
 gaps=read(D/'blockers.csv');assert len(gaps)==22
 for first in (0,11):
  header('09   /   Decision gates','Risk register   /   '+('1 of 2' if first==0 else '2 of 2'),'Each entry separates the evidence in hand from the condition for release. A critical blocker overrides an aggregate gain.')
  for j,r in enumerate(gaps[first:first+11]):
   title=r['id']+'     '+r['issue']
   status=r['severity'].upper()+'    /    '+r['status'].replace('_',' ')
   a,h=make(r['evidence'].strip('.')+'.',230,8.7,11.2)
   b,bh=make('**Gate**  '+r['release_requirement'][0].upper()+r['release_requirement'][1:]+'.',256,8.7,11.2)
   height=max(h,bh)+26
   box(L,y,B,height,white if j%2==0 else faint)
   text(L+8,y+13,title,'b',9.4,teal);text(R-8,y+13,status,'b',7.7,amber if r['severity']=='critical' else muted,'right')
   a.drawOn(c,L+8,H-y-19-h);b.drawOn(c,L+260,H-y-19-bh);y+=height
  footer('reports/phase_2/blockers.csv   /   Status at the close of the retrospective study')
 chapter('09   /   Decision gates','Phase 3 engineering handoff',D/'phase_3.md')
 appendix=finish()
 print('SECTIONS',sections)
 files=[D/'scores.csv',D/'results.json',D/'targets.csv',D/'blockers.csv',F/'learning.csv',F/'workload.csv',F/'reference_check.json',BASE/'counts.csv',BASE/'feos.csv',BASE/'fastsolv.json',BASE/'fastsolv_delta.json',BASE/'performance.csv',BASE/'gpu.csv',BASE/'bitmako.csv',Path('DATASET_REGISTRY.csv'),ROOT/'acquisition.tsv',ROOT/'article_index.csv',ROOT/'journal_measurements.csv',ROOT/'journal_results.json',ROOT/'rust_licenses.csv',Path('research/market/unit_economics.csv'),Path('research/market/assumptions.csv'),Path('research/market/sensitivity.csv'),Path('research/market/customer_prospects.csv'),Path('research/competitors/competitor_matrix.csv'),D/'roi.csv',Path('research/literature/literature_catalog.csv'),Path('research/thermodynamics/parameter_requirements.csv'),Path('research/thermodynamics/model_comparison.csv'),BASE/'science.sha256']
 assert len(set(p.name for p in files))==len(files)
 primary=PdfReader(mainpath)
 historical=PdfReader('output/pdf/SolventIQ-Phase-1.pdf')
 assert len(primary.pages)==18 and len(historical.pages)==28 and len(appendix.pages)==idx
 first=19;last=first+idx
 newcanvas()
 box(0,0,W,H,paper);box(0,0,W,206,ink)
 box(L,33,11,11,sea);text(L+20,43,'SOLVENTIQ     /     PHASE 2','b',10,white)
 text(R,43,'20 DEC 2026     /     INTERNAL RESEARCH','b',8.2,sea,'right')
 text(L,100,'Solubility and solvent selection','db',28,white)
 text(L,137,'for cooling crystallization','db',28,sea)
 text(L,174,'Complete scientific report     /     Methods, results and commercial evaluation','r',11,white)
 text(L,235,'Contents','db',18,ink)
 text(R,234,'SELECT A SECTION TO OPEN IT','b',8,teal,'right')
 toc=[('Phase 2 findings and decision',1)]+[(n,first+p-1)for n,p in sections]+[('Original Phase 1 study',last),('Embedded data and file guide',last+28)]
 for i,(key,start)in enumerate(toc):
  pos=255+i*32
  if i==0 or i==len(toc)-2:box(L,pos,B,32,mint)
  text(L+10,pos+20,f'{i+1:02d}','b',8.8,teal);text(L+44,pos+20,key,'b' if i in (0,len(toc)-2) else 'r',10.6,ink)
  stop=toc[i+1][1] if i+1<len(toc) else start+1
  text(R-10,pos+20,f'{start+1} - {stop}' if stop>start+1 else str(start+1),'b',9.3,teal,'right')
  line(L,pos+32,R,pos+32)
 y=255+len(toc)*32+21
 para(L,y,B,'Page ranges above count from this cover. The studies retain their original printed numbering. Pages marked S belong to the supplement. Phase 2 revisits Phase 1 on different populations. Compare methods within matched cohorts.',9.5,13.6,color=muted)
 line(L,737,R,737);text(L,757,'RESEARCH USE ONLY','b',8.2,teal);text(R,757,f'{last+29} PAGES     /     {len(files)} EMBEDDED FILES','b',8.2,teal,'right')
 c.showPage()
 box(0,0,W,H,paper);text(L,42,'SOLVENTIQ     /     COMPANION DATA','b',9,teal);line(L,55,R,55)
 text(L,88,'Embedded data and file guide','db',21)
 y=107+para(L,107,B,'Open the attachments panel in a PDF reader that supports embedded files. Tables in the report are rounded for readability. The CSV and JSON files retain the stored precision. The full experimental archives and fitted model weights remain separate.',10,14.5,color=muted)+14
 purposes=['108 final model comparisons','Consolidated scientific results','Scientific acceptance gates','22 risks and release conditions','480 reference-budget results','80 replay-policy summaries','Independent verification and paired intervals','Partition and cohort counts','PC-SAFT development probe','External model comparison','External model paired uncertainty','CPU performance','Accelerator kernel check','Exact similarity comparison','Phase 1 acquisition ledger','Phase 2 acquisition ledger','Journal sources and article identifiers','Extracted observations with provenance','Journal transfer diagnostics','Rust dependency declarations','Illustrative business scenarios','Inputs to business scenarios','Commercial parameter sensitivity','Prospective organizations and evidence','Documented alternative capabilities','Blank pilot cost template','Publication attribution and reuse notes','Physical model inputs and constraints','Thermodynamic method comparison','SHA-256 digests of 44 frozen results']
 assert len(purposes)==len(files)
 grid(['File name','Purpose'],[(p.name,s) for p,s in zip(files,purposes)],[192,334],17,8.7,(0,1))
 assert y<733
 line(L,740,R,740);text(L,759,'SOLVENTIQ    /    RESEARCH ARCHIVE','b',8,teal);text(R,759,'END OF REPORT','b',8,muted,'right')
 c.showPage()
 guide=finish()
 writer=PdfWriter()
 writer.add_page(guide.pages[0])
 writer.append(primary,import_outline=False)
 writer.append(appendix,import_outline=False)
 writer.append(historical,import_outline=False)
 writer.add_page(guide.pages[1])
 assert len(writer.pages)==last+29
 writer.add_metadata({'/Title':'SolventIQ | Complete Phase 2 scientific report','/Author':'SolventIQ','/Subject':'Solvent selection and feasibility of equilibrium cooling crystallization'})
 writer.add_outline_item('Contents',0)
 def old_outline(reader,start,parent):
  def subnodes(tree,parent):
   entry=parent
   for node in tree:
    if isinstance(node,list):subnodes(node,entry)
    else:
     n=reader.get_destination_page_number(node)
     if n is not None and n>=0:entry=writer.add_outline_item(node.title,n+start,parent=parent)
  subnodes(reader.outline,parent)
 for i,(name,start) in enumerate(toc):
  dest=writer.add_outline_item(name,start,is_open=False)
  top=255+i*32
  writer.add_annotation(0,Link(rect=(L,H-top-32,R,H-top),target_page_index=start,fit=Fit.fit()))
  if start==1:old_outline(primary,start,dest)
  elif start==last:old_outline(historical,start,dest)
  elif first<=start<last:
   for n,subname in marks:
    if start<=first+n-1<toc[i+1][1]:writer.add_outline_item(subname,first+n-1,parent=dest)
 for p in files:writer.add_attachment(p.name,p.read_bytes())
 writer.page_mode='/UseOutlines'
 dest=Path(out)
 stage=dest.with_suffix('.building.pdf')
 writer.write(stage)
 test=PdfReader(stage)
 assert len(test.pages)==last+29 and len(test.pages[0]['/Annots'])==len(toc)
 for ref,(_,target) in zip(test.pages[0]['/Annots'],toc):
  assert ref.get_object()['/Dest'][0]==test.pages[target].indirect_reference
 for p in files:assert test.attachments[p.name]==[p.read_bytes()]
 for reader,start in [(primary,1),(historical,last)]:
  for j,p in enumerate(reader.pages):
   assert test.pages[start+j].extract_text()==p.extract_text(),(start,j)
 stage.replace(dest)
 print('Verified',last+29,'pages,',len(files),'files,',len(toc),'navigation links')
