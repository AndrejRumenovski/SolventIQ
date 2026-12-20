"""Typeset the local decision report. Numerical inputs come from Rust artifacts."""
import json,csv,os,math,sys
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
L=43;R=W-L;B=R-L
out='output/pdf/SolventIQ-Phase-1.pdf'
Path('output/pdf').mkdir(exist_ok=True,parents=True)
c=Canvas(out,pagesize=(W,H),invariant=1,pageCompression=1)
c.setTitle('SolventIQ | Scientific and commercial feasibility')
c.setAuthor('SolventIQ research team')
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
 text(L+17,40,'SOLVENTIQ     /     FEASIBILITY STUDY', 'b',8.5,teal)
 text(R,40,(section.split('   /')[0]+(f'   /   {idx-2:02d}' if idx>2 else '')).upper(),'b',8.5,muted,'right');line(L,54,R,54)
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
def read(p):return json.loads(Path(p).read_text())
def rows(p):return list(csv.DictReader(open(p)))
idx=1;c.bookmarkPage('1');c.addOutlineEntry('SolventIQ','1')
box(0,0,W,H,ink)
text(L,58,'SOLVENTIQ     /     PHASE 1','b',11,sea)
text(R,58,'20 DECEMBER 2026','b',9,white,'right');line(L,74,R,74,'#385C63')
text(L,160,'SolventIQ','db',45,white)
text(L,204,'Can two measurements improve','d',23,white)
text(L,236,'a cooling crystallization screen?','d',23,white)
para(L,268,455,'Scientific and commercial feasibility of a Rust engine for solvent selection, solubility prediction and experimental planning.',12,18,'r',sea)
# Data chart with unaltered observed markers and a separate prediction.
chartrows=[r for r in rows('experiments/transfer/identified/predictions.csv') if r['partition']=='test']
example=chartrows[0]
def cover_curve(r):
 ts=[float(r[k]) for k in ('cold_K','middle_K','hot_K')]
 xs=[float(r[k]) for k in ('observed_cold_x','middle_x','hot_x')]
 obs=[math.log10(x) for x in xs]
 pred=float(r['two_point_logx'])
 lo=min(*obs,pred);hi=max(*obs,pred)
 def X(t):return L+52+412*(t-ts[0])/(ts[2]-ts[0])
 def Y(val):return 525-140*(val-lo)/(hi-lo)
 for v in [lo,(lo+hi)/2,hi]:
  line(L+50,Y(v),R-30,Y(v),'#36565B');text(L+38,Y(v)+3,f'{v:.2f}','r',8.6,white,'right')
 for a,b,k in [(0,1,sea),(1,2,white)]:
  c.setDash([3,3] if not a else [])
  for j in range(50):
   t=ts[a]+j/50*(ts[b]-ts[a]);u=t+(ts[b]-ts[a])/50
   value=lambda z:obs[1]+(obs[2]-obs[1])*(1/z-1/ts[1])/(1/ts[2]-1/ts[1])
   line(X(t),Y(value(t)),X(u),Y(value(u)),k,1.9)
 c.setDash([])
 for j,t in enumerate(ts):
  c.setFillColor(C(white));c.circle(X(t),H-Y(obs[j]),4,fill=1,stroke=0);text(X(t),550,f'{t:g} K','b',9,white,'center')
 c.setStrokeColor(C(sea));c.setLineWidth(2);c.circle(X(ts[0]),H-Y(pred),6,fill=0,stroke=1)
 text(L,356,'LOG10 MOLE FRACTION     /     ONE HELD-OUT SERIES','b',9,sea)
 para(L,569,B,'Filled points show measured solubilities. The open circle is the cold prediction using the two warmer observations. First test series by key from BigSolDB 2.2, DOI '+r['doi']+'.',9,13,'r','#C7DEDA')
cover_curve(example)
line(L,652,R,652,'#385C63')
text(L,681,'RESEARCH DECISION','b',9,sea)
text(L,716,'Validate a measured-data workflow first.','db',18,white)
text(L,750,'Internal study   /   No manufacturing, safety or investment approval','r',9,'#C7DEDA')
c.showPage()
big=ref('https://zenodo.org/records/22648301','BigSolDB 2.2')
mix=ref('https://zenodo.org/records/18660057','MixtureSolDB')
nit=ref('https://doi.org/10.18434/mds2-2422','NIST ThermoML')
prop=ref('https://zenodo.org/records/5970538','SolProp 1.2')
page('Decision','Fund a test of the workflow','The evidence supports a local research prototype for scientists who already measure solubility. It does not support a production launch or a claim of laboratory savings.')
head('What looks useful')
p('A chemist measures solubility at a warm and a middle temperature in each candidate solvent. A simple inverse-temperature curve then estimates a colder concentration and its uncertainty. In 665 eligible series from papers outside both primary datasets, mean absolute error was 0.074 log units. The constant estimate scored 0.316. A post hoc straight line in temperature did better at 0.066, using the same measurements.')
head('Where the case weakens')
p('More accurate concentrations did not produce more first-choice wins in the primary cooling test. Both methods chose a best solvent in 321 of 411 panels. A constrained test also failed to show an advantage over a direct-temperature line. The recovery control also uses the measured hot point. No experiment here shows that a laboratory can safely skip a measurement.')
table(['Decision','Basis'],[
 ['Continue internal research','Test whether trustworthy interval estimates and data-quality checks reduce rework on archived screens.'],
 ['Seek evidence of demand','Interview scientists only after authorization. Establish the current number of experiments, burden of repeats and cost of a wrong shortlist.'],
 ['Defer predictive product','A forest improved average blind error, yet needed a band of roughly ±2.82 log units for grouped coverage. Mixture predictions missed most interior enhancements.'],
 ['Defer external use','Licensing, prospective accuracy, solid phase, solvent suitability and willingness to pay remain open. No customer or laboratory was contacted.']],[160,366])
note('Decision rule','Advance only if a blinded comparison against a lab’s current method preserves valuable candidates and produces a measurable net saving after additional assays and staff time.')
end('Evidence guide   /   experiments/transfer, experiments/binary_mixtures, research/ml and reports. All reported performance is retrospective. This study does not authorize process use.')
page('Evidence   /   01','What the archives actually count','Temperature points, alternate units and repeated endpoints cannot be added together as independent experiments.')
table(['Source','Observed volume','Interpretation'],[
 ['BigSolDB 2.2','125,752 rows','1,627 solute strings, 221 solvent names, 217 solvent strings and 1,842 sources.'],
 ['MixtureSolDB','175,166 rows','810 solutes and 1,115 sources. Removing 28,870 pure endpoints leaves 146,296 interior rows.'],
 ['SolProp 1.2','4,953 + 1,306 organic rows','Two experimental files share articles with BigSolDB. The 1.8 million QM records are calculated.'],
 ['NIST ThermoML','2,690,357 rows','11,923 article pairs, 122,481 pure or mixture blocks and 2,784,119 property values. Count each article once.'],
 ['AqSolDB and FreeSolv','9,982 and 642 rows','Aqueous solubility and hydration free energy address different physical quantities.']],[123,127,276])
head('Test the asserted counts against the originals')
p('The primary Zenodo files matched their published sizes and MD5 checksums. Local SHA-256 hashes identify the archived bytes. The NIST archive matched its upstream SHA-256, and the Rust census reconciled block, row and value counts between XML and JSON per article. It found 8,517 distinct Standard InChIKeys.')
note('One identifier can conceal several substances','The 217 solvent strings in BigSolDB include a dash shared by five solvent names. Only 215 distinct solvent Standard InChIKeys were recovered. The prepared screen excludes the unresolved placeholder.')
end('Original releases   /   '+big+'   ·   '+mix+'   ·   '+prop+'   ·   '+nit+'. See DATASET_REGISTRY.csv, research/datasets and research/thermophysical/census.json.')
page('Evidence   /   02','The cost of independence','Raw data volume falls sharply once identity, provenance and phase requirements are applied. These filters are conservative and can change the chemistry represented.')
quality_counts={r['subset']:r for r in rows('research/quality/independent_sample_counts.csv')}
def count_pair(field, suffix=''):
 return [format(int(quality_counts[scope+suffix][field]),',') for scope in ('pure','mixture')]
table(['Unit of analysis','Pure','Mixture','Why it matters'],[
 ['Raw systems',*count_pair('systems'),'Exact input structures. Mixtures use unordered pairs.'],
 ['Paper × system',*count_pair('publication_systems'),'A series can contribute many temperatures or compositions.'],
 ['Quality mask, rows',*count_pair('rows','_admitted'),'Pure requires named forms and supporting checks. Mixtures lack that evidence.'],
 ['Quality mask, solutes',*count_pair('solute_strings','_admitted'),'A large fraction of the chemical domain is absent from the strict pure mask.']],[138,69,75,244])
head('Provenance changes the denominator')
p('The two primary tables share 722 source identifiers. Of 28,870 mixture endpoints, 20,062 match pure rows exactly by source, nonplaceholder structures, temperature and x. Fusion Cycle also reuses prior releases. ThermoML shares 757 sources with the pure collection and 379 with the mixture collection.')
head('A mole fraction is not a volume concentration')
p('BigSolDB converts x using pure solvent density and molar mass. The result is moles per litre of solvent. A litre of final solution can have a different volume basis. Keep mole fraction, solvent mass basis, solution mass basis and volume denominators in separate fields until a defensible conversion exists.')
note('Audit implication','110,939 pure rows have no explicit form label. Across 4,845 repeated pure conditions, 643 span more than 0.3 log units. Differences can come from solid form or protocol. Automatic averaging would hide the reason.')
end('Data quality   /   research/quality/independent_sample_counts.csv, duplicate_analysis.csv and checks.json. '+big+' documents the volume conversion. Batch identities remain unknown.')
page('Evidence   /   03','Molecules need independent checks','SolventIQ keeps the source structure, publication and form label together. Structure similarity alone cannot establish that two samples behave identically.')
head('Graph validation')
p('The Rust parser accepted 1,952 of 1,972 unique input strings. Independent RDKit comparison recovered the same isomeric representation for every accepted round trip. Nineteen salts triggered conservative valence checks. The remaining string was the missing-solvent token.')
table(['Issue','Observed evidence','Consequence'],[
 ['Identity','1,627 pure solute strings mapped to 1,626 Standard InChIKeys.','Review aliases before constructing external tests. Preserve original strings.'],
 ['Stereochemistry','171 pure solute strings had unassigned tetrahedral centres.','Record uncertainty. Avoid inferring a specific stereoisomer.'],
 ['Multiple fragments','200 pure solute strings contained disconnected fragments.','Separate salts, hydrates and counterions. Retain the full original graph.'],
 ['Representation','Fingerprint lengths, atom typing and polar area conventions differ by package.','Version the descriptor pipeline. Require parity tests before reusing an existing index.']],[118,188,220])
head('How much leaks through a structure holdout?')
p('The P1 calibration and test groups shared no solute Standard InChIKeys, although two non-isomeric strings overlapped. The P2 solute split similarly shared seven non-isomeric strings. Novel strings do not establish novel chemical families.')
note('Keep the phase record separate','A molecule identifier cannot distinguish two crystalline polymorphs. A local “Form I” label is meaningful within its own article. It needs physical characterization before cross-study equivalence can be claimed.')
end('Identity review   /   research/identity/identity_resolution_report.md, molecule_validation_results.csv and validation_summary.json. RDKit serves as an independent reference only.')
page('Study design   /   04','Random rows obscure transfer risk','The same simple estimator looks much stronger when the test set contains more temperatures of familiar systems. Lower error is better.')
data=rows('benchmarks/evaluation_results.csv')
evals={r['split']:r for r in data if r['model']=='system_fallback_additive'}
bars([(label,float(evals[key]['mae']),f"{float(evals[key]['mae']):.3f}",teal if key in ['row','temperature'] else amber if key=='joint' else muted) for label,key in [('Random row','row'),('Unseen solute','solute'),('Scaffold','scaffold'),('Unseen solvent','solvent'),('Unseen system','system'),('Publication','publication'),('Solute + publication','joint'),('Higher temperature','temperature')]],1,'MEAN ABSOLUTE ERROR    /    LOG10 MOLE FRACTION')
head('What changed across splits')
p('The training-system median falls back to an additive solute and solvent model. Random splitting left 25,094 of 25,228 test rows with a known system. Publication holdout still shared 239 systems with training. Solute holdout still shared 68 publications. Joint holdout separates connected solute and publication components.')
p('Each discrete split uses deterministic grouped hashing. Temperature transfer instead trains below 303.15 K, calibrates up to 318.15 K and tests at or above 318.15 K. The model covered all target rows in only 65.6% of temperature test groups against a nominal 90%.')
note('Meaning of a group','The joint test has 25,435 measurements in 277 components. Group coverage requires every measurement in the component to fall inside its band. Row coverage answers a less demanding question.')
end('Protocol P2-A   /   benchmarks/frozen_protocols, evaluation_results.csv, overlap.csv and reproducibility_report.md. The scaffold diagnostic uses RDKit Bemis-Murcko keys.')
page('Pure solvents   /   05','Reconstructing the original result','The user supplied six reference errors. Without the original splits, code and feature settings, these numbers cannot be reproduced exactly.')
table(['Model','Original solute','New solute','Original paper','New paper','Joint'],[
 ['Global median','0.8693','0.9537','0.8909','0.9317','0.9533'],
 ['Solvent median','0.8197','0.9121','0.8488','0.8911','0.9067'],
 ['Character ridge','1.0016','0.7921','0.8440','0.7920','0.8207']],[118,89,79,93,79,68])
head('What the reconstruction establishes')
p('With the fixed new split and features, ridge beat the solvent median on unseen solutes. An independent scikit-learn and SciPy reconstruction agreed within 3.3 × 10⁻¹² across 51,000 predictions. This changes the observed direction. It does not establish why the earlier fit failed.')
head('A failure that does reproduce')
p('On the 246 joint test rows least similar to training by character cosine, ridge lost to the solvent median, 1.270 versus 1.175. Only three components contribute. Syntax similarity is a weak proxy for chemistry. The full joint test generated 238 impossible mole fractions.')
head('Reference measurements matter')
p('With a measured solvent anchor in the same panel, error fell from 0.798 to 0.608 on 19,562 matched rows. The experiment changes what the user must supply. A constant correction to all predictions in a panel need not change their order.')
note('Log units and decisions','Absolute error is measured in log10 mole fraction. An individual miss of one log unit is a factor of ten. Exponentiating a mean log error does not give an arithmetic mean percentage error.')
end('Evidence   /   experiments/pure_solvents/protocol.md, pure_solvent_benchmarks.csv and validation.txt. “Original” denotes the six preliminary numbers supplied by the founder.')
page('Pure solvents   /   06','Better average error, broad intervals','The matched graph-feature cohort contains 25,280 joint test rows in 275 components. All methods below use the same eligibility rules.')
ms=[r for r in rows('research/ml/model_comparison.csv') if r['split']=='joint']
names={'global':'Global median','solvent':'Solvent median','ols':'Linear descriptors','kernel':'Fingerprint kernel','ridge':'Descriptor ridge','tanh':'Random hidden features','rf':'Random forest','boost':'Boosted trees'}
table(['Estimator','MAE','RMSE','Group MAE','Worst group','90% radius'],[[names[r['model']]]+[f"{float(r[k]):.3f}" for k in ['mae','rmse','macro_mae','worst_mae','radius90']] for r in ms],[161,61,62,81,82,79])
head('The strongest observed point estimate')
p('The 24-tree forest achieved 0.727 log MAE against 0.908 for the solvent median. It did worse for less similar solutes, 0.812 versus 0.663. All twelve fitted artifacts across two splits reproduced byte for byte. Reproducible predictions can still be inaccurate.')
note('The decision limit','A 90% band calibrated on component maxima needed ±2.825 log units for the forest. Coverage reached 93.45%, but this width corresponds to a multiplicative factor of about 668 on either side. It cannot support confident automatic exclusions.')
p('Three-dimensional StericX features remain untested. Neither curated conformers nor a matched validation of their added value was available. Future comparisons must hold sample selection and tuning budgets fixed.')
end('P2-C   /   research/ml/model_comparison.csv, training_protocols, benchmark_models and molecular_ml_report.md. Reported errors are in log10 x. Radius is a symmetric half-width.')
page('Pure solvents   /   07','Stricter data change the conclusion','A post hoc test required a named solid form, before-and-after diffraction checks, no observed transition and compatible records. Only 28 solutes remain in the joint test.')
table(['Strict subset','Rows','Reference MAE','Candidate MAE'],[
 ['Character ridge vs median','1,879','0.910','0.743'],
 ['Forest vs matched median','1,879','0.911','0.747'],
 ['Solid-state residual vs ridge','1,000','0.713','0.716'],
 ['One anchor vs ridge','1,237','0.681','0.634']],[228,68,116,114])
head('Component uncertainty')
p('Resampling the 27 complete test components gives a 95% interval for ridge minus median MAE of -0.368 to +0.033. For the forest the interval is -0.343 to +0.007. Both include zero. The row count overstates how much independent evidence is available.')
bars([('Solvent median',89,'89 / 202',muted),('Random forest',94,'94 / 202',teal),('Character ridge',118,'118 / 202',teal)],202,'HIGHEST SOLUBILITY IDENTIFIED    /    202 MATCHED PANELS')
head('An endpoint can reverse the apparent winner')
p('The forest achieved the lowest error on the broad molecular cohort. Ridge picked more highest-solubility solvents on the strict panels. These repeated panels at a single temperature are not independent trials of cooling recovery.')
note('Interpretation','This sensitivity test reuses predictions without refitting. It gives a reason to request new laboratory data before choosing a model or a target population.')
end('P2-D and P2-E   /   experiments/pure_solvents/strict.json and strict_review.md. Fixed 10,000 component resamples. The joint evaluation fold is defined on the pure dataset.')
page('Physics   /   08','What ideal solubility can tell us','At equilibrium, the chemical potential of a stable crystal matches that of its solute in the liquid. Both solid and liquid information matter.')
head('Single crystal, single liquid, fixed pressure')
p('Let x be saturated solute mole fraction and γ its activity coefficient relative to pure liquid. At a given temperature the residual is ln(x) + ln(γ) − ln(a). A physically admissible root must lie in the allowed composition range and satisfy the selected phase assumptions.')
note('Solid-state contribution','With u = (Tm − T)/T and constant ΔCp, the model uses ln(a) = [−ΔHfus u/Tm + ΔCp (u − ln(1 + u))] / R. Temperature is in kelvin, enthalpy in J/mol, heat capacity and R in J/(mol K). The ideal model sets γ = 1.')
head('What the numerical tests establish')
p('Thirty-seven independent checks against chemicals, thermo and SciPy agreed to within 1.41 × 10⁻¹² in ln(x). A separate FeOS PC-SAFT probe checked identical-fluid symmetry. It does not validate an organic solvent parameter set.')
table(['Test','Result','Implication'],[
 ['Rebuild derived activity','59,680 rows','Agreement checks arithmetic. Derived γ would leak the target.'],
 ['Ideal, DSC subset','3,485 rows, MAE 0.818','No liquid contribution means the model predicts the same value in every solvent.'],
 ['Corrected ideal, broader joint set','8,049 rows, MAE 0.686','Matched ridge scores 0.725. The advantage disappears on the stricter subset.']],[152,121,253])
p('No general solvent-specific parameter database is included. Phase stability, ionization, hydrates, solvent incorporation and polymorph selection can invalidate this calculation.')
end('Sources   /   '+ref('https://doi.org/10.1002/aic.690140124','Renon and Prausnitz, NRTL')+'   ·   '+ref('https://docs.rs/feos/0.11.0/feos/','FeOS 0.11.0')+'   ·   research/thermodynamics/engine/verification_report.md and independent numerical tests.')
page('Technology risk   /   22','Convergence is only one test','A fit can pass its residual tolerance and still describe an unstable liquid. Parameters need evidence for the exact species, temperature, convention and phase.')
head('A reproducible counterexample')
p('In a hypothetical symmetric regular solution with interaction parameter 3, a trial solute fraction of 0.60 at 323.921 K meets the equilibrium equation within 3 × 10⁻¹⁶. The dimensionless Gibbs curvature is −1.833. A negative tangent-plane test confirms instability. Several mathematical roots exist.')
table(['Model class','Use within a research workflow','Evidence still required'],[
 ['NRTL and UNIQUAC','Fit activity relations on consistent measured systems.','Interaction parameters, convention, bounds and phase stability.'],
 ['UNIFAC, COSMO-SAC and COSMO-RS','Explore transfer where group or surface representations are available.','Authorized parameter and surface sources, chemical coverage and benchmarks.'],
 ['PC-SAFT','Model fluid interactions with explicit association behavior.','Validated pure and binary parameters and a separate crystal term.'],
 ['Hildebrand and Hansen','Screen for broadly compatible solvents.','Direct saturation measurements for quantitative claims.'],
 ['Apelblat, van’t Hoff and Jouyban-Acree','Correlate a characterized series or composition sweep.','Hold out temperatures and compositions. Avoid cross-form extrapolation.']],[135,189,202],8.9)
note('Engineering rule','Return an explicit failure for a numerically invalid state. Flag phase stability as unverified unless the relevant alternatives have been checked. Do not silently accept the first root.')
end('Theory   /   research/thermodynamics/thermodynamic_equations.md, model_comparison.csv, parameter_requirements.csv and stability.rs. The example is synthetic.')
page('Cooling test   /   09','Two points estimate a colder third','The scientist supplies two measured concentrations for each candidate. This task differs from predicting an entirely unseen solvent system without experiments.')
head('Protocol and material balance')
p('Use the hottest observation and the observation nearest the temperature midpoint. Extrapolate log10 x linearly in 1/T to the coldest point. Require five distinct temperatures, at least 20 K of range and 5 K between anchors and endpoints. Keep series separate by publication, solute, solid label and solvent.')
note('Equilibrium potential','At fixed solvent inventory the dissolved amount per mole of solvent is q = x/(1 − x). For a saturated hot charge, the signed potential is 1 − q(cold)/q(hot). Negative values indicate additional capacity. This calculation cannot predict isolated crystal yield.')
table(['Metric','Middle held constant','Two-point curve'],[
 ['Cold log10 x MAE','0.3214','0.0576'],
 ['Potential MAE, percentage points','21.70','2.51'],
 ['Top 1 in matched panels','78.10%','78.10%'],
 ['Top 3 in matched panels','94.40%','94.16%'],
 ['Mean missed potential, points','0.508','0.490']],[220,160,146])
head('Why a lower error does not settle the product case')
p('Both rankings use the same hot measurement and the same middle measurement. The curve gained six first-choice wins and lost six. Across 334 resampled components the paired accuracy difference ranged from -1.69 to +1.65 percentage points at 95%.')
p('Excluding the unresolved solvent token leaves 3,951 test series and 411 panels. Only 570 test series and 55 panels survive the additional explicit-form-label requirement.')
end('P1, P1b and P1c   /   experiments/transfer/identified/results.json and stress.json. The original raw-string results and labelled sensitivity remain available for comparison.')
page('External check   /   10','How well does the curve travel?','The rule was frozen before extraction from ThermoML. Removing both source lists reduces direct reuse. It cannot prove independent laboratories or unchanged solid forms.')
table(['Population','Series','Papers','Constant','1/T','Direct T*'],[
 ['BigSolDB identified test','3,951','411','0.3214','0.0576','0.0571'],
 ['External ThermoML papers','665','151','0.3156','0.0735','0.0661'],
 ['External and new solute key','344','76','0.2861','0.0652','0.0602']],[175,61,60,81,69,80])
p('* The independent audit added a direct-temperature line in log10 x after seeing the primary results. It achieved lower mean absolute error on all three cohorts with identical measured anchors. This is an exploratory comparison.')
head('A narrower, transferable calculation')
p('The independent archive screen retains two identified components, a crystal and a liquid, one direct solute mole-fraction response and one varying temperature. Of 665 series, 133 reuse primary chemical pairs and 57 have hot x of at least 0.5. The second external subset excludes reference solute Standard InChIKeys from both primary collections.')
bars([('Internal components',88.86,'88.86%',teal),('External articles',86.09,'86.09%',amber),('New-solute articles',86.84,'86.84%',amber)],100,'COVERAGE AT A FIXED ±0.2827 LOG RADIUS    /    NOMINAL 90%')
p('External coverage was 94.59% for individual series. At the article level all series had to be covered. Article and component grouping differ, so the percentages are diagnostic. The worst external error was 1.223 log units.')
note('The remaining experimental question','Only three primary test components had cross-paper comparisons with matching label text at the same cold temperature. A new laboratory must verify form identity, conditions and tolerances before relying on any prediction.')
end('P3   /   '+nit+'   ·   benchmarks/frozen_protocols/external.md, experiments/transfer/external.json and research/thermophysical/overlap.json. No commercial rights determination.')
page('Mixtures   /   11','Endpoints help, peaks remain elusive','Mass and mole fractions refer to the solvent mixture before adding solute. The model keeps them separate and swaps each solvent together with its own fraction.')
table(['Held-out comparison','Mass basis','Mole basis'],[
 ['Blind pair-median MAE, full eligible test','0.907','0.865'],
 ['Conditional test rows','7,088','8,310'],
 ['Endpoint log interpolation MAE','0.365','0.330'],
 ['Endpoint plus residual MAE','0.234','0.219'],
 ['Enhancements recovered','35 of 223','4 of 872']],[272,126,128])
head('A conditional comparison')
p('Of 125,745 interior observations admitted by quality checks, 72,555 have unambiguous paired pure measurements at the same temperature. Those two endpoints are required inputs. Blind and conditional results use different samples and information. Only compare the two conditional rows directly.')
p('The log-linear interpolation uses two solvent-only fractions. A fitted residual multiplied by four times their product vanishes at either endpoint. Exchanging solvent order preserves predictions. Removing the explicit reciprocal-temperature term slightly improved both conditional errors.')
note('A model can miss the useful event','An enhancement here exceeds both pure endpoints by more than 0.1 log units. The model found fewer than one in six on the mass basis and fewer than one in 200 on the mole basis. Do not use it to select an optimum composition.')
p('The connected split isolates publications and solutes across the pure and mixture corpora. Multiple compositions remain correlated. Form information is substantially weaker than in the pure data.')
end('M1   /   '+mix+'   ·   experiments/binary_mixtures/protocol.md, mixture_prediction_benchmarks.csv, binary_mixture_report.md and symmetry tests.')
page('Engineering   /   12','Solvent demand changes the winner','Among 408 matched panels with positive equilibrium quantities, the choice that maximized recovery differed from the one minimizing solvent per mass of crystals in 355.')
bars([('Different choice',355,'355',amber),('Same choice',53,'53',teal)],408,'CANDIDATE PANELS    /    FIXED INITIAL SOLUTE AND TEMPERATURES')
head('An upper bound depends on loading')
p('For one mole of feed at saturation, the median calculated recovery across 3,951 identified test series was 77.67%. At 80% of the hot solvent-basis capacity it fell to 72.08%. Nine cases produced no equilibrium solids at saturation, rising to 35 when underloaded.')
table(['Dilution check','Mass fractions','Mole fractions'],[
 ['Lower solute mole fraction after addition','6,537','6,912'],
 ['Still no theoretical crystals','3,276','2,818']],[266,130,130])
p('The test starts with a saturated solution at the more soluble endpoint. Adding antisolvent changes both concentration and total solvent moles. A decrease in x alone can leave total dissolved capacity unchanged or higher.')
note('What a plant still needs','The balance cannot establish nucleation time, crystal growth, polymorph, filterability, purity, isolated mass or energy use. Those require process-specific evidence. The 17.46 kg solvent/kg crystals median among positive cases is a literature estimate only.')
end('C1   /   research/crystallization/protocol.md, results.json, cooling.csv and antisolvent.csv. Reference loadings are scenarios. Molecular masses use the independently checked identity table.')
page('Ranking   /   21','A more demanding shortlist test','What if the scientist wants the smallest solvent charge that still meets a recovery floor? The result depends on the comparator and on the cost of a wrong choice.')
head('A 75% floor, for illustration only')
p('Among 411 panels, 361 had a measured candidate meeting this hypothetical equilibrium floor. Rank candidates by kg of gross solvent per kg of equilibrium product. Accuracy uses the 361 feasible panels. Violations count all selections, including those in infeasible panels.')
table(['Selection rule','Exact best','Selected','Below floor'],[
 ['Hot concentration only','186 / 361','411','218'],
 ['Constant middle value','30 / 361','84','0'],
 ['Line in inverse temperature','298 / 361','364','50'],
 ['Line in temperature','289 / 361','354','28'],
 ['Conservative cold bound','92 / 361','224','0']],[211,109,105,101])
head('The simple comparison matters')
p('The reciprocal-temperature rule beats the hot-only selection but uses an extra measurement. Against a straight line in temperature with the same inputs, its gain is 2.49 percentage points. A paired component resampling interval runs from −0.83 to +5.77 points. It also violates the floor more often.')
note('Abstention has a cost','The conservative rule missed 137 feasible panels at the 75% floor. Raising the floor to 90% produced a violation in one of 71 selections. A conservative bound is not a guarantee. None of these simulations authorizes an actual solvent.')
p('The measured and predicted recovery-versus-charge Pareto sets share 1,183 candidates. Precision is 87.8% and recall is 87.2%. No safety or chemical suitability is inferred.')
end('O1 and O1c   /   research/optimization/solvent_ranking_benchmarks.csv, pareto.csv and retrospective_screening_experiments/direct.json. Direct-temperature comparison added post hoc.')
page('Experiment design   /   15','Which cold measurements are worth making?','A fixed-budget replay offered 618 cold checks across the same 411 panels. Every candidate already had two warmer observations. Treating a revealed value as perfect favors remeasurement.')
table(['Choice of cold checks','Large errors found','Panel MAE','Best picked','Regret, pp'],[
 ['No extra checks','0%','0.0251','78.10%','0.490'],
 ['Uniform sampling','17.10%','0.0205','77.39%','0.489'],
 ['Highest recovery','13.82%','0.0211','75.43%','0.521'],
 ['Lowest recovery','21.14%','0.0199','78.35%','0.496'],
 ['Widest interval','21.95%','0.0197','77.86%','0.507']],[151,117,83,95,80])
head('How the comparison works')
p('Give each panel one cold check per five candidates, rounded down with a minimum of one. For measured candidates replace the estimated recovery with the observed equilibrium proxy. Compare against 256 reproducible random orderings. A large error exceeds five percentage points of nonnegative recovery.')
note('A four-case difference','The largest-interval rule found 108 of 492 large errors. Checking the lowest recovery estimates found 104. Neither improved mean missed potential against the original screen. Regret is the shortfall from the best attainable equilibrium fraction, shown above in percentage points.')
head('Limits of an apparent improvement')
p('The interval has constant width in log concentration. Its ranking comes from nonlinear propagation to recovery and clipping negative recovery at zero. Revealing some values while leaving competitors uncorrected can change the winner in the wrong direction. No cost saving has been demonstrated.')
end('P4   /   benchmarks/frozen_protocols/remeasure.md and experiments/transfer/remeasure.json. The budget and tolerance are sensitivity assumptions. All errors are retrospective.')
page('Reproduction   /   13','What the published tasks reproduce','Using the archived datasets and generator, the reference run reproduced four SoluBench task sizes. Matching counts did not always mean matching questions at a given ID.')
table(['Task','Rows','Full ID matches','Archived ML score','Uniform chance'],[
 ['Solvent pair','3,699','1,850','89.48%','50.00%'],
 ['Best solvent','878','878','58.09%','17.08%'],
 ['Cosolvent effect','2,229','2,226','67.34%','50.00%'],
 ['Compound pair','3,000','3,000','76.10%','50.00%']],[136,64,104,116,106])
p('All solvent pairs matched when their order was ignored. The generator alternates the answer position, while the archived file differs. Two cosolvent answer keys differ between the task and archived prediction files. Selecting the first option would score 71.92% on that released task.')
head('What was independently checked')
p('Rust recomputed leave-one-compound-out accuracy from the authors’ archived predictions and their own answer column. Missing predictions counted as wrong. The generator ran locally without model APIs. This verifies published artifacts without retraining LightGBM or querying language models.')
head('Prior versions overlap')
p('91,369 of 103,944 BigSolDB 2.0 rows matched a v2.2 article, chemical strings, temperature and mole fraction exactly. The tasks also use different target conventions. Reusing them as an external test for a model fitted on all of v2.2 would be misleading.')
note('An independent units check','The FreeSolv replay on 642 hydration energies yielded MAE 4.659 kJ/mol and RMSE 6.450 kJ/mol. All four statistics fell within the cited uncertainty bands. Hydration energy alone cannot identify a crystalline solubility.')
end('Sources   /   '+ref('https://doi.org/10.1021/acs.jcim.6c00677','Krasnov et al., SoluBench')+'   ·   '+ref('https://github.com/MobleyLab/FreeSolv','FreeSolv')+'   ·   reference/solubench/replay.csv and benchmarks/freesolv.csv.')
page('Evidence audit   /   16','Original tables and reuse limits','The journal review retained original cell text, printed units, uncertainty, location and rescaling. A new paper identifier alone cannot establish a new experiment.')
head('From articles to review candidates')
p('A Rust extractor recovered 371 reported observations from eight tables in seven articles whose DOI strings were absent from both primary lists. The source review covers eight complete articles and seven supplements plus a Figshare record. The numerical table remains separate from model training.')
table(['Observed issue','Treatment'],[
 ['18 binary endpoints','Track separately. A pure condition repeated in a sweep cannot count as a new experiment by default.'],
 ['15 PEG-400 entries','A molecular weight distribution is incompatible with a single well-defined small solvent graph.'],
 ['11 amygdalin entries','The table includes temperatures outside the described method range. Seek clarification before use.'],
 ['2 ACS supplements','The parent articles carry CC BY terms. The supplements declare CC BY-NC. Exclude their numbers from the pipeline.']],[166,360])
head('Coverage and access')
p('A public server returned HTTP 403 for twelve original files in four Mendeley records. Their metadata, expected hashes and original links remain in the blocked-source ledger. No alternative permissions were assumed. Current coverage is a documented search of available sources.')
note('Independent validation requires more','A new evaluation set needs aligned temperature, identity, measurement basis and phase records. Reconcile original laboratory provenance, earlier releases, pretraining exposure and duplicate conditions first.')
end('Sources   /   '+ref('https://doi.org/10.3390/ph13110395','Aydi et al.')+'   ·   '+ref('https://doi.org/10.3390/molecules26113091','Ghazwani et al.')+'   ·   '+ref('https://api.figshare.com/v2/articles/31423073','ACS supplement 31423073')+'   ·   '+ref('https://api.figshare.com/v2/articles/33085291','ACS supplement 33085291')+'. Tables, credits and page references in research/literature/literature_data.csv and literature_catalog.csv.')
page('Implementation   /   14','Where Rust helps today','The workspace executes the scientific path in Rust. Python is used for independent reference checks, publication reproduction and report preparation.')
head('A verifiable data path')
p('The ingestion CLI hashes each source, validates its schema, records the logical data ordinal and writes typed Arrow batches to 19 Snappy Parquet shards. Commit manifests verify prior chunks before resuming. All 300,918 raw primary rows passed structural validation. Scientific exclusions are applied separately.')
table(['Workload','Measured result','Boundary'],[
 ['One two-point evaluation','24.4 ns','In memory, one scalar call'],
 ['7,260 series, sequential','128 µs','Input resident, ordered result vector'],
 ['Same batch, 4 workers','46.9 µs','Parallel pool already built'],
 ['Same batch, 12 workers','64.6 µs','Scheduling costs matter'],
 ['Whole identified screen','0.14–0.15 s','Median wall times across thread settings'],
 ['100 single-query processes','0.09–0.10 s','Shell loop, includes startup']],[190,128,208])
head('Interpretation')
p('The in-memory kernel sped up at four workers. The full run, including reading, grouping and writing, changed little. Its observed peak resident memory was below 14 MiB. Parallel and sequential output checks matched. A cross-language speed comparison remains open.')
note('Reproduction environment','Rust 1.97.0, x86-64 Linux, AMD Ryzen 5 5600G, six physical cores and twelve logical threads. Criterion used 50 samples per kernel. End-to-end timings used three runs per setting on a shared host.')
end('Performance   /   research/performance/runtime.csv and criterion.txt, research/datasets/data_dictionary.md. Commands in scripts/performance.sh and tests/ingestion/replay.sh.')
page('Competition   /   17','Cooling calculations already exist','Eighteen competing tools, platforms and substitutes were reviewed. The relevant comparator is whatever scientists already use on their own data.')
table(['Alternative','Documented overlap','Implication for a pilot'],[
 ['DWSIM Premium+','Hot and cold solubility, cooling, dilution and measured NRTL fitting','Require an equal-input comparison where licensed.'],
 ['COSMOquick, COSMOtherm and SCM AMS','Screening, molecular thermodynamics, property or composition analysis','Do not position uncertainty or reference conditioning alone as a new capability.'],
 ['ASKCOS and SolProp','Solubility, temperature and measured reference inputs','Use a matched reference budget. Check target units and upstream overlap.'],
 ['Aspen Plus and Dynochem','Process and crystallization modeling','Treat integration effort and the incumbent workflow as part of cost.'],
 ['HSPiP and Crystal16','Compatibility analysis or direct solubility experiments','Screening heuristics and instrument software are alternatives to a new license.'],
 ['Internal systems and service labs','Lilly reports an internal workflow. Ardena offers laboratory screening.','A new tool must improve an existing decision and remain easy to support.']],[125,201,200],9.1)
note('A testable claim','Can local evidence checks and an explicit solvent-charge comparison shorten review while retaining viable candidates? Freeze the number of measured inputs, allowable solvents and review cost before testing. No incumbent was run head to head.')
end('Vendor evidence   /   '+ref('https://dwsim.org/help/main/63-results.html','DWSIM results')+'   ·   '+ref('https://dwsim.org/help/main/67-fitting-nrtl-to-the-measured-points.html','NRTL fitting')+'   ·   '+ref('https://askcos.mit.edu/guide/3-Advanced-Usage/3.5-Utilities.html','ASKCOS utilities')+'   ·   '+ref('https://www.3ds.com/support/documentation/t81-2026-notification-regarding-biovia-cosmotherm-2027','BIOVIA release notice')+'. See research/competitors/competitor_matrix.csv for scope and unknowns.')
page('Buyer evidence   /   18','Who might value the workflow?','An organization that runs solvent screens is a research lead. Its project volume, purchasing authority and willingness to pay still need confirmation.')
head('Start with a small validation cohort')
p('The local prospect list covers 19 organizations. Five specialist groups are the first proposed interviews, seven further groups are secondary, four large organizations are strategic comparisons, and three are adjacent or partner leads. No messages were sent.')
table(['Example','Public evidence','Question to resolve'],[
 ['Ardena','Packages include solubility in 20 or 35 solvents.','Which tests are mandatory regardless of a model?'],
 ['Holodiag','Solid-state and crystallization services.','How are clear points distinguished from equilibrium data?'],
 ['Processium','Solubility curves and process economics.','How much manual work lies between results and the solvent decision?'],
 ['Crystal Pharmatech','Crystallization case with process restrictions.','Do impurity and form constraints rule out high-recovery candidates?'],
 ['Lilly and Pfizer','Published in-house workflow and historical software commissioning.','Would a specialist team buy, build or use its current stack?']],[122,186,218],9.1)
note('Count opportunities conservatively','Sixteen groups remain after excluding adjacent leads. At one site each, even total conversion would fall short of the reference full-cost break-even of 25 sites. The researched cohort sets no market-size bound.')
end('Public evidence   /   '+ref('https://ardena.com/services/solid-state/solid-state-research-quote/','Ardena')+'   ·   '+ref('https://pubmed.ncbi.nlm.nih.gov/30905703/','Lilly workflow')+'   ·   '+ref('https://impact.ref.ac.uk/casestudies/CaseStudy.aspx?Id=42302','Glasgow REF case')+'   ·   research/market/customer_prospects.csv has the source URL and unconfirmed contact route for each group.')
page('Economics   /   19','A price gap in the reference case','All prices, project volumes, hours, acquisition costs and site capacity below are assumptions. None are contracted or verified for SolventIQ.')
table(['Annual site economics, USD','Stress','Reference','Favorable'],[
 ['License fee','$6,000','$12,000','$24,000'],
 ['Projects × net hours saved','12 × 1','40 × 3','80 × 5'],
 ['Year-one buyer ROI','−85.1%','−20.6%','+36.8%'],
 ['Acquisition cost per win','$20,800','$7,750','$4,600'],
 ['Contribution after replacement','−$5,160','$8,078','$21,320'],
 ['Sites to recover full cost','Infeasible','25','10'],
 ['Solo capacity, retained sites','4','14','22']],[220,92,104,110])
head('Where the numbers come from')
p('At $85 per net hour saved, the reference site gains $10,200 against $12,850 in fee and adoption time. A 25% buyer return limits the fee to $7,310. Recovering full costs at the modeled capacity of 14 sites requires about $18,113 per site. The gap cannot be closed by a price change alone.')
note('The favorable case is conditional','Initial development, validation and setup total $176,000. Annual fixed cost is $140,000 before recovering that outlay over three years. Only 12 of 120 sensitivity cases meet both gates. This grid gives no probability of success.')
p('No avoided assay, material or throughput saving was credited. Even the favorable case at eight first-year acquisitions falls $2,560 short of annual fixed costs before startup recovery. It requires high sustained volume and low support effort.')
end('Model   /   research/market/assumptions.csv, unit_economics.csv, sensitivity.csv and market_analysis.md. Rust source in crates/cli/src/bin/economics.rs.')
page('Priorities   /   20','Eight options under one rubric','The temperature curve ranks highest as a research task. Demand receives zero for every option because no prospective customer has verified a purchase need.')
scores=sorted(rows('reports/opportunity_scores.csv'),key=lambda r:-float(r['weighted_100']))
inputs={r['product']:r for r in rows('reports/opportunity_inputs.csv')}
table(['Candidate','Data','Sci.','Buy','Diff.','Rev.','Solo','/100'],[[r['product']]+[inputs[r['product']][k] for k in ['data','science','demand','differentiation','revenue','solo']]+[str(int(float(r['weighted_100'])))] for r in scores],[208,45,44,43,44,44,45,53],8.9)
p('Weights in column order are 25%, 20%, 20%, 15%, 10% and 10%. Each rating runs from zero to five. Revenue potential scores one because the price and volume model is hypothetical. The technical ratings reflect usable groups, physical tests, incumbent overlap and scope for a solo developer.')
head('Sensitivity and vetoes')
p('Conditional curves ranked first in all 64 combinations of halving or raising each weight by 50% and normalizing. Their score ranges from 31.1 to 65.2. This tests weights, leaving the evidence ratings fixed. Joint changes to the underlying judgements could reverse the order.')
note('Commercial decision','The 49/100 score sets research priority. Legal uncertainty, poor decision lift and unverified demand each independently block a commercial launch.')
end('Decision analysis   /   reports/opportunity_inputs.csv contains all 48 rationales and eight overrides. See reports/scoring_method.md, opportunity_scores.csv and sensitivity.json.')
page('Governance   /   23','Keep the research corpus local','A research license or a public download does not by itself establish a right to distribute data, parameters, trained models or customer records.')
table(['Boundary','Finding and required action'],[
 ['Dataset compilations','Honor attribution and change notices. Review source publications and applicable database rights before release. Keep restricted supplements segregated.'],
 ['Thermodynamic data','Check NIST and publisher terms. Treat EOS parameters, group tables and molecular surfaces as independently licensed assets.'],
 ['Software','220 distinct third-party packages across the workspace and two isolated probes have declared license expressions. Review 17 missing conventional notice-file cases manually.'],
 ['Patent landscape','Eleven selected claims cover areas including solubility, molecular prediction and process control. Review active families, claims, territory and design with counsel. No freedom-to-operate opinion is offered.'],
 ['Customer inputs','Require permission, data minimization, local execution, access controls, redacted logs, retention limits and explicit opt-in before any secondary use.']],[145,381],9.4)
head('A deployment boundary worth testing')
p('Start with a local Rust executable that reads versioned, owner-approved data. Separate source validation and material balances from model artifacts. Ship no unreviewed weights or external datasets. Require an explicit process envelope for any candidate list.')
note('Before any external pilot','Resolve data rights, disclosures, customer custody, audit trails and failure handling. Treat this repository as internal research. The public GitHub repository was not updated.')
end('Legal and technical triage   /   '+ref('https://creativecommons.org/licenses/by/4.0/legalcode.en','CC BY 4.0 terms')+'   ·   '+ref('https://www.nist.gov/open/license','NIST terms')+'   ·   research/intellectual_property/rights_review.md, LICENSE_INVENTORY.csv and patent_landscape.csv.')
page('Independent review   /   24','Which findings survived the audit?','A separate worker rebuilt the main checks from the original sources. Agreement on arithmetic narrows the technical uncertainty. It leaves scientific and commercial assumptions exposed.')
table(['Claim','Independent evidence','Decision'],[
 ['The archives are authentic','Checksums and sizes agree for 73 inventoried files. The XML replay matched the 11,923 articles and 2,690,357 rows.','Monitor versions and upstream rights.'],
 ['The cold rule transfers','Independent XML calculation reproduced 0.07352 log MAE. Only 55 external series explicitly carry a phase-equilibration method label.','Use a qualified test domain and verify phase.'],
 ['The curve selects better solvents','321/411 top choices for both recovery rules. At the 75% floor, 50 chosen candidates fell short.','Require a matched incumbent and count every violation.'],
 ['A new vendor could win','Existing tools cover temperature, measured fitting, screening and process balances.','Measure net effort and decision costs before making a claim.'],
 ['The business can support a founder','The reference break-even exceeds the modeled support capacity. No signed demand.','Do not commit to a product build.']],[133,225,168],9.1)
p('One chemical identifier crossed training and calibration. Removing its entire 60-row calibration component left 250 groups and the same forest radius. No test Standard InChIKey overlapped either partition.')
note('The strongest objection','The cold curve needs measurements that a competent scientist can already use in a worksheet. A useful product would need to prevent expensive errors or reduce review time beyond what that worksheet and the installed tools achieve.')
end('Independent evidence   /   research/audit/audit_checks.json, external_check.json, independent_audit.md, risk_register.csv and feasibility_verdict.md. No prospective experiment was run.')
page('Next decision   /   25','A bounded path to Phase 2','Continue only where the next result could change the decision. A failed commercial gate is a reason to stop even if a scientific benchmark improves.')
head('1   Establish demand and rights')
p('Only with authorization, interview hands-on scientists and budget owners at five independent groups. Ask for the last comparable project, actual analyst hours, prior purchases and the cost of a missed viable option. Obtain data permissions and security review before seeing proprietary structures.')
head('2   Freeze a fair comparison')
p('Propose consecutive archived campaigns at two independent sites. Ten distinct solutes per site would be a variance study. Use those outcomes to plan a properly sized confirmatory evaluation. Freeze eligible solvents, temperatures, form checks, reference measurements, acceptance margins and loss before scoring.')
head('3   Measure what changed')
p('Compare the incumbent workflow, a spreadsheet and the local engine. Record review time, corrections, material, trial count, missed options, abstention, charge and feasibility. Include onboarding, rework and support. Keep laboratory operating practice unchanged.')
head('4   Set a stop rule')
p('Any prohibited candidate or silent unit error stops the pilot. Do not advance without evidence of decision quality within pre-agreed limits, useful intervals and positive customer value at a supportable price. Require separate authorization for prospective laboratory work.')
note('Phase 1 recommendation','Keep the conditional curve and evidence checks as research tools. Defer automated selection, broad predictive APIs, new model families and external distribution.')
end('Handoff   /   reports/phase_2_handoff.md, MASTER_ROADMAP.md and research/market/customer_discovery_plan.md provide the proposed controls and decision gates.')
page('Reproducibility   /   26','How to check the work','The local repository contains the inputs, recorded protocols, Rust workspace, independent references and complete results. Start at README.md.')
table(['Question','Where to look'],[
 ['What was acquired?','DATASET_REGISTRY.csv and data/manifests/acquisition_manifest.json list 73 payloads, including support files. Raw originals and the local archive are kept outside Git.'],
 ['Which tests were frozen?','benchmarks/frozen_protocols, experiments/pure_solvents, experiments/binary_mixtures and research/ml/training_protocols. Post hoc checks are marked separately.'],
 ['How are results regenerated?','Run bash scripts/verify_inputs.sh then bash scripts/replay.sh at the root. Python dependencies are only for separate reference checks, metadata administration and document generation.'],
 ['Where are the full metrics?','benchmarks/evaluation_results.csv, research/ml/model_comparison.csv, experiments/transfer, research/optimization and research/crystallization.'],
 ['How are claims traceable?','SOURCE_REGISTRY.csv, the role handoffs, original metadata, research/audit and DECISION_LOG.md connect sources, assumptions and remaining gates.']],[169,357])
head('Primary data credits')
p('Krasnov and colleagues, BigSolDB 2.2. Malikov and colleagues, MixtureSolDB. Vermeire, Chung and Green, SolProp. NIST ThermoML archive, release 2020-09-30. Derived estimates, grouping rules and figures were computed locally. Author lists and rights records accompany the sources.')
note('Use boundary','This study provides no approval of a solvent, process, medical use, legal position or investment. No customer contact, purchases or external publication took place.')
end('Primary records   /   '+big+'   ·   '+mix+'   ·   '+prop+'   ·   '+nit+'   ·   '+ref('https://creativecommons.org/licenses/by/4.0/','CC BY 4.0 attribution conditions')+'. The archive contains heterogeneous rights and must remain internal.')
c.save()
