"""Document rendering only. Inputs are frozen Rust metric tables and local UI captures."""
import csv
from pathlib import Path
from reportlab.pdfgen.canvas import Canvas
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
from reportlab.lib.utils import simpleSplit
from reportlab.lib.pagesizes import A4
D=Path('benchmarks/phase_4e')
def load(name):
    with open(D/name,newline='') as f:return list(csv.DictReader(f))
def pick(rows,**fields):
    return next(r for r in rows if all(r[k]==str(v) for k,v in fields.items()))
for n,s in [('N','Regular'),('B','Bold')]:
    pdfmetrics.registerFont(TTFont(n,'/usr/share/fonts/truetype/noto/NotoSans-'+s+'.ttf'))
W,H=A4
out=Path('output/pdf/SolventIQ-Phase-4EF.pdf')
c=Canvas(str(out),pagesize=A4,invariant=1)
c.setTitle('SolventIQ Workbench 0.4.2 | Scientific and product qualification')
c.setAuthor('SolventIQ • Local research')
ink='#102E42'; teal='#00756F'; blue='#385FC2'; mint='#7BE4CA'; low='#496479';pale='#ECF5F3';grey='#F3F6F8';red='#AB4028';sand='#FFF0E9'; white='#FFFFFF';grid='#DBE4EA'
def rect(x,y,w,h,col,r=0):
    c.setFillColor(HexColor(col));c.roundRect(x,H-y-h,w,h,r,stroke=0,fill=1)
def txt(x,y,t,size=10,col=ink,b=False,right=False):
    c.setFillColor(HexColor(col));c.setFont('B' if b else 'N',size)
    (c.drawRightString if right else c.drawString)(x,H-y,str(t))
def line(x1,y1,x2,y2,col=grid,wt=.7):
    c.setLineWidth(wt);c.setStrokeColor(HexColor(col));c.line(x1,H-y1,x2,H-y2)
def para(y,t,x=40,w=514,sz=10.5,col=low,dy=16):
    for l in simpleSplit(t,'N',sz,w):
        txt(x,y,l,sz,col); y+=dy
    return y
def title(i,k,h,sub):
    rect(0,0,W,7,teal)
    txt(40,39,'SOLVENTIQ    /    PHASE 4EF',9,teal,True);txt(555,39,k.upper(),9,low,True,True)
    txt(40,87,h,22,ink,True)
    para(116,sub,sz=11)
    line(40,793,555,793)
    txt(40,811,'INTERNAL RESEARCH     /     21 DEC 2026     /     WORKBENCH 0.4.2',8,low,True)
    txt(555,811,f'{i:02d}    /    12',8,low,True,True)
def section(y,s):txt(40,y,s,13,ink,True)
def note(y,header,t,fail=False):
    rect(40,y,515,76,sand if fail else pale,6)
    txt(54,y+20,header,10,red if fail else teal,True)
    assert para(y+38,t,54,486,9.6,ink,14)<=y+82
def table(y,hdr,rows,widths):
    assert sum(widths)<=516
    for i,row in enumerate([hdr]+rows):
        rect(40,y,sum(widths),25,ink if i==0 else (grey if i%2 else white))
        x=40
        for j,(s,w) in enumerate(zip(row,widths)):
            font='B' if not i or not j else 'N'
            assert pdfmetrics.stringWidth(s,font,8.6)<w-10,(s,w)
            txt(x+7,y+16.5,s,8.6,white if not i else ink,font=='B')
            x+=w
        y+=25
    return y
def bars(y,rows,maximum,step=32):
    for label,val,col in rows:
        txt(40,y+12,label,9.3,ink,True)
        rect(195,y,296,15,grey,2)
        rect(195,y,296*val/maximum,15,col,2)
        txt(551,y+12,(str(val) if maximum==200 else f'{val:.4f}'),9.3,col,True,True); y+=step
def chart(y,curves,lo,hi,xlabels):
    x=82;w=450;h=156
    for i in range(5):
        v=hi-(hi-lo)*i/4;yy=y+i*h/4
        line(x,yy,x+w,yy);txt(72,yy+3,f'{v:.2f}',8,low,False,True)
    for k,label in enumerate(xlabels):
        if label:txt(x+w*k/(len(xlabels)-1)-4,y+h+16,label,8,low)
    for j,(name,values,col) in enumerate(curves):
        points=[(x+w*i/(len(values)-1),y+h*(hi-v)/(hi-lo)) for i,v in enumerate(values)]
        for a,b in zip(points,points[1:]):line(*a,*b,col,1.8)
        for xx,yy in points:
            c.setFillColor(HexColor(col));c.circle(xx,H-yy,2.3,fill=1,stroke=0)
        rect(82+171*j,y+h+34,12,3,col);txt(101+171*j,y+h+39,name,8.4,col,True)
def ev(s):txt(40,773,'Evidence    /    '+s,8,low)
def photo(name,y,w=510,x=42):
    height=w*875/1350
    rect(x-2,y-2,w+4,height+4,grid,3)
    c.drawImage(str(D/'screens'/(name+'.png')),x,H-y-height,w,height,preserveAspectRatio=True)
def link(x,y,s,url):
    txt(x,y,s,9.4,blue,True);c.linkURL(url,(x,H-y-3,x+pdfmetrics.stringWidth(s,'B',9.4),H-y+11))
# 1
rect(0,0,W,448,ink);rect(40,43,29,7,mint);txt(80,51,'SOLVENTIQ    /    RESEARCH SERIES',10,mint,True)
txt(40,140,'SolventIQ Workbench',34,white,True)
txt(40,185,'Scientific qualification',28,mint,True)
txt(40,228,'Phase 4E–4F     /     Local Linux candidate 0.4.2',13,white)
para(291,'One reference measurement improved the chance of finding the most soluble candidate. Blind predictions still missed the target. The release keeps measured calculations separate from research estimates.',40,465,13,white,21)
txt(40,414,'21 DECEMBER 2026     /     INTERNAL EVALUATION ONLY',9,mint,True)
for j,(s,t) in enumerate([('0.4109','One-reference MAE'),('+8.03 pp','Best-solvent hit'),('93','Tests per profile')]):
    x=40+j*174
    txt(x,516,s,23,teal,True);txt(x,540,t,10,ink,True)
section(607,'Decision')
para(636,'Continue local evaluation of measured temperature curves, binary profiles, ideal fusion and cooling balances. Keep learned models out of production. No prospective validation, commercial approval or general competitive lead has been established.')
line(40,733,555,733);txt(40,756,'02–08    SCIENCE         09–11    PRODUCT         12    RELEASE DECISION',9,low,True)
txt(40,804,'01   /   12',9,teal,True);c.showPage()
# 2
title(2,'Qualification','Where the gates stand','Values use the original populations. MAE is in log₁₀ solute mole fraction. Lower is better for error and violations. Coverage must also be useful.')
table(168,['Registered task','4BCD','4EF','Threshold','Verdict'],[
['Blind · 247 groups','.7250','.7525','< .50','Miss'],
['One reference · 203 groups','.4509','.4109','< .40','Miss'],
['Mole endpoints · 36 groups','.1910','.2259','< .15','Miss'],
['Mass endpoints · 41 groups','.2039','.2197','< .15','Miss'],
['Mole enhancement recall','62.94%','24.11%','> 70%','Miss'],
['Mole alert precision','40.48%','20.99%','≥ 50%','Miss'],
['Historical article coverage','90.07%','90.07%','≥ 90%','Width open'],
['Optimistic invalid selections','7.46%','7.46%','< 5%','Miss'],
['Full-box feasible retention','81.48%','81.48%','≥ 90%','Miss']],[184,75,75,80,101])
section(456,'What counts as evidence')
para(482,'Fit on folds 3 and 4, choose on 2, refit on 2–4, calibrate on 1 and score on 0. The historical cases had already been inspected. Grouping prevents documented links from crossing the split but cannot establish laboratory independence.')
para(552,'The comparison uses the locked primary learner. The final two rows replay the original decision policies. The smaller stress margin examined on page 8 changes protection and cannot replace them.')
note(646,'A secondary result crossed .40','Contrast training plus Gaussian conditioning reached .3992. Its group interval [.3563, .4433] extends above .40. It was not the selected primary model.',True)
ev('reports/phase_4f/ACCEPTANCE_GATE_MATRIX.csv   •   INDEPENDENT_BENCHMARK_PROTOCOL.md');c.showPage()
# 3
title(3,'Model development','Why one measurement helps','Of the squared error on 21,196 historical rows in panels of at least three, 70.13% was shared across solvents in the same panel.')
section(175,'Training and development error by epoch')
cur=load('dev-plain-192.csv')
chart(206,[('Online training',[float(r['online_train_mae']) for r in cur],teal),('Development',[float(r['development_mae']) for r in cur],blue)],.50,.82,[str(i) if i in [1,5,10,15,20] else '' for i in range(1,21)])
para(436,'Seed 192, 17 inputs, 32 hidden units. Online training error uses evolving weights. The final decision used three seeds at epoch 20. More features did not close the gap on unseen groups.',sz=9.6)
section(512,'Development MAE on 23,598 rows')
dev=load('dev.csv')
bars(532,[(l,float(pick(dev,arm=k)['mae']),a) for l,k,a in [('Simple MSE','plain',teal),('Contrast','contrast',blue),('Interaction MSE','mse',low)]],.8,29)
note(644,'The shared error is a clue','A constant correction moves every log concentration by the same amount. It cannot alter the solvent order. Form, protocol bias and missing thermodynamics may all contribute.')
ev('residual.log   •   dev-plain-192.csv   •   dev.csv   •   winner.txt');c.showPage()
# 4
title(4,'Conditioning','Concentration and order diverge','The fixed comparison uses the same 258 triplets in 33 components at every budget. The broader population below is a different experiment.')
section(174,'Contrast prior and Gaussian update · fixed cohort MAE')
shots=load('shots.csv'); ks=[0,1,2,3,5,10]
chart(206,[(name,[float(pick(shots,queries=3,k=k,arm=arm,scope='fixed')['mae']) for k in ks],col) for name,arm,col in [('Historical GP','blend_gp',low),('Contrast GP','contrast_gp',teal)]],0,.8,list(map(str,ks)))
para(430,'Reference count is categorical. One anchor cuts contrast MAE from .593 to .276 while hit falls from .655 to .647. More measurements narrow the error further.',sz=9.5)
section(490,'One reference · 2,367 panels across 203 groups')
table(507,['Prior + GP','MAE','Best hit','Pair accuracy','Regret'],[[label]+[f"{float(pick(shots,queries=3,k=1,arm=arm,scope='available')[k]):.3f}" for k in ['mae','hit','pair','regret']] for label,arm in [('Historical','blend_gp'),('Locked direct','plain_gp'),('Contrast','contrast_gp'),('Ranking','rank_gp')]],[166,75,85,103,86])
note(654,'Practical interpretation','The locked model gained 8.03 percentage points in best-solvent hit, paired 95% interval 4.73 to 11.55 points. Regret is the lost log concentration. Yield requires separate evidence.')
ev('shots.csv   •   paired.csv   •   FEW_SHOT_LEARNING_REPORT.md');c.showPage()
# 5
title(5,'Thermodynamics','Solving composition and activity','These 1,317 measurements have melting temperature, heat of fusion and matched profiles for both molecules. They cover 31 linked groups.')
section(178,'Matched log mole-fraction MAE')
bars(204,[('Ideal activity',.438411,low),('COSMO3 defaults',.395423,blue),('COSMO3 refit',.341875,teal),('Joint thermal ML',.333936,teal)],.5,38)
section(393,'What changed in the calculation')
para(420,'The dilute approximation used the solvent environment at vanishing solute concentration and gave 24 invalid values with refitted coefficients. The follow-up recomputed the environment at each trial composition and solved ln x + ln γ = ln a.')
para(505,'Both coefficient sets produced a bounded root for every case. A second Rust implementation checked 2,634 answers. Maximum absolute natural-log mismatch was 1.22 × 10⁻⁹. Neither calculation proves a unique stable solid and liquid phase.')
note(614,'No generalization claim','Refit minus ideal was −.0965 [−.1776, −.0006]. Against the joint learner the difference was +.0079 [−.0780, +.0910]. This was an exposed follow-up on a restricted population.',True)
link(40,727,'Bell et al. · activity equations','https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=928356')
link(310,727,'Kim and Kwon · profile archive','https://zenodo.org/records/20672192')
ev('cosmo.csv   •   equilibrium.csv   •   roots.log   •   THERMODYNAMIC_QUALIFICATION.md');c.showPage()
# 6
title(6,'Mixtures','Endpoints leave curvature unknown','A correction multiplied by 4z(1−z) vanishes at both pure endpoints. Many different interior curves therefore agree with the same two observations.')
section(175,'Error by supplied interior measurements')
mix=load('binary.csv')
chart(206,[(label,[float(pick(mix,basis=b,k=i)['mae']) for i in range(4)],col) for label,b,col in [('Mole basis','mole',blue),('Mass basis','mass',teal)]],0,.28,['0','1','2','3'])
para(434,'Each point excludes the observed anchors. The number of hidden compositions and eligible sweeps changes with budget. Do not compare across the two bases as if they were repeated measurements.',sz=9.4)
section(513,'Mole-basis endpoint detection')
table(532,['Method','MAE','Recall','Precision','Alerts'],[['Historical','.1910','62.94%','40.48%','877'],['New residual net','.2259','24.11%','20.99%','648']],[169,76,83,99,88])
note(637,'Keep measured profiles','The network detected 136 of 564 enhancements and issued 512 false alarms. With two interiors a simpler spline still wins. Workbench plots the measured knots and adjacent segments.',True)
ev('binary.csv   •   alerts.csv   •   MIXTURE_PREDICTION_REPORT.md');c.showPage()
# 7
title(7,'Uncertainty','Coverage can hide unusable widths','The historical requirement is simultaneous coverage of at least 90% at a useful width. The exploratory full-width cap is .60 log units. Site approval is pending.')
section(170,'Mean full interval width · log units')
bars(198,[('Cold series',.548642,teal),('Blind direct',5.08249,red),('Direct + 1',4.12471,red),('Contrast + 1',3.85563,red),('Mole endpoints',2.16514,red)],5.5,35)
line(227.3,190,227.3,361,ink,1.1);txt(235,384,'Vertical marker at .60',8.8,low)
section(433,'What if we only need the best solvent?')
para(461,'A separate diagnostic calibrates the predicted gap between the forecast leader and the actual leader. The set retains candidates within that gap. It uses the largest miss per linked component.')
para(532,'With six queries and one anchor, ranking retained the winner across 91.61% of groups, but returned 4.93 out of six candidates on average. Of 59 singleton sets, 52 were correct.')
note(629,'Insufficient evidence','No tested set both removed half the candidates and achieved the target coverage. All blind cases exceeded the interval cap. A wide band cannot support automatic exclusion.',True)
ev('sets.csv   •   calibration.csv   •   coverage.csv   •   UNCERTAINTY_VALIDATION_REPORT.md');c.showPage()
# 8
title(8,'Engineering decisions','A smaller margin trades protection','Retrospective stress uses 237 menus, 160 linked groups and 189 truly feasible menus. The recovery floor is 75%. One paired confirmation is allowed.')
table(169,['Sensitivity','No margin','.025 each','.050 each'],[
['Invalid · optimistic','15 / 201','9 / 193','0 / 184'],
['Retained · exact','187 / 189','173 / 189','154 / 189'],
['Retained · adverse','155 / 189','142 / 189','127 / 189'],
['Invalid · half cold entry','41 / 228','38 / 225','34 / 220']],[206,102,102,105])
para(328,'The half margin gives 4.66% violations under optimistic readings and 91.53% retention on exact readings. Both intervals cross the stated limits. Under adverse signs retention falls to 75.13%.')
section(427,'Two confirmations on the same menus')
bars(454,[('Highest first · hits',171,teal),('Adaptive',170,blue),('Disagreement',167,low),('Random order',63,low)],200,32)
para(602,'Best-solvent hits out of 237 menus at 474 paired checks. The adaptive rule missed the practical improvement threshold.',sz=9.6)
note(656,'Sensitivity only','No empirical joint measurement error distribution or real cost schedule was available. The application displays equilibrium balances and supplied limits. It makes no plant-yield claim.',True)
ev('menus.csv   •   CRYSTALLIZATION_OPTIMIZATION_REPORT.md   •   EXPERIMENTAL_DESIGN_REPORT.md');c.showPage()
# 9
title(9,'External benchmarks','FastSolv retains the broader lead','Use identical molecular inputs and temperature. The archived conversion reverses the competitor’s approximate training convention. Training exposure differs.')
section(170,'Blind error · 21,037 common rows')
bars(194,[('FastSolv',.417827,teal),('Previous forest',.697804,low),('Locked direct',.740176,blue)],.85,31)
section(321,'Outside the v1 overlap screen · 10,111 rows')
bars(346,[('FastSolv',.647185,teal),('Previous forest',.686113,low),('Locked direct',.745419,blue)],.85,31)
para(477,'Flag any matching v1 solute connectivity or article. The remaining 115 groups still have unknown prior exposure. With one anchor on 831 complete outside-screen triplets the contrast model scores .3026 versus .3171 using FastSolv plus the same update. The paired interval spans zero.')
note(586,'Ambient SolProp check','Across 1,289 rows at 298.15 K the extended model scores .7073 versus SolProp 1.3455 in approximate log molar units. Different volume conventions preclude a direct victory claim.',True)
link(40,715,'FastSolv paper','https://www.nature.com/articles/s41467-025-62717-7')
link(212,715,'Public checkpoints','https://zenodo.org/records/13943074')
link(394,715,'SolProp release','https://github.com/fhvermei/SolProp_ML')
ev('external.csv   •   conditioned.csv   •   ambient.csv   •   FASTSOLV_COMPARISON.md');c.showPage()
# 10
title(10,'Workbench 0.4.2','Measured mixture and fusion','A synthetic session on the packaged Linux application. Solvent fraction z is on a specified solvent-only basis. Solute x remains a mole fraction.')
photo('study',163)
section(538,'What the user can inspect')
para(565,'Five supplied knots include both hot pure endpoints. The graph uses 101 grid values, with the original readings preserved. The input bounds describe the user’s range. They do not include interpolation error.')
para(637,'The independent ideal calculation uses 443 K, 26,000 J/mol and zero heat capacity difference. It returns x = .01642 at 280 K and .06632 at 320 K. It cannot distinguish solvents.')
ev('screens/study.png   •   study-ui.log   •   USER_GUIDE.md');c.showPage()
# 11
title(11,'Desktop and performance','The cost of a complete review','The matched CLI process includes import, calculation, saved revision, PDF and JSON. Timings use warmed Linux memory-backed storage and nine alternating pairs.')
photo('comparison',159,369,113)
with open('reports/phase_4f/PERFORMANCE.csv') as f:perf=list(csv.DictReader(f))
section(441,'Median wall time and peak memory')
table(461,['Rows','0.4.1 ms','0.4.2 ms','Old KiB','New KiB'],[[f"{int(r['rows']):,}",f"{float(r['previous_ms']):.2f}",f"{float(r['new_ms']):.2f}",f"{float(r['previous_kib']):,.0f}",f"{float(r['new_kib']):,.0f}"] for r in perf],[99,100,100,108,108])
para(626,'Scientific data matched in all 40 pairs including warm-ups. The 20,000-row median increased 1.18%. The new checks stayed within the 15% regression threshold. The optional mixture workflow is outside this timing.')
para(700,'The spreadsheet matched four balances. Output and process boundaries differ, so a speed ratio or a labor-saving estimate would be misleading.',sz=9.5)
ev('pairs.csv   •   parity.log   •   PERFORMANCE.csv   •   screens/comparison.png');c.showPage()
# 12
title(12,'Release decision','What is ready for use','Retain this version for internal synthetic and controlled local evaluation. No distribution, industrial recommendation or independent laboratory certification.')
for y,num,head,desc in [
(181,'01','Verified local workflow','Both temperature profiles, source mapping, mixture knots, ideal reference, equilibrium balances, export, backup and restored CLI parity passed on Linux.'),
(298,'02','Reproduced research','The baseline passed 79 tests per build mode. The final suite passed 93. The clean replay reproduced 63 fitted artifacts, predictions and scientific summaries.'),
(415,'03','Open scientific gates','Obtain independent form-confirmed chemistry and complete menus, signed measurement limits, replicate uncertainty and a data custodian. Pre-register once before evaluation.'),
(532,'04','Open release gates','Review all licenses and the font maintenance alert. Test native Windows, hostile files, real desktop accessibility and a controlled user crossover. No human labor benefit has been measured.')]:
    rect(40,y,42,38,pale if num<'03' else sand,6);txt(51,y+25,num,13,teal if num<'03' else red,True)
    txt(96,y+15,head,12,ink,True);para(y+37,desc,96,452,10.2,low,15)
note(661,'Companion records','Start with PHASE_4EF_FINAL_REPORT.md and the acceptance matrix. REPRODUCING.md lists the Rust commands, file digests and external reference environments.')
ev('Independent numerical review by the same coding agent   •   no external replication');c.showPage()
c.save()
