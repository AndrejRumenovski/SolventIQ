"""Local report rendering from frozen data. Run in a separate Git export to regenerate."""
from pathlib import Path
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics as fm
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
from reportlab.lib.utils import simpleSplit
from reportlab.lib.pagesizes import A4
import csv,json
B=Path("benchmarks/phase_4bcd")
def read(f):
    with (B/f).open() as h:return list(csv.DictReader(h))
dev=read("dev_trials.csv")
ref=json.loads((B/"reference.json").read_text())
external=json.loads((B/"external.json").read_text())
profiles=read("profiles.csv")
cond=read("conditional.csv")
out=Path('output/pdf/SolventIQ-Phase-4BCD.pdf')
out.parent.mkdir(parents=True,exist_ok=True)
for n,s in [('N','Regular'),('B','Bold')]:
    fm.registerFont(TTFont(n,'/usr/share/fonts/truetype/noto/NotoSans-'+s+'.ttf'))
W,H=A4
c=canvas.Canvas(str(out),pagesize=A4,invariant=1)
c.setTitle("SolventIQ Workbench 0.4.1 | Scientific and engineering qualification")
c.setAuthor("SolventIQ local research")
ink='#102C3E'; grey='#4B6370'; teal='#00796C'; sea='#5ADCC0'; pale='#E6F5F1'
rust='#AF482B'; blue='#3565AA'; fog='#F2F6F8'; white='#FFFFFF'; rule='#D6E1E5'
L=42;R=W-L;D=R-L
page=0
def box(x,y,w,h,col):
    c.setFillColor(HexColor(col));c.rect(x,H-y-h,w,h,fill=1,stroke=0)
def line(x,y,u,v,col=rule,w=.7):
    c.setLineWidth(w);c.setStrokeColor(HexColor(col));c.line(x,H-y,u,H-v)
def text(x,y,s,size=10,col=ink,font='N',align='left'):
    for glyph in str(s):
        assert fm.getFont(font).face.charToGlyph.get(ord(glyph)),(font,glyph,s)
    c.setFillColor(HexColor(col));c.setFont(font,size)
    dict(left=c.drawString,right=c.drawRightString,center=c.drawCentredString)[align](x,H-y,str(s))
def para(y,s,x=L,w=D,size=10.8,col=ink,lead=16):
    for r in simpleSplit(s,'N',size,w):
        text(x,y,r,size,col);y+=lead
    assert y<797,(page,y,s)
    return y
def sub(y,s):
    text(L,y,s,13,ink,'B')
def start(part,title,lead,source):
    global page
    if page:c.showPage()
    page+=1
    print(page,title)
    c.bookmarkPage(str(page));c.addOutlineEntry(title,str(page))
    box(0,0,W,6,teal)
    text(L,37,'SOLVENTIQ    /    4B–4D',9,teal,'B')
    text(R,37,part.upper(),9,grey,'B','right')
    line(L,51,R,51)
    assert fm.stringWidth(title,'B',24)<D,title
    text(L,89,title,24,ink,'B')
    assert para(115,lead,size=11.3,col=grey,lead=16)<=165,title
    line(L,791,R,791)
    assert fm.stringWidth(source,'N',8)<D-27
    text(L,808,source,8,grey)
    text(R,808,f'{page:02d}',9,teal,'B','right')
def table(y,widths,rows,h=25,size=9.3):
    widths=[x*D/sum(widths) for x in widths]
    for i,row in enumerate(rows):
        assert len(row)==len(widths)
        box(L,y,D,h,ink if not i else white if i%2 else fog)
        x=L
        for j,(v,w) in enumerate(zip(row,widths)):
            v=str(v);font='N' if i else 'B'
            assert fm.stringWidth(v,font,size)<=w-10,(page,v,w)
            text(x+7 if j==0 else x+w-7,y+h*.5+size*.34,v,size,white if i==0 else ink,font,'left' if j==0 else 'right')
            x+=w
        y+=h
    line(L,y,R,y);return y
def note(y,title,s):
    lines=simpleSplit(s,'N',10.3,D-33)
    h=41+len(lines)*15
    assert y+h<785,(page,y+h)
    box(L,y,D,h,pale);box(L,y,3,h,teal)
    text(L+15,y+21,title,11,teal,'B')
    para(y+40,s,L+15,D-33,10.3,ink,15)
def plot(y,labels,series,low,high,ticks,fmt='.2f',height=124):
    x=L+43;w=D-65
    positions=[int(s.split()[0]) for s in labels]
    def xx(j):return x+w*(positions[j]-positions[0])/(positions[-1]-positions[0])
    def yy(v):return y+height*(high-v)/(high-low)
    for v in ticks:
        line(x,yy(v),x+w,yy(v))
        text(x-9,yy(v)+3,format(v,fmt),8.4,grey,'N','right')
    for j,s in enumerate(labels):text(xx(j),y+height+17,s,8.7,grey,'N','center')
    key=x
    for name,values,color in series:
        box(key,y-24,8,8,color);text(key+13,y-17,name,8.5,ink,'B')
        key+=27+fm.stringWidth(name,'B',8.5)
        for j,v in enumerate(values):
            if j:line(xx(j-1),yy(values[j-1]),xx(j),yy(v),color,2)
            c.setFillColor(HexColor(color));c.circle(xx(j),H-yy(v),3.25,fill=1,stroke=0)
def screen(y,name):
    h=D*875/1350
    box(L-1,y-1,D+2,h+2,rule)
    c.drawImage(str(B/'screens'/(name+'.png')),L,H-y-h,width=D,height=h)

start('Qualification decision    /    21 December 2026','SolventIQ Workbench 0.4.1',
'The measured-data workflow is faster and more explicit about uncertainty. The evidence supports an interactive product prototype for local review.', 'Local research   /   Linux x86-64   /   Baseline bd682fe   /   Release source 75e0fdb')
box(L,156,D,146,ink)
text(L+17,182,'EXECUTIVE SUMMARY',9,sea,'B')
for j,(a,b,d) in enumerate([('1.81×','faster batch review','20,000 repeated rows'),('-35.5%','peak memory','median process peak'),('-7.3%','prediction error','ten references only')]):
    x=L+17+j*166
    text(x,229,a,27,white,'B');text(x,252,b,10.4,white,'B');text(x,272,d,8.6,sea)
sub(340,'What changed')
para(363,'Scientists can switch between two versioned interpolation rules, inspect the effect on a balance and check the highest solvent charge allowed by supplied bounds. The default numerical results survived 40 paired cases and a clean repeat. A leaner JSON and PDF export produced most of the speedup.')
sub(460,'What the evidence permits')
para(484,'The ten-reference blend improved average log-solubility error over nearest correction. Its advantage in finding the best solvent remains uncertain. Broad single-reference prediction, blind screening, endpoint-only mixtures and automated selection missed their targets. No independent protected population was established.')
note(575,'Decision for use','Keep predictive weights and autonomous choices outside the desktop. No industrial pilot, distribution, commercial performance claim or claim of superiority over a vendor is supported.')
text(L,702,'IN THIS REPORT',9,teal,'B')
for j,s in enumerate(['02–05    Evidence, learning, conditioning and mixtures','06–08    Recovery, calibration and the measured workflow','09–12    CPU, GPU, model costs and external comparisons','13–14    Gates, reproducibility and release conditions']):
    text(L,721+16*j,s,10,grey)

start('4B    /    Evidence','Count independent chemistry',
'Old test partitions are development history. A new file, temperature or derived unit does not automatically supply an independent experiment.','Evidence   /   freeze.sha256, acquired.sha256, chemistry.json, quality.csv, leeds.csv')
sub(173,'Locked research design')
for j,(a,b,d) in enumerate([('03 + 04','Fit','472 groups'),('02','Select','19 trials'),('01','Calibrate','254 groups'),('00','Compare','247 groups')]):
    x=L+j*129
    box(x,191,123,82,ink if j==3 else fog)
    text(x+12,211,'FOLD  '+a,8.4,sea if j==3 else teal,'B')
    text(x+12,236,b,13,white if j==3 else ink,'B')
    text(x+12,255,d,9,white if j==3 else grey)
para(302,'Group by connected solute identities and publications. Keep forms, solvents and temperatures as experimental context. Fit on 52,739 observations. Select the lowest eligible development MAE before scoring the historical 24,129-row comparison. Compute paired 95% intervals by resampling whole components 2,000 times.')
sub(397,'A new temperature case from Leeds')
para(420,'Eight single n-alkanes in two solvents yielded 16 temperature profiles from one source. Twelve reused historical solute identities. No exact pair hit appeared in the screened BigSolDB release. A first unregistered monotonicity filter removed two cases. Both were restored and the early extraction retained. Treat the source as exposed.')
table(495,[225,142,142],[['Derived equilibrium target','Linear in T','Linear in 1/T'],['Middle temperature MAE','.02600','.02640'],['Cold extrapolation MAE','.06134','.06323']])
para(600,'The 22 acquired files include metadata. Salt systems, deep eutectic mixtures, wax transformations and ionic thermodynamic cycles remain separate. A restricted numerical download was left unavailable. No new repeatability floor was inferred.')
note(677,'Interpretation','A source can supply a useful falsification case without being large or independent enough to validate a product. Laboratory independence remains unknown.')

start('4B    /    Representation','A better matched forest',
'Mean absolute error (MAE) is measured in log₁₀ solute mole fraction. Lower is better. A 0.30 log-unit error corresponds to about a factor of two.','Evidence   /   dev_trials.csv, dev.json, choice.txt, score.json, selection.sha256')
sub(168,'Development learning curve  •  baseline features')
plot(214,['118 groups','236 groups','472 groups'],[('MAE by nested training prefix',[float(dev[i]['mae']) for i in (9,10,0)],teal)],.75,.81,[.75,.77,.79,.81],height=89)
table(349,[262,106,142],[['Feature addition at depth 15','Columns','Dev MAE']]+[[name,dev[i]['columns'],f"{float(dev[i]['mae']):.5f}"] for i,name in [(0,'A    Paired molecular descriptors'),(1,'B    Graph counts'),(2,'C    Folded fingerprints'),(3,'D    Interaction terms'),(6,'F    Polar and flexibility ratios'),(7,'G    Graph, interactions and ratios')]],23)
para(540,'The development winner, trial 16, used G at depth 19 and leaf size 3. On the historical comparison it reduced MAE from .79976 to .74823 versus the smaller-training baseline. The paired change was -.05153 [-.07780, -.02698]. Unseen solvents reached .934 over only ten groups. The original larger-training forest still scored .72496.')
note(645,'Why geometry stayed optional','StericX features lowered development MAE from .74767 to .72628 among eligible cases. The equal-group effect spanned zero. RDKit checks of 1,952 archived descriptor vectors passed the stated tolerances. Folding changed 70 first neighbors, so retrieval kept full-width fingerprints.')

start('4B    /    Few-shot prediction','One reference or ten?',
'Compare methods at identical measurement budgets. The fixed panel has 258 three-way choices from 33 linked groups. The broad one-reference population is much larger.','Evidence   /   conditional.csv, reference.json, FEW_SHOT_LEARNING_REPORT.md')
ks=[0,1,2,3,5,10]
def seq(m,f='mae'):
    return [float(next(r[f] for r in cond if r['scope']=='fixed' and r['method']==m and int(r['k'])==k)) for k in ks]
sub(169,'Fixed-panel MAE by number of supplied measurements')
plot(222,list(map(str,ks)),[(n,seq(m),col) for m,n,col in [('gp','Gaussian',blue),('nearest','Nearest',rust),('half','Equal blend',teal)]],.15,.60,[.15,.30,.45,.60],height=136)
table(403,[130,80,80,105,115],[['At ten','MAE','RMSE','First hit','Top two']]+[[n]+[f'{seq(m,f)[-1]:.4f}' if j<2 else f'{seq(m,f)[-1]:.2%}' for j,f in enumerate(['mae','rmse','hit','top2'])] for m,n in [('gp','Gaussian'),('nearest','Nearest'),('half','Equal blend')]])
para(535,'Nearest alone won 31 times versus 22 for Gaussian. Seven of the nine net wins occurred outside near ties. Shrinking solvent-specific differences is one plausible mechanism. The blend reduced MAE by .01508 [-.02876, -.00240 for new minus nearest]. The first-hit gain of 1.55 percentage points had a paired interval of -1.49 to +4.67 points.')
note(650,'One-reference counterexample','On 2,367 available panels across 203 groups, Gaussian scored .45089 against .45739 for the blend and .47540 for nearest. The blend was worse than Gaussian. No single method is qualified for all budgets.')

start('4B    /    Binary mixtures','Interior readings change the task',
'At fixed pure-solvent endpoints, estimate hidden log solubility. A natural cubic spline and straight segments use exactly the same additional measured compositions.','Evidence   /   profiles.csv, reference.json, MIXTURE_OPTIMIZATION_REPORT.md')
sub(170,'MAE on the remaining compositions')
table(192,[74,86,91,92,75,92],[['Basis','Interior','Hidden','Segments','Spline','Groups']]+[[basis.title(),str(k),f"{int(d['rows']):,}",f"{float(a['mae']):.5f}",f"{float(d['mae']):.5f}",d['groups']] for basis in ['mole','mass'] for k in range(4) for a,d in [[next(r for r in profiles if r['basis']==basis and int(r['k'])==k and r['method']==m) for m in ['segments','spline']]]],24)
para(438,'At two readings the paired spline-minus-segment changes were -.01063 [-.01526, -.00641] for mole composition and -.00934 [-.01584, -.00470] for mass composition. The comparison excludes the measured anchors. The hidden rows and eligible systems change across budgets.')
sub(531,'Endpoints alone still miss the peak')
para(555,'The stronger historical endpoint regressions achieved .1910 and .2039, above the .15 target. The separate enhancement forest detected 62.94% of mole-basis positives at 40.48% precision. For mass basis the figures were 32.90% and 32.58%. A peak exceeds the better endpoint by more than .10 log units in this test.')
note(659,'Keep the physical boundary visible','Exchange tests preserve the same physical anchor set. Smooth interpolation cannot establish a stable liquid, an unchanged solid or a safe optimum. Continuous composition optimization and ternary transfer remain disabled.')

start('4B    /    Crystallization','Feasibility and uncertainty',
'On 237 historical menus, 189 had a feasible choice under a 75% theoretical recovery floor. The policy must avoid invalid selections and retain feasible options together.','Evidence   /   checks.csv, reference.json, score.json, UNCERTAINTY_REPORT.md')
sub(168,'Highest predicted recovery first  •  synthetic stress')
table(187,[200,80,105,125],[['Scenario','Checks','Invalid / picks','Valid / feasible'],['Optimistic point',1,'15 / 201','186 / 189'],['Exact values plus box',1,'0 / 154','154 / 189'],['Optimistic point',2,'16 / 205','189 / 189'],['Exact values plus box',2,'0 / 158','158 / 189'],['Adverse values plus box',2,'0 / 131','131 / 189'],['Cold conversion halved plus box',2,'33 / 222','189 / 189']],24)
para(385,'The optimistic point policy produced 7.46% invalid selections. The conservative one-check policy retained 81.48% of feasible menus. These are different scenarios. The perturbations use ±.05 log units and separate conversion sensitivities. Perfect reveals cannot establish assay repeatability.')
sub(479,'Planning and interval utility')
para(504,'With two exact checks, highest first found 171 best choices. Switching the second check to largest curve disagreement found 170. The difference of -.42 points [-2.38, +1.31] does not demonstrate a practical gain. No real laboratory cost or time was measured.')
para(584,'Historical simultaneous coverage reached 136 of 151 articles at mean full width .549 logs. The new forest covered 223 of 247 groups at 5.281 logs. Its interval spans about 191,000-fold. A two-log diagnostic cap rejected every case.')
note(670,'Qualification requires both criteria','Prespecify useful width and operating loss. Obtain independent paired hot and cold repeats with temperature, solid identity and common-mode errors. Measure calibration after selection.')

start('Workbench    /    Measured data','Compare the two curve profiles',
'The desktop and CLI call the same Rust engine. Each saved revision records the selected identifier. Unknown identifiers are rejected. Old projects default to the direct rule.','Workbench 0.4.1   /   Synthetic ethanol case   /   screens/reciprocal.png')
screen(161,'reciprocal')
sub(529,'A transparent calculation at 280 K')
para(552,'For ethanol, x=.005 at 270 K and .013 at 290 K. Linear interpolation of log₁₀ x in temperature gives the geometric mean .00806226. Using 1/T puts slightly more weight on the high anchor and yields .00820100. Exact observations take precedence. The spread describes model sensitivity.')
note(659,'Use the registry to reproduce a result','Select a named profile in Settings, rerun, save a new revision and export the matched JSON and PDF. Revert to the earlier profile to roll back. The analysis worker reports progress and supports cancellation between stages.')

start('Workbench    /    Balance review','A point estimate can miss a limit',
'The point calculation and the adverse corner of a supplied joint range can lead to different inventory conclusions. Solvent use is a separate objective from recovery.','Workbench 0.4.1   /   Synthetic cooling project   /   screens/balance.png')
screen(160,'balance')
sub(528,'Worked example  •  saturated charge')
para(553,'For 10 mol initial solute and hot x=.05, charge 10 × .95/.05 = 190 mol of water. At cold x=.01, 1.9192 mol of solute remains dissolved and theoretical recovery is 80.81%. At 18.015 g/mol the water charge is 3.42285 kg. Setting an illustrative cap of 3.45 kg admits the point estimate.')
note(657,'What to check before acting','The lower hot bound .049 raises the charge to 3.49638 kg. Verify stock and the underlying measurements. No probability is attached to this corner. Neither equilibrium recovery nor a smooth solubility curve establishes isolated yield.')

start('4C    /    End-to-end performance','Export was the bottleneck',
'Release binaries alternated order. Each size used one warm-up and nine measured process pairs. The workload repeats a synthetic 22-row example with unique row IDs.','Evidence   /   paired.csv, clean_pairs.csv, equivalence.log, regression.log')
sub(169,'Whole process  •  median elapsed milliseconds')
table(190,[81,86,86,68,95,94],[['Rows','Old ms','New ms','Speedup','Old KiB','New KiB']]+[[f'{n:,}',f'{a:.2f}',f'{b:.2f}',f'{a/b:.2f}×',f'{ra:,.0f}',f'{rb:,.0f}'] for n in [22,1000,5000,20000] for (a,ra),(b,rb) in [[(v['wall_ns'][1],v['peak_kib'][1]) for v in [ref['timing'][str(n)+t] for t in ('old','new')]]]],27)
sub(359,'Where the time went at 20,000 rows')
for j,(k,name) in enumerate([('analysis_us','Analysis'),('snapshot_us','Snapshot'),('export_us','Export')]):
    y=385+46*j
    text(L,y+11,name,10,ink,'B')
    for a,arm in enumerate(['old','new']):
        v=ref['timing']['20000'+arm][k][1]
        box(L+88,y+15*a,v,10,grey if a==0 else teal)
        text(L+96+v,y+8+15*a,arm+'  '+f'{v:.1f} ms',8.5,grey if a==0 else teal)
para(542,'Borrowing typed fields removed a temporary JSON tree. PDF generation now escapes text in a single pass and releases completed objects. Median export fell from 304.65 to 96.40 ms. Default scientific outputs matched in three sets of 40 pairs. Pagination changed to accommodate additional diagnostics.')
note(651,'Scope of the timing claim','The new process ranged from 257.2 to 264.8 ms at 20k. The clean repeat median was 265.6 ms and the final build took 264.4 ms. Output used a temporary filesystem. RSS is the median process high-water mark. No cold-disk, frame-rate or analyst-time claim.')

start('4C    /    Scaling','Threads, transfers and temperature',
'The host had a Ryzen 5 5600G with six physical cores and twelve logical CPUs, 30 GiB visible RAM and an RTX 3060. Portable Rust release builds used rustc 1.97.0.','Evidence   /   host.txt, kernels.csv, gpu.csv, THERMODYNAMIC_PERFORMANCE_REPORT.md')
sub(168,'One million cooling balances  •  speedup versus one worker')
workers=[1,2,4,6,8,12]
t=[ref['kernels'][f'batch_cooling/1000000/{i}'][1] for i in workers]
plot(217,[str(i) for i in workers],[('Rayon workers',[t[0]/x for x in t],teal)],0,5,[0,1,2,3,4,5],'.0f',125)
para(397,'The median fell from 16.19 to 3.33 ms. Efficiency at twelve workers was 41%. A 1,000-item batch barely changed at twelve. Pools were built outside timing and the ordered checksum was preserved. The small desktop workflow retained its background worker.')
sub(485,'GPU  •  1,048,576 double-precision interpolations')
table(505,[161,102,123,124],[['Five process runs','CPU pass','GPU resident','GPU with copies'],['Median elapsed time','2.063 ms','.155 ms','4.300 ms']])
para(586,'Setup added 134.78 ms at the median. Maximum observed deviation was zero. A resident kernel can run quickly while a complete pass loses on transfers. The application keeps its CPU implementation.')
note(661,'NRTL improves when temperature is fixed','Preparing an isotherm cut 100,000 activity evaluations from 1.733 to .415 ms. Ten thousand bracketed solves fell from 5.489 to 3.125 ms. Reuse at another temperature is rejected. Local curvature alone cannot certify global phase stability.')

start('4C + 4D    /    Trade-offs','The accuracy and speed frontier',
'Within the two matched blind fits, both models remain on the frontier. One costs less to run and the other has lower error. Neither clears the scientific target.','Evidence   /   score_trials.csv, kernels.csv, ML_PERFORMANCE_REPORT.md')
sub(166,'Blind comparison  •  lower left is preferable')
x=L+52;y=201;w=D-76;h=165
for v in [.73,.75,.77,.79,.81]:
    cy=y+(.81-v)*h/.08;line(x,cy,x+w,cy);text(x-9,cy+3,f'{v:.2f}',9,grey,'N','right')
for v in [80,110,140,170,200]:
    xx=x+(v-80)*w/120;text(xx,y+h+18,str(v),9,grey,'N','center')
for j,r in enumerate(read('score_trials.csv')):
    xx=x+(float(r['predict_s'])*1000-80)*w/120
    cy=y+(.81-float(r['mae']))*h/.08
    col=teal if j else blue
    c.setFillColor(HexColor(col));c.circle(xx,H-cy,5,fill=1,stroke=0)
    text(xx-11 if j else xx+11,cy+3,('G19   .7482' if j else 'A   .7998'),10,col,'B','right' if j else 'left')
text(L,189,'MAE',8,grey,'B')
text(W/2,409,'Batch inference time in ms   /   calibration and comparison rows',9,grey,'B','center')
table(436,[90,102,99,109,110],[['Model','Fit','Inference','Reload','JSON size'],['A','1.212 s','92.3 ms','23.3 ms','12.23 MB'],['G19','2.758 s','189.9 ms','57.8 ms','30.70 MB']])
para(542,'These are single instrumented runs. Prediction values matched after reload. The development job peaked at 388,544 KiB for the process, including ingestion and 19 serial fits. A serialized model size is different from runtime memory.')
para(613,'The CSV parser reused its row buffer. It read and checked a million repeated mole fractions in 209 ms from memory. The workload excludes source acquisition, identity resolution, joins and storage.')
note(683,'No cross-vendor speed frontier','The external run used cached descriptors and different outputs. Only compare wall times after matching startup, preprocessing, precision, model accuracy and the required reports.')

start('4D    /    Competitive evidence','FastSolv led on compatible cases',
'Four external checkpoints reproduced the archived output. Predictions use the original approximate solvent-density convention. Training exposure remains unresolved.','Evidence   /   fastsolv.log, external.json, feos_reference.json, workflow.csv, COMPETITOR_SOURCE_REGISTER.csv')
sub(167,'Blind error  •  matched query conditions')
strata=['matched','possible_v1','outside_v1','absent_v2']
names=['Compatible rows','Possible v1 overlap','Outside v1 screen','Absent from v2.0']
table(188,[162,75,94,91,88],[['Exposure','Rows','FastSolv','Extended','G19']]+[[n,f"{e['rows']:,}"]+[f"{e[m]['mae']:.4f}" for m in ['fastsolv','extended','G19']] for n,e in zip(names,[external[t] for t in strata])],23)
para(331,'Of 24,129 rows, 3,026 fell outside the chemical domain and 66 lacked eligible density. Eight mapped predictions reached x >= 1 and remain in the results. Outside the v1 screen, equal-component weighting changes the direction of the extended forest comparison. Its paired interval includes zero.')
sub(426,'Best of three  •  same queries, zero references')
table(445,[162,75,94,91,88],[['Exposure','Panels','FastSolv','Extended','G19']]+[[n,f"{e['panels']:,}"]+[f"{e[m]['hit']:.2%}" for m in ['fastsolv','extended','G19']] for n,e in zip(names,[external[t] for t in strata])],22)
para(584,'The secondary test lost 553 incomplete panels. On 861 outside-v1 panels, extended minus FastSolv was -5.57 points [-12.33, +.40]. G19 lost 11.73 points [-19.22, -4.14]. The v2.0 filter is a separate sensitivity. No filter proves training independence.')
note(666,'Other executed comparisons','FeOs with zero binary interaction gave .225 MAE versus .444 for a learned residual on two development solutes. Coefficients were missing. LibreOffice Calc agreed on four synthetic balances. The reporting workloads differed.')

start('Qualification    /    Scorecard','No original predictive gate cleared',
'The thresholds apply to their original information budgets. Added observations may help with a different task. The replayed baselines below remain the strongest supported evidence for these gates.','Evidence   /   SCIENTIFIC_ACCEPTANCE_MATRIX.csv, MODEL_CAPABILITY_MATRIX.csv, RISK_REGISTER.csv')
table(172,[193,99,114,104],[['Capability','Target','Observed','Decision'],['Blind MAE','< .50','.7250','Failed'],['One reference MAE','< .40','.4509','Failed'],['Mole endpoint MAE','< .15','.1910','Failed'],['Mass endpoint MAE','< .15','.2039','Failed'],['Mole recall / precision','>70 / >=50%','62.9 / 40.5%','Failed'],['Mass recall / precision','>70 / >=50%','32.9 / 32.6%','Failed'],['Article coverage + utility','>=90%','90.07%','Width open'],['Invalid choices','<5%','7.46%','Failed'],['Feasible menus retained','>=90%','81.48%','Failed'],['Experiment selection','Paired gain','Inconclusive','Open']],26)
sub(502,'What remains available')
para(528,'Use exact readings, local interpolation, global fit diagnostics and closed-system equilibrium calculations under explicit assumptions. Keep user bounds separate from calibrated intervals. The new research models are not available as production prediction profiles.')
sub(621,'Which comparisons remain open')
para(645,'No matched licensed execution of COSMOquick, COSMOtherm, SCM COSMO-RS, DWSIM Premium+, HSPiP, Aspen Plus or Dynochem. The SolProp route lacked a common input and exposure boundary. The inventory covers 21 alternatives, including services with different objectives.')
text(L,752,'No demonstrated external scientific or computational superiority.',11,rust,'B')

start('Qualification    /    Next decision','What would change the decision?',
'The software passed the exercised Linux workflows. Independent chemical evidence, operator qualification and release rights remain open.','Local dossier   /   REPRODUCING.md, INDEPENDENT_VERIFICATION.md, PHASE_5_ROADMAP.md')
sub(169,'01    Reproduce the software')
para(192,'The locked baseline is bd682fe. Registration at 2b4af0b preceded development selection at 06d2e6c. A fresh source export reproduced five prediction traces, five summary tables and three reference summaries, then the external ranking audit. This is single-author verification, with shared data and separate numerical checks.')
para(281,'Formatting, strict Clippy, builds and 79 tests in each of debug and release passed for the workspace, Workbench and new experiments. Both profiles passed a synthetic Xvfb workflow with CLI agreement. The extracted package passed 378 checksums and four PDF checks after a stale profile label was fixed. Native Windows and human usability were not tested.')
sub(383,'02    Protect the next scientific evaluation')
para(406,'Obtain explicit authorization and independent custody. Assign new laboratories, consecutive campaigns, publications and linked chemical families before training. Preserve failed and censored experiments, exact solid identity, temperatures, common-mode errors and replicate histories. Define useful widths and decision costs in advance.')
sub(511,'03    Resolve the operational conditions')
para(534,'Retest under the intended operating system and compare the incumbent workflow with the same inputs and deliverables. Resolve third-party notices, dependency maintenance, data and model rights, private storage, backups, signing and operator safeguards. No external release is authorized.')
note(633,'Where to inspect the evidence','Open reports/phase_4bcd/PHASE_4BCD_FINAL_REPORT.md for the decision record. The scientific, performance and competitor tables retain denominators and failed gates. Raw measurements are under benchmarks/phase_4bcd and the learning guide is in learning/PHASE_4BCD_GUIDE.md.')
c.save()
