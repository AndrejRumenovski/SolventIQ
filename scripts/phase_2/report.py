"""Typeset the local decision report. Numerical inputs come from Rust artifacts."""
import json,csv,os,math,sys
from pathlib import Path
from io import BytesIO
from complete_report import assemble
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
L=43;R=W-L;B=R-L
out=BytesIO()
Path('output/pdf').mkdir(exist_ok=True,parents=True)
c=Canvas(out,pagesize=(W,H),invariant=1,pageCompression=1)
c.setTitle('SolventIQ | Phase 2 | What a measurement buys')
c.setAuthor('SolventIQ')
c.setCreator('SolventIQ / local research report')
c.setSubject('Measured solubility, solvent selection and conditional development gates')
idx=0;y=0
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
def page(section,title,deck):
 global y,idx
 idx+=1;c.bookmarkPage(str(idx));c.addOutlineEntry(title,str(idx))
 box(0,0,W,H,paper);box(L,31,10,10,teal)
 text(L+17,40,'SOLVENTIQ     /     PHASE 2', 'b',8.5,teal)
 text(R,40,(section.split('   /')[0]+(f'   /   {idx:02d}' if idx>2 else '')).upper(),'b',8.5,muted,'right');line(L,54,R,54)
 sz=24
 while fm.stringWidth(title,'db',sz)>B:sz-=.5
 text(L,92,title,'db',sz)
 y=107+para(L,107,B,deck,12,17,'r',muted)+17
def head(s):
 global y
 text(L,y+12,s,'b',11.7,teal);y+=20
def p(s):
 global y
 y+=para(L,y,B,s)+13
def gap(n=8):
 global y
 y+=n
def note(title,s):
 global y
 h=para_height(s,B-31,10,14)+39
 box(L,y,B,h,mint);box(L,y,3,h,teal)
 text(L+14,y+17,title,'b',10,teal)
 para(L+14,y+23,B-30,s,10,14)
 y+=h+16
def para_height(s,w,sz,lead):
 return Paragraph(s,ParagraphStyle('m',fontName='r',fontSize=sz,leading=lead)).wrap(w,820)[1]
def table(headers,rows,widths,sz=9.4):
 global y
 assert sum(widths)==526, widths
 for j,row in enumerate([headers]+list(rows)):
  assert len(row)==len(widths)
  cells=[escape(str(v)) for v in row];f='b' if j==0 else 'r';size=sz if j else min(9.,sz)
  lead=size+3.2
  h=max(Paragraph(s,ParagraphStyle('row',fontName=f,fontSize=size,leading=lead)).wrap(w-16,500)[1] for s,w in zip(cells,widths))+12
  box(L,y,B,h,ink if not j else white if j%2 else faint);x=L
  for s,w in zip(cells,widths):
   para(x+8,y+5,w-16,s,size,lead,f,white if not j else ink);x+=w
  y+=h
 line(L,y,R,y);y+=15
def bars(rows,maximum,label):
 global y
 text(L,y+9,label,'b',8.5,muted);y+=20
 for caption,v,display,color in rows:
  text(L,y+12,caption,'r',9.3);box(L+155,y+3,305,9,faint);box(L+155,y+3,305*v/maximum,9,color);text(R,y+12,display,'b',9.3,color,'right');y+=22
 y+=9
def end(sources):
 global y
 print('%02d body ends %.1f'%(idx,y))
 if y>703:print('OVERFLOW',idx,y)
 line(L,707,R,707)
 h=para(L,715,B,sources,8,11,'r',muted)
 if h>34: print('SOURCE HEIGHT',idx,h)
 text(L,765,'20 DEC 2026     /     INTERNAL RESEARCH','b',8,teal)
 text(R,765,f'{idx:02d}','b',9,ink,'right')
 c.showPage()
def ref(url,label):
 return '<link color="#006D65" href="'+url+'">'+label+'</link>'
base=Path("benchmarks/phase_2")
def j(name):return json.loads((base/'final'/(name+'.json')).read_text())
def fmt(x):return '—' if x is None else f'{x:.4f}'
def pct(x):return '—' if x is None else f'{x*100:.1f}%'
def field(x):return '—' if not x else fmt(float(x))
def u(k,label):return ref("https://zenodo.org/records/"+str(k),label)
def source(s):return "Local evidence   /   benchmarks/phase_2/"+s
def dot(x,v,color):
 c.setFillColor(C(color));c.circle(x,H-v,3.4,fill=1,stroke=0)
def metric(x,t,s,v,n):
 text(x,t,s,'b',8.8,sea);text(x,t+36,v,'db',26,white);text(x,t+54,n,'r',8.8,'#D9E6E3')
def chart(x0,y0,width,height,series,ticks):
 for t in ticks:
  a=y0+height*(1-t/ticks[-1])
  line(x0,a,x0+width,a,rule)
  text(x0-10,a+3,str(t),'r',8.5,muted,'right')
 for i,q in enumerate(K):
  xx=x0+width*i/5;text(xx,y0+height+16,str(q),'b',9,muted,'center')
 for n,(label,vs,col)in enumerate(series):
  xx=x0+155*n;dot(xx,y0-25,col);text(xx+8,y0-22,label,'b',8.8,col)
  pts=[(x0+width*i/5,y0+height*(1-v/ticks[-1])) for i,v in enumerate(vs)]
  for a,b in zip(pts,pts[1:]):line(*a,*b,col,1.7)
  for a in pts:dot(*a,col)
 text(x0+width/2,y0+height+33,'Reference measurements per panel','r',9,muted,'center')
A=j('blind');G=j('graph');M=j('mixtures');U=j('external');V=j('reference_check');Q=j('cooling');K=[0,1,2,3,5,10]
F={(r['population'],r['policy'],int(r['k']),r['model']):r for r in csv.DictReader(open(base/'final/learning.csv'))}
def few(k,m='kriging',scope='fixed',policy='integrated'):return F[scope,policy,k,m]
idx=1;c.bookmarkPage('1');c.addOutlineEntry('Decision', '1')
box(0,0,W,H,ink);box(L,47,12,12,sea)
text(L+21,58,'SOLVENTIQ    /    SCIENTIFIC RESEARCH','b',10,white)
text(R,58,'PHASE 2    •    20 DEC 2026','b',9,sea,'right')
line(L,78,R,78,'#456770')
text(L,164,'What a measurement','db',40,white)
text(L,216,'buys','db',40,sea)
para(L,249,480,'A retrospective test of solubility prediction, solvent choice and cooling crystallization in Rust',16,23,'r','#E0F2EE')
line(L,352,R,352,'#456770')
metric(L,388,'BLIND PREDICTION','0.725','MAE on 247 held-out groups')
metric(L+188,388,'ONE REFERENCE','0.451','MAE on 203 eligible groups')
metric(L+370,388,'COLD CHECKS','456','237 historical menus')
line(L,477,R,477,'#456770')
text(L,520,'DECISION    /    RESEARCH ONLY','b',10,sea)
para(L,543,B,'Advance measurement-assisted screening to a locked external study. Keep autonomous solvent selection and mixture optimization disabled. No commercial release is justified.',15.4,23,'d',white)
para(L,683,B,'Errors are mean absolute differences in log₁₀ mole fraction. The three results above describe different tasks and populations. Recovery is an equilibrium calculation. Laboratory yield, savings and buyer demand remain unverified.',9.8,14,'r','#C9DEDA')
c.showPage()
page('Decision','Where the evidence holds','The largest gains came from observing the same compound. A simple correction remained competitive, especially when selecting a solvent.')
table(['Research gate','Matched evidence','Decision'],[
('Blind MAE < 0.50','0.7250 enhanced forest against 0.7753 refit forest.','Miss'),
('One reference < 0.40','0.4509 broad, 0.3169 on the 33-compound large-panel subset.','Miss broadly'),
('Endpoints < 0.15','0.1910 mole and 0.2039 mass at the best observed arm for each.','Miss'),
('Recall > 70% at >= 50% precision','Mole forest 62.9% recall and 40.5% precision. One more composition changes the task.','Miss'),
('Article coverage >= 90%','136 of 151 historical NIST papers fully covered. Mean full width 0.549 log units.','Numerical only'),
('Failures < 5%, retention >= 90%','A five-point margin failed 1 of 152 selections and retained 151 of 189 feasible panels.','Miss jointly'),
('Experimental advantage','Loss rule found four more winners than checking the highest forecast first, with one more failed choice.','Inconclusive')],[147,285,94],9.2)
note('What could earn a pilot','An auditable shortlist that records reference measurements, preserves solid identity and reports when evidence is insufficient. A useful pilot must beat the customer’s actual worksheet under identical information and constraints.')
p('Pages 3–5 cover evidence and blind models. Pages 6–9 cover reference budgets and physics. Pages 10–14 cover mixtures, uncertainty and decisions. Pages 15–18 cover deployment, competitive evidence and validation.')
end(source('protocol.md, engineering.md, final/*.json, final/learning.csv and final/workload.csv. All comparisons are retrospective.'))
page('Evidence','A new split of historical evidence','The final assignment was frozen before fitting. Earlier work already used these releases, so the new split does not establish prospective independence.')
table(['Pure-solvent cohort','Rows','Solutes','Systems','Papers','Groups'],[(name,f"{int(r['rows']):,}",r['solutes'],r['systems'],r['papers'],r['groups']) for r,name in zip([t for t in csv.DictReader(open(base/'counts.csv')) if t['fold']=='0'],['Broad','Higher quality','Explicit form label','Strict inherited','DSC-supported','Recorded change'])],[161,71,70,79,69,76])
head('What constitutes an independent group')
p('The two primary releases contain 125,752 pure records and 175,166 mixture records. Link normalized DOI to every solute across both releases, including endpoints. Standard InChIKey connectivity groups 1,742 raw solutes into 1,699 blocks linked to 2,235 papers. Their bipartite graph has 1,295 components.')
p('Fold 0 was held for scoring, fold 1 for calibration and fold 2 for development. Refit used folds 2–4. We used SHA-256 of the lowest connectivity key with a fixed namespace. Independent RDKit and graph traversal reproduced every assignment. Stereo, fragments and source form labels remain distinct within groups.')
note('Historical replay','A scratch copy of commit 317d221 reproduced the original scientific and commercial hashes. The old forest MAE of 0.7272 and the old one-reference MAE of 0.6077 remain regression checks. Only same-row comparisons on the new assignment support improvement claims.')
end(u(22648301,'BigSolDB 2.2')+'   /   '+u(18660057,'MixtureSolDB')+'   /   '+source('partitions.csv, counts.csv, baseline.txt and final/reference_check.json. Masks overlap.'))
page('Evidence','Which data add information?','The new archive holds 65 files including metadata, code and weights. We recorded 3,436,598,402 bytes and a SHA-256 digest per file. Raw material stays outside Git.')
table(['Source','Verified scope','Permitted interpretation'],[
('BigSolDB legacy','54,273 rows and 771 papers','50,321 exact row matches in v2.2. Use for overlap.'),
('Seven journal articles','439 measured cells across three articles and 403 source conditions','36 repeated endpoint conditions and 12 historical match candidates. Separate checks.'),
('PubChemQC surface profiles','361,583 profiles, 334,714 distinct keys','851 keys overlap the identity file. Calculated features only.'),
('Deep eutectic mixtures','401 entries and 152 unordered pairs','Melting data with different physical scope.'),
('COSMOSol / FastSolv','Polymer-additive archive and four model checkpoints','Evaluation resources. No added experimental count.'),
('Kinetics / OSF / Mendeley','Embargo, restricted record and 12 HTTP 403 payloads','No restricted data accessed.')],[147,153,226],9.2)
head('Limits of retrospective curation')
p('Across the full pure release, 110,939 rows lack an explicit form label, 1,956 signal change, 319 lack a usable solvent representation, and 59 belong to conflicting repeats. Indicators overlap. We kept 124,803 broad observations after excluding conflict groups, exact duplicates and unparsed structures.')
p('A label alone does not prove a common solid. The higher-quality rule asks for equilibrium, XRD before and after, no reported transformation and a compatible temperature. Independent laboratory teams and experimental batches cannot be recovered reliably from DOIs.')
end('Archive   /   research/phase_2/acquisition.tsv and journal_measurements.csv. '+u(6984601,'Legacy BigSolDB')+'   /   '+u(20672192,'Profiles')+'   /   '+u(10804252,'Eutectics')+'   /   '+u(22206951,'COSMOSol')+'   /   '+u(20816635,'Kinetics')+'   /   '+u(21813316,'OSF'))
page('Molecular models','Blind accuracy improved modestly','All models below saw the same 24,129 held-out measurements from 315 solutes. A richer forest produced the lowest observed error.')
bars([(s,d[k]['mae'],fmt(d[k]['mae']),teal if k=='extended' else muted) for s,d,k in [('Solvent median',A,'median'),('Descriptor ridge',A,'ridge'),('ECFP4 kernel',A,'kernel'),('Atom pooling',G,'atoms'),('Bond messages',G,'message'),('Forest, historical recipe',A,'rf'),('Gradient boost',A,'boost'),('Joint graph interaction',A,'product'),('Fixed blend',A,'blend'),('Enhanced forest',A,'extended')]],1.,'MEAN ABSOLUTE ERROR    /    LOWER IS BETTER')
p('The enhanced forest adds donor–acceptor cross terms, surface area relative to mass, polarity and flexibility proxies, solvent similarity and crude SMILES motif counts. Tree count and depth also change. This comparison cannot assign the gain to a single descriptor.')
note('Paired evidence','The mean component difference against the refitted historical forest was -0.0451 log units. The 95% component bootstrap interval was -0.0673 to -0.0230. The test set informed this descriptive ordering, so the next evaluation must fix one model in advance.')
p('A learned bond-weighted message and embedding products improved atom pooling. The graph head still missed the simpler enhanced forest. It has one neighborhood step and limited stereochemical resolution. No pretrained checkpoints entered the Rust fit.')
end(source('final/blind.json and final/graph.json. Component intervals use 2,000 fixed-seed draws. No adjustment for exploratory model comparisons.'))
page('Conditioning','Two to five measurements carry most of the gain','Every point on the primary curve uses the same 258 isothermal panels from 33 held-out compounds. The model predicts three previously hidden solvents per panel.')
chart(L+33,y+38,465,159,[(label,[float(few(k,m,policy=pol)['mae']) for k in K],color)for label,m,pol,color in [('Kernel, selected','kriging','integrated',teal),('Offset, selected','offset','integrated',amber),('Kernel, random','kriging','random',muted)]],[0,.2,.4,.6,.8]);y+=249
table(['References','Kernel MAE','Offset MAE','Best of three','90% width','Group cover'],[(str(k),field(few(k)['mae']),field(few(k,'offset')['mae']),pct(float(few(k)['top1'])),field(few(k)['interval_width']),pct(float(few(k)['group_coverage']))) for k in K],[79,92,89,94,80,92],9)
p('Conditioning uses a shared compound residual and a Gaussian solvent covariance. Integrated variance reduction selects references using only the query structures and the remaining pool. Every offset comparator receives the same measurements. An additive offset cannot change the ranking.')
end(source('final/learning.csv. Equal spacing denotes the six tested budgets. Group coverage uses a separate component maximum calibration for each budget. Width is the mean full log₁₀ interval.'))
page('Conditioning','The broad one-shot target remains open','The dense-panel result is informative but selective. Fewer than one in seven compounds eligible for one measurement can support ten references and three targets.')
table(['References','Panels','Solutes','Groups','MAE','Best of three','Width'],[(k,r['panels'],r['solutes'],r['groups'],field(r['mae']),pct(float(r['top1'])),field(r['interval_width']))for k in K for r in [few(k,scope='available')]],[87,66,67,70,73,96,67],9)
head('The simple baseline matters')
p('At one reference, selected kernel conditioning reached 0.4509 against 0.4754 for a constant residual correction, 0.5061 for the corrected solvent median and 0.5355 for kernel conditioning on a seeded random solvent. The component difference against the same-reference offset was -0.0165 [-0.0271, -0.0049].')
p('Best-of-three accuracy moved from 55.01% to 55.01% at displayed precision. A large improvement in absolute solubility can leave the solvent order unchanged. At five references the available population shrinks to 141 compounds. Only the fixed cohort isolates the effect of additional information.')
note('Reconstruction','A separate NumPy solve rebuilt the reference sequence and posterior using the original candidate order, Rust input features and frozen blind predictions. All 30,516 integrated predictions agreed within 2.7 × 10⁻¹⁵ log units. Shared features are a remaining dependency.')
end(source('final/learning.csv and final/reference_check.json. Random, diversity and marginal variance share the same first pick because the prior has constant diagonal.'))
page('Thermodynamics','Thermal information helps on matched systems','The matched DSC comparison covers 9,238 rows, 977 chemical systems and 86 components. Those systems are selected for thermal evidence, equilibrium and diffraction support.')
th=j('thermal');tc=j('thermal_conditioned')
table(['Approach','Full DSC','Matched zero','Matched one'],[(name,fmt(th[k]['mae']),fmt(tc['zero_'+k]['mae']),fmt(tc['one_'+k]['mae'])) for k,name in [('ideal','Ideal solid'),('structure','Molecular features'),('form','Molecular and phase labels'),('thermal','Thermal features'),('residual','Ideal plus learned residual'),('residual_form','Residual with phase context')]],[209,94,112,111])
p('For T below the supported melting point, ln a = -ΔHₘ/R × (1/T - 1/Tₘ). The solid contribution assumes zero heat-capacity difference. The forest learns log₁₀ x - log₁₀ a. A finite residual defines an effective positive activity coefficient but includes measurement and solid-state errors.')
p('The residual reduced component MAE by 0.0669 [0.0081, 0.1247] against molecular features. Adding a label to the structure-only model worsened row error. In 2,538 matched queries across 82 groups with one available reference, the residual reached 0.4224. These are separate cohorts from the main learning curve.')
note('FeOs coverage probe','Exact identifiers supported only 104 development rows across 14 systems and two solutes. Zero-interaction PC-SAFT achieved 0.2248 against ideal 0.3226, learned residual 0.4442 and direct 0.6208. No matched published binary parameters. A liquid root is insufficient evidence of phase stability.')
end(source('final/thermal*.json, feos.csv and feos.json. '+ref('https://doi.org/10.1021/acs.iecr.3c02255','Esper parameters')+'   /   '+ref('https://doi.org/10.1007/s10765-023-03290-3','Rehner pairs')+'   /   '+ref('https://doi.org/10.1021/acs.molpharmaceut.5c01889','PC-SAFT and ML')))
page('Temperature','Temperature direction changes the winner','Each two-point prediction uses the same anchors within a direction. The cold test extrapolates from a midpoint and the hottest value. This differs from transfer to a new solvent.')
table(['Model','Cold end','Interior','Hot end'],[(label,*[fmt(j('temp2_'+d)[k]['mae']) for d in ['cold','middle','hot']])for k,label in [('constant','Nearest constant'),('direct','Direct T'),('inverse','Reciprocal T'),('gp','Gaussian process'),('selector','Training-only selector')]],[205,107,107,107])
p('The 2,675 eligible series span 241 components. For direct cold prediction the error rose from 0.0471 at gaps up to 15 K to 0.0658 beyond 15 K. We excluded 34 series with reported transitions from the primary analysis. Unknown form remains a major source of uncertainty.')
table(['Three-point comparison','Cold end','Interior','Hot end'],[(label,*[fmt(j('temp3_'+d)[k]['mae']) for d in ['cold','middle','hot']])for k,label in [('segment','Local linear segment'),('shape','Turning-point guard'),('gp','Gaussian process'),('apelblat','Modified Apelblat')]],[205,107,107,107])
note('How to use these comparisons','Local segments beat the exact three-point Apelblat fit on the cold end. The training-only selector gave small two-point gains. External article uncertainty includes zero for the difference between direct and reciprocal fits. Keep both worksheet controls.')
end(source('final/temp2_*.json, final/temp3_*.json and final/temperature_strata.json. Comparison within a table fixes measurement count. Three-point analyses add an interior measurement.'))
page('Binary liquids','Average accuracy can hide missed maxima','An enhancement means an interior observation exceeds both measured endpoints by more than 0.1 log unit. These are point-level events within grouped composition sweeps.')
def mixrows(keys):
 for k,label in keys:
  r=M[k];yield(label,fmt(r['regression']['mae']),f"{r['tp']} / {r['positive']}",r['fp'],pct(r['precision']),pct(r['recall']))
ms=[('phase1','Historical ridge'),('rk','Excess expansion'),('forest','Composition forest'),('detector','Oversampled event head')]
for basis,label in [('mass','Mass fraction   /   10,544 queries, 41 groups'),('mole','Mole fraction   /   5,459 queries, 36 groups')]:
 head(label)
 table(['Endpoints only','MAE','Detected','False +','Precision','Recall'],mixrows([(basis+'_'+k,v) for k,v in ms]),[154,67,87,68,78,72],9)
p('A straight interpolation between endpoints cannot represent an interior maximum. The historical ridge allowed curvature but strongly shrank the upper tail. The forest recovered more peaks while generating 522 false alarms on the mole basis. Oversampling alone did not repair the imbalance. Its regression output is the forest.')
p('The mass-basis expansion lowered row MAE to 0.2039. Its paired component difference was -0.0018 [-0.0398, 0.0317]. The data do not support a robust endpoint-only advantage.')
end(source('final/mixtures.json and final/reference_check.json. Event precision is undefined without positive predictions. No mass–mole pooling, interpolation across phase changes or unrestricted recommendations.'))
page('Binary liquids','One interior point changes the task','The nearest observed composition to one half is revealed once and removed from every target set, including the matched endpoint control. The anchor may itself be the observed peak.')
ms=[('blind','Forest, no anchor'),('linear_segment','Local segments'),('constant_excess','Constant excess'),('gp','Forest plus kernel'),('rk_gp','Expansion plus kernel')]
for basis,label in [('mass','Mass fraction   /   9,253 remaining queries, 40 groups'),('mole','Mole fraction   /   4,718 remaining queries, 36 groups')]:
 head(label)
 table(['Method','MAE','Detected','False +','Precision','Recall'],mixrows([(basis+'_one_'+k,v) for k,v in ms]),[154,67,87,68,78,72],9)
p('For the mole task the simple excess correction detected 408 of 474 remaining enhancements and found the exact grid maximum in 544 of 740 sweeps. Mean absolute composition error was 0.0380. It achieved higher precision than either kernel correction.')
p('On a mass basis, the same rule detected 302 of 564 events. Adding a measurement also removes some hard targets. These outcomes cannot satisfy the endpoint-only gate. Keep autonomous composition search disabled.')
end(source('final/mixtures.json. The normalized correction is z(1-z) times the observed departure from a log-linear endpoint blend divided by z₀(1-z₀). Grid maxima include endpoints and remaining queries.'))
page('Uncertainty','Coverage has a price','Calibration used the maximum absolute error in each group. We report simultaneous coverage and the full interval width together. Wider intervals may add little decision value.')
rr=[('Blind forest, row quantile',A['extended']['row90']),('Blind forest, component',A['extended']['component90'])]
pairs=[(k,z['groups'],z['mean_width']) for k,z in rr]+[(f'Fixed panel, {k} reference'+('s' if k!=1 else ''),float(few(k)['group_coverage']),float(few(k)['interval_width'])) for k in [1,5,10]]+[('External cold, article',U['all']['article_coverage'],U['all']['mean_width'])]
text(L,y+12,'SIMULTANEOUS COVERAGE','b',8,muted);text(R,y+12,'FULL WIDTH','b',8,muted,'right');y+=28
for label,cov,w in pairs:
 text(L,y+10,label,'r',9);box(L+155,y,236,10,faint);box(L+155,y,236*cov,10,teal if cov>=.9 else muted)
 line(L+155+236*.9,y-4,L+155+236*.9,y+14,amber,1.6)
 text(R-70,y+10,pct(cov),'b',9,ink,'right');text(R,y+10,fmt(w),'b',9,ink,'right');y+=25
text(L+155,y+5,'0%','r',8,muted);text(L+155+236*.9,y+5,'90% target','b',8,amber,'center');y+=27
p('The article-calibrated direct-temperature interval covered 136 of 151 external papers across 665 blocks. Of 344 blocks with an unseen full InChIKey, only 330 also had unseen connectivity. Article coverage on the full-key subset was 70 of 76. The historical NIST set has already influenced method choice.')
p('A similarity, quality and identity screen kept 8,608 of 24,129 rows. Blend MAE changed from 0.7382 to 0.6948 while discarding 64.3%. Novel solvent estimates rest on 69 rows in eight components. Unseen scaffold and solvent slices can overlap.')
note('Abstention','Decline an unverified phase, conflicting record, unsupported basis or missing structure for process use. The intervals combine model and reporting errors. They cannot isolate experimental repeatability or polymorph uncertainty. The 90% external point estimate has little margin.')
end(source('final/external.json, final/domains.json and final/reference_check.json. '+ref('https://doi.org/10.18434/mds2-2422','NIST ThermoML archive')+'.'))
page('Cooling','A margin trades failures for exclusions','Rank by the lowest gross solvent mass per product above a 75% equilibrium recovery floor. Across 237 menus, 189 have a feasible candidate. Every choice assumes a saturated feed.')
table(['Policy','Chosen','Failed','Risk','Valid','Retention','Abstain'],[(name,r['selected'],r['violations'],pct(r['risk']),r['valid'],pct(r['retention']),r['abstained'])for k,name in [('raw','Direct'),('inv','Reciprocal'),('m05','+5 points'),('m10','+10 points'),('bound','Upper cold x')] for r in [Q['screens']['1_0.75_'+k]]],[121,66,61,57,61,85,75],9.1)
head('Use the solvent basis')
p('For mole fraction x define q = x/(1 - x). With one mole of initial dissolved solute and saturation fraction f, primary solvent moles are 1/(f q(hot)). The dissolved remainder is min(1, q(cold)/(f q(hot))). Recovery is one minus that remainder. Divide gross solvent mass by the mass recovered to obtain kg/kg. Zero recovery has no finite cost per product.')
p('Mean absolute recovery error was 2.86 percentage points at full loading and 3.50 at 80%. On valid direct selections the median extra solvent was zero, but the largest excess was 51,125 kg/kg. A few extremely dilute cases dominate the mean. These historical menus lack equipment capacity and solvent inventory constraints.')
note('The feasibility gate failed','No prespecified 75% policy both retained 90% of feasible menus and kept failures under 5% of selections. The easier 50% floor cannot replace this requirement. Require actual temperature windows, phase checks and practical gross-solvent limits before any pilot.')
p('For an antisolvent addition, final solvent moles increase by the inverse primary mole fraction. Even a fall in x can leave the final dissolved capacity above the feed. Single-liquid stability, kinetics, workup and isolated yield remain outside this screen.')
end(source('final/cooling.json, final/reference_check.json and crates/crystallization. No latent heat, recycling, hazard or price is assigned to an actual solvent.'))
page('Experiment design','A simpler policy is hard to beat','Each strategy sees two temperatures per solvent. It may request cold measurements for one fifth of each menu, rounded up. Only the revealed solvent’s forecast changes.')
table(['Policy','Best','Top three','Regret, pp','Failed','Valid'],[(label,pct(z['hit']),pct(z['top3']),f"{100*z['regret']:.3f}",f"{237*z['failed']:.2f}",f"{237*z['valid']:.2f}")for k,label in [('random','Random, 32 paths'),('uniform','Fixed order'),('diverse','Diversity'),('information','Information proxy'),('low','Lowest recovery'),('high','Highest recovery'),('ei','Expected improvement'),('constraint','Constraint crossing'),('loss','Expected decision loss')]for z in [Q['policies']['20pct_'+k]]],[160,66,80,88,66,66],9.1)
p('The decision-loss rule found 206 winners, versus 202 for highest-first. The component-weighted hit difference was +1.32 percentage points [-4.06, +6.71]. The corresponding regret difference was -0.087 points [-0.237, +0.057]. Failures rose from 12 to 13. A lead over random sampling is insufficient.')
note('What 456 checks means','With all 3,604 anchor observations already available, replay leaves 1,346 of 1,802 cold measurements unrequested relative to exhaustive checks. Relative to accepting the forecasts it adds 456. Neither comparison measures a laboratory saving. Reviews, retests and feasibility failures also have costs.')
end(source('final/workload.csv and final/reference_check.json. Regret measures best minus selected recovery in percentage points. Failed and valid count the separate gross-solvent decision at the 75% floor.'))
page('Performance','Where the computation goes','The CPU implementation is adequate for retrospective research. Measurement quality and reliable decision criteria constrain the current use case.')
table(['Release workload','Elapsed','CPU use','Peak RSS, KiB'],[(q[0],q[1]+' s',q[4],f'{int(q[5]):,}') for s in (base/'resources.txt').read_text().splitlines() if s.count(',')==5 for q in [s.split(',')]],[203,99,97,127])
head('CPU and GPU checks')
p('On a Ryzen 5 5600G, 1,972 feature attempts took 132.5 ms with one thread and 24.9 ms with six Rayon workers. The same 180,200 balance calculations took 2.11 and 0.49 ms with exact agreement. The median 250-score uncertainty quantile took 2.30 microseconds.')
p('On an RTX 3060, 1,048,576 repeated direct-temperature operations took 0.155 ms with resident inputs and 4.29 ms including copies. The CPU batch took 1.98 ms. Device setup cost 0.78 s. The double-precision outputs agreed exactly. This narrow kernel says little about network training speed.')
head('Founder technology')
p('With identical 1,024-bit fingerprints, BitMako and the exact loop chose identical neighbors over 3,808,352 ordered comparisons. BitMako took 35.3 ms against 31.2 ms. Folding 2,048 bits changed 70 winners. Keep exact search at this scale.')
p('On 19,260 matched rows, StericX volume moved forest MAE from 0.7041 to 0.7080 and graph MAE from 0.7399 to 0.7181. The DSC residual changed by less than 0.0001. No consistent gain supports a required integration.')
end(source('resources.txt, performance.csv, gpu.csv, bitmako.csv and final/steric.json. Timing includes startup and file I/O in the top table. Microbenchmarks are separate host-specific observations.'))
page('Competition','A public model changes the comparison','We evaluated four FastSolv checkpoints on compatible held-out inputs. Model training exposure differs. Error rankings depend heavily on which chemistry qualifies.')
fs=json.loads((base/'fastsolv.json').read_text())
table(['Overlap screen','Rows','Blocks','FastSolv','Enhanced','Forest'],[(label,f"{r['n']:,}",r['blocks'],fmt(r['fastsolv']),fmt(r['extended']),fmt(r['rf'])) for k,label in [('matched','All compatible'),('possible_v1','Legacy block or paper'),('outside_v1','No legacy block or paper'),('absent_v2','Absent v2.0 block')]for r in [fs[k]]],[161,68,63,75,84,75])
p('Water and disconnected structures excluded 3,026 rows. Another 66 lacked a supported liquid density. The comparison reverses the training script’s approximate target mapping using pure-solvent density at T. This is a model-specific proxy, unsuitable for converting general solution molarity.')
p('Outside the legacy screen, the enhanced forest had higher row error. With equal weight per component it averaged 0.0330 lower error across 115 groups, with a 95% interval from -0.1115 to +0.0387. The 27-block v2.0 novelty slice is an overlapping sensitivity test. Neither result establishes superiority.')
head('Commercial alternatives')
p('DWSIM documents solvent screening and fitted thermodynamics. BIOVIA and SCM provide COSMO-based screening. HSPiP supports blend work, and ASKCOS exposes solubility workflows. Licensed side-by-side access was unavailable. No product can be ranked by documentation alone.')
note('Adoption test','Beat a customer worksheet, the best public baseline and the incumbent licensed workflow on identical anchors, menus and restrictions. Include integration time and expert review in the comparison.')
end(ref('https://github.com/JacksonBurns/fastsolv/tree/821cdda8ba5398ecb7a75104baac33195de1b413','FastSolv source')+'   /   '+u(13943074,'Checkpoints')+'   /   '+ref('https://www.nature.com/articles/s41467-025-62717-7','Study')+'   /   benchmarks/phase_2/fastsolv*.json and research/phase_2/competition.md')
page('External evidence','The extra point is useful selectively','Three additional journal articles offer a small check on simple correlations. None entered supervised training or calibration. Shared chemistry and literature endpoints limit independence.')
journal=json.loads(Path('research/phase_2/journal_results.json').read_text())
table(['Mixture and basis','Queries','Endpoints','Excess','Segment'],[(lab,d['queries'],fmt(d['endpoint']),fmt(d['one_excess']),fmt(d['one_segment'])) for lab,d in zip(['Methanol + water, mole','1-propanol + water, mole','Acetonitrile + ethanol, mass','1,4-dioxane + water, mass'],journal['mixtures'].values())],[197,68,92,78,91])
p('These tests use the same residual grid after removing the central anchor. The first two systems involve erythromycin thiocyanate dihydrate, the third sulfamethazine and the last tetracycline. Direct cold-temperature extrapolation on six pure-solvent curves gave 0.0688 against 0.0947 for reciprocal temperature.')
p('An additional measurement helped the two alcohol systems. The sulfamethazine table was already close to log-linear interpolation. Repeated endpoint conditions, cited data and match candidates prevent treating these cells as independent replication.')
head('Commercial evidence still missing')
p('Ardena publishes solid-form screening options with 20 and 35 solvents. This establishes a workflow, without establishing demand for this software. Prioritize repeated historical campaigns at specialist CDMOs, laboratories and process consultancies. No interviews, quotes or purchasing commitments were obtained.')
note('Pilot economics','Compare actual customer cost per run, repeat rates, scientist review hours and downstream cost of missed or infeasible candidates. A 20% check policy and a 20% cost saving are different quantities. Use a signed pilot scope and local data controls before requesting chemistry.')
end(ref('https://doi.org/10.3390/molecules30112424','Dihydrate data')+'   /   '+ref('https://doi.org/10.3390/molecules30173590','Sulfamethazine')+'   /   '+ref('https://doi.org/10.3390/e28111218','Tetracycline')+'   /   '+ref('https://ardena.com/services/solid-state/solid-state-research-quote/','Ardena')+'   /   research/phase_2/article_index.csv')
page('Handoff','A narrow Phase 3 decision','Proceed with research on measurement-assisted shortlists. Defer autonomous engineering decisions, industrial yield prediction and broad product investment.')
table(['Gate','Required evidence before advancing'],[
('Independent chemistry','A new laboratory or time-held cohort. Group aliases, form, site, publication, batch and protocol before revealing outcomes. Confirm availability of actual anchors.'),
('Useful uncertainty','Prespecify maximum interval width with scientists. Require at least 90% simultaneous external coverage at that width and disclose every abstention.'),
('Decisions','Require fewer than 5% violations and valid selections on at least 90% of feasible menus. Compare against highest-first at equal spend with clustered intervals.'),
('Mixtures','Keep endpoint-only and one-extra-measurement claims separate. Check maximum location, nonideal liquid stability and antisolvent balances for each basis.'),
('Value','Demonstrate a net workload benefit after review and downstream failures. Confirm data rights, deployment costs and willingness to fund a pilot.')],[149,377],9.7)
head('What was independently checked')
p('The baseline rebuild, alias graph, conditional kernel solve, mixture labels, material balances, sequential choices, temperature errors and score aggregation were independently recalculated or replayed. A second scratch run reproduced all 44 frozen output hashes. Independent code by the same researcher does not replace independent laboratory evidence.')
note('Reproduce the decision','Use scripts/phase_2/check.sh and scripts/phase_2/replay.sh from the repository root. The archive, geometry reference and optional FastSolv environment are documented separately. See reports/phase_2 for the blocker matrix, results, pilot materials and handoff.')
end('SolventIQ   /   Phase 2, 20 December 2026. Historical base 317d221. Assignment freeze 984dec9. Model and engineering freeze eeda99f. Internal research only.')
c.save()
out.seek(0)
assemble(out, 'output/pdf/SolventIQ-Phase-2.pdf')
