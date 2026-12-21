"""Render the internal qualification dossier from local evidence and native captures."""
from pathlib import Path
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics as metrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor as color
import csv
for f,n in [('N','Regular'),('B','Bold')]:
    metrics.registerFont(TTFont(f,'/usr/share/fonts/truetype/noto/NotoSans-'+n+'.ttf'))
doc=canvas.Canvas('output/pdf/SolventIQ-Phase-4.pdf',pagesize=(612,828),invariant=1)
doc.setTitle('SolventIQ Workbench | Phase 4 qualification decision')
doc.setAuthor('SolventIQ | Internal engineering review')
ink='#132F43';slate='#425D70';sea='#006F6D';mint='#5CE0C2';bg='#EDF4F5';white='#FFFFFF';amber='#954609';blue='#415AAE'
def box(x,y,w,h,c):
    doc.setFillColor(color(c));doc.rect(x,828-y-h,w,h,fill=1,stroke=0)
def txt(x,y,s,z=11,c=ink,f='N'):
    assert metrics.stringWidth(s,f,z)+x<=604,(s,z)
    doc.setFillColor(color(c));doc.setFont(f,z);doc.drawString(x,828-y,s)
def para(y,s,x=44,w=524,z=11,c=slate):
    line=''
    for word in s.split():
        if metrics.stringWidth((line+' '+word).strip(),'N',z)>w:
            txt(x,y,line,z,c);y+=z*1.53;line=''
        line=(line+' '+word).strip()
    txt(x,y,line,z,c)
    return y+z*1.53
def shot(y,n,x=44,w=524):
    h=w*875/1350
    doc.drawImage('commercial/phase_4/screens/'+n+'.png',x,828-y-h,w,h)
def page(section,title):
    doc.showPage()
    box(44,38,28,4,sea);txt(83,44,section.upper(),9,sea,'B')
    txt(44,90,title,24,ink,'B')
    box(44,773,524,1,'#C9DBDE')
    txt(44,795,'SOLVENTIQ    /    WORKBENCH      •      INTERNAL EVALUATION      •      21 DEC 2026',8,slate,'B')
    txt(545,795,str(doc.getPageNumber()).zfill(2),10,sea,'B')
def sub(y,t):txt(44,y,t,15,ink,'B')
def table(y,widths,rows,h=31,z=10):
    for j,row in enumerate(rows):
        box(44,y,524,h,ink if j==0 else (bg if j%2 else '#F8FAFA'))
        x=44
        for k,(w,s) in enumerate(zip(widths,row)):
            f='B' if not j or not k else 'N'
            assert metrics.stringWidth(s,f,z)<w-10,(s,w)
            txt(x+7,y+h*.64,s,z,white if not j else (sea if k==0 else ink),f);x+=w
        y+=h
def call(y,a,b):
    box(44,y,524,85,bg);box(44,y,4,85,sea);txt(61,y+24,a,12,sea,'B');para(y+45,b,61,488,10)
def source(y,name,url):
    txt(44,y,name,10,sea,'B')
    doc.linkURL(url,(44,825-y,568,840-y),relative=0,thickness=0)
def evidence(name):return list(csv.DictReader(open('benchmarks/phase_4/'+name+'.csv')))
box(0,0,612,828,ink)
txt(44,56,'SOLVENTIQ     /     PRODUCT ENGINEERING                                 04      •      21 DEC 2026',10,mint,'B')
txt(42,140,'SolventIQ Workbench',40,white,'B')
txt(44,180,'From measurement to a reviewable comparison',17,white)
shot(224,'projects')
txt(44,620,'03  /  06      INTERACTIVE PRODUCT PROTOTYPE',13,mint,'B')
para(655,'A local Rust application can now preserve the evidence behind a solvent screen, calculate conditional equilibrium balances and reopen the same review. Whether it reduces total scientist effort is still unanswered.',44,510,13,white)
txt(44,788,'INTERNAL ONLY      /      NO CUSTOMER STUDY OR DISTRIBUTION AUTHORITY',9,mint,'B')
page('01    Product scope','The first workflow worth testing')
para(130,'A process scientist receives a table, encounters inconsistent measurements and must justify which comparisons are admissible. The unit of work is the reviewed report. The first customer hypothesis is a solid-state laboratory that repeats this task across many client campaigns.')
shot(201,'data')
sub(578,'What changed')
para(604,'The desktop binds the original file, column mapping, site declarations and calculation state to a portable revision. The 22-row example deliberately includes a duplicate, a conflict, a missing endpoint, an extrapolation and incompatible evidence states.')
call(672,'Eligibility before calculation','Only four of nine candidates support a point balance. The rest stay visible. No user is asked to interpret an absent value as a zero concentration or as a solvent rejection.')
page('02    Traceability','Follow a result back to the source')
shot(116,'curves')
sub(493,'Temperature support')
para(520,'A uses exact simulated endpoints. B uses a local log-linear interpolation between 270 and 290 K. The geometric mean of 0.005 and 0.013 is 0.0080623 at 280 K. A full-series least-squares fit is a diagnostic comparison. Its residuals do not calibrate the uncertainty of future observations.')
sub(600,'A closed equilibrium example')
para(627,'For 10 mol of solute at hot saturation x = 0.05, the charge is 190 mol of water. At x = 0.01, 190/99 mol remain dissolved. The theoretical crystal amount is 8.0808 mol. No kinetic, polymorph, filtration, safety or actual yield inference follows.')
para(718,'Evidence type   /   Synthetic demonstration with independent arithmetic checks.',z=10,c=sea)
page('03    Decision support','A trade-off a reviewer can inspect')
shot(115,'comparison')
sub(493,'High recovery can require more solvent')
table(515,[148,106,123,147],[['Demo candidate','Recovery','Gross kg/kg','Point limits'],['A   Water','80.81%','2.8022','Within'],['B   Ethanol','80.49%','9.0873','Within'],['H   Ethyl acetate','88.23%','19.3587','Outside'],['I   2-Propanol','63.65%','12.3898','Outside']],27)
para(683,'The limits here are illustrative. A dominates B under these two point objectives. H has the highest theoretical recovery but exceeds the gross-demand ceiling. No automatically selected solvent or validated probability is displayed.')
page('04    Retrospective analysis','A better estimate can miss the winner')
para(128,'The same 258 historical panels from 33 connected groups support every reference budget. The three hidden candidates and reference identities match across methods. This selected population cannot substitute for broad or independent validation.')
gp=[r for r in evidence('conditioning') if r['method']=='gp']
off=[r for r in evidence('conditioning') if r['method']=='offset']
near=[r for r in evidence('conditioning') if r['method']=='nearest']
sub(214,'Mean absolute error in log10 mole fraction')
for i,(name,c) in enumerate([('Gaussian',sea),('Offset',amber),('Nearest correction',blue)]):
    x=44+147*i;box(x,232,12,4,c);txt(x+18,238,name,9,c,'B')
for j in range(5):
    y=264+39*j;box(90,y,450,.6,'#D9E3E8');txt(52,y+3,f'{.6-.1*j:.1f}',9,slate)
for series,c in [(off,amber),(gp,sea),(near,blue)]:
    last=None
    for i,r in enumerate(series):
        x=96+87*i;y=264+390*(.6-float(r['mae']))
        doc.setStrokeColor(color(c));doc.setLineWidth(1.8)
        if last:doc.line(*last,x,828-y)
        doc.setFillColor(color(c));doc.circle(x,828-y,3,stroke=0,fill=1);last=(x,828-y)
        if series is gp:txt(x-4,444,r['k'],10,ink,'B')
txt(211,465,'Reference count   /   categorical spacing',9,slate)
table(483,[118,63,63,63,63,63,91],[['References']+[r['k'] for r in gp]]+[[label]+[f"{100*float(r['hit']):.1f}%" for r in data] for label,data in [('Gaussian hit',gp),('Offset hit',off),('Nearest hit',near)]],28)
para(632,'At five references the Gaussian method picked the maximum in 48.6% of 72 near ties and 73.7% of the other panels. A common offset cannot reorder candidates absent clipping or ties. Nearest correction remains an important simple control for a future study.')
para(735,'No model promoted. Historical broad one-reference MAE remains 0.4509 against a target below 0.40.',z=9.5,c=sea)
page('05    Measurement error','Why automated selection stays off')
para(130,'We perturbed the observed endpoints after choosing the largest historical predicted recovery. One simulated confirmation per menu. The reference is the original stored recovery. The errors are sensitivity inputs, not measured laboratory failure probabilities.')
sub(219,'237 menus   /   160 components   /   189 feasible')
table(242,[232,137,155],[['Observed inputs','Invalid / selected','Valid / feasible'],['Perfect confirmation','0 / 187','187 / 189'],['Hot high and cold low','15 / 201','186 / 189'],['Opposing adverse signs','0 / 155','155 / 189'],['Cold value halved','41 / 228','187 / 189'],['Missing by row key','0 / 150','150 / 189'],['Conservative box on exact data','0 / 154','154 / 189']])
para(488,'Optimistic shifts of 0.05 log gave 7.46% invalid selections. The paired component resampling interval for that rate was 4.26–11.24%. Conservative retention was 81.48% (75.00–87.57%). The gates remain below 5% invalid and at least 90% retention.')
sub(581,'Intervals too wide for the proposed filter')
para(606,'With ten references the mean width was still 2.884 log units, about 766-fold. Thirty-one of 33 groups were covered simultaneously. Every panel was rejected by the exploratory one-log cap. Selective coverage is undefined. No scientist-approved external width exists.')
call(674,'Falsification changed the count','Rejecting rectangles whose upper corner exceeds the physical domain reduced conservative retention from 155 to 154. Both runs are preserved.')

page('06    Workflow evidence','The spreadsheet is a capable control')
para(128,'A generated workbook with explicit formulas, curve chart and duplicate checks was recalculated in LibreOffice Calc 26.2.7.3. All 22 converted values and four supported equilibrium comparisons matched. The worksheet also detected the planted conflict.')
table(205,[139,85,94,206],[['Process','First ms','Median ms','Output scope'],['Workbench batch','4.363','3.885','Snapshot, PDF, JSON'],['Phase 3 CLI','2.030','2.264','Candidate JSON'],['Calc','256.162','252.417','Recalculated workbook']])
para(362,'Five timed repeats after the first launch on local temporary storage. The previous CLI was faster. These output scopes differ. The worksheet requires template setup and the legacy CLI needs further reporting. No controlled measurement of staff time was made.')
sub(463,'What a pilot must observe')
para(490,'Have an independent evaluator assign matched campaigns and grade de-identified outputs. Count setup, correction, verification, review and rework. Log the cost of training once. Require accurate classifications and complete evidence before comparing effort.')
sub(590,'Scaling rehearsal')
para(616,'With 20,000 repeated inputs the final batch ran in 0.46 s. Analysis took 85 ms and rendering and structured export took 305 ms. Peak resident memory was about 157 MiB. A repeated source stresses the software without adding chemical evidence.')
para(729,'Open question   /   Can the integrated record save net review time against a maintained workbook?',z=10,c=sea)
page('07    Commercial scenarios','A price depends on usage and support')
para(126,'The audience is a team repeatedly reviewing pure-solvent screens. Ardena offers 20- and 35-solvent packages. Processium and CARBOGEN AMCIS describe relevant services. None has expressed purchasing interest to this project. No outreach was sent.')
sub(215,'Illustrative annual dollars   /   2 hours saved per campaign')
table(236,[178,78,91,85,92],[['Offer','Fee','Buyer cap','Cost floor','Sites needed'],['Desktop','600','1,377','1,180','848'],['Team','3,000','6,120','4,651','105'],['Site','9,000','12,240','10,587','30'],['Standard site','4,500','10,370','3,187','54'],['Pilot, one-off','2,500','136','9,738','1,656']],29)
para(449,'Assumptions include 25% buyer return, $85 per labor hour and 600 founder hours for onboarding, acquisition and support. The cost floor assumes full capacity. No value is assigned to experimental savings or avoided errors.')
sub(544,'What would change the decision?')
para(569,'The standardized site scenario requires 0.921 net hours saved on each of 80 campaigns. At half usage it requires twice as much. Just 14 of 168 grid points fit both price bounds. This count says nothing about their likelihood.')
call(669,'First-year capacity is the constraint','Steady-state break-even needs 54 standard sites at lower churn. The modeled founder can onboard only 42 in year one. There is no verified runway or sponsor.')
page('08    Readiness review','An interactive prototype, level 3 of 6')
table(123,[120,122,282],[['Gate','Assessment','Evidence needed next'],['Technical','Linux rehearsal','Native site installation and resilience tests'],['Scientific','Review only','Site evidence and independent assay bounds'],['Workflow','Open','Counterbalanced human comparison'],['Paid pilot','Blocked','Sponsor, evaluator, permissions and protocol'],['Commercial','Blocked','Paid demand, rights and sustainable delivery']],33)
sub(367,'What passed locally')
para(393,'All 64 predecessor tests and 13 historical digests matched. A clean offline build ran the 11 new integration tests. The extracted package imported a real file of simulated observations, saved, reopened and reproduced the same numerical analysis in desktop and CLI. Testing used one Linux host and a private X display.')
sub(500,'What remains outside the evidence')
para(526,'Unkeyed checksums detect accidental corruption. They do not provide authentication. Project custody depends on the workstation. The advisory review retained one font-parser maintenance warning. Twenty dependency notice sets need investigation. Windows, signing, hostile-file resilience and regulatory use are unqualified.')
call(666,'Recommended next action','Seek authority for discovery interviews. Only after a sponsor and independent evaluator agree on custody and a baseline should a six-campaign feasibility evaluation proceed.')
page('09    Evidence index','Reproduce the review')
para(125,'Use the repository root on branch phase-4-workbench. The clean release source was 6625d40. Historical research and advisory replays require the pinned local inputs. The desktop demo needs only the Linux executable.')
for i,s in enumerate(['bash scripts/phase_4/check.sh','workbench/target/release/solventiq-workbench demo OUT_DIR','bash scripts/phase_4/replay.sh','.venv/bin/python scripts/phase_4/report.py']):
    txt(52,210+i*24,s,10,sea,'B')
para(320,'Create OUT_DIR before running. The reproducibility guide covers dependencies, artifact keys, test commands and the clean-build procedure. Exact assay rows, controlled configuration, fitted values and decisions are stored in the synthetic example package.')
sub(410,'Supporting material')
para(436,'reports/phase_4 contains the protocol, gate decisions, risk register, human study design, notices assessment and draft pilot. benchmarks/phase_4 holds numeric tables and a live spreadsheet. commercial/phase_4 contains the unpublished demonstration. No prior research data is required for the example.')
sub(553,'Primary references   /   select a title to open')
for i,(s,u) in enumerate([
('Ardena   /   Solid-state screening packages','https://ardena.com/services/solid-state/solid-state-research-quote/'),
('Processium   /   Crystallization processes','https://www.processium.com/en/expertise/crystallization-processes/'),
('CARBOGEN AMCIS   /   Crystallization in drug development','https://www.carbogen-amcis.com/crystallization'),
('LibreOffice   /   Calc spreadsheet','https://www.libreoffice.org/discover/calc/'),
('DWSIM   /   Crystallization results','https://dwsim.org/help/main/63-results.html'),
('RustSec   /   Font-parser maintenance advisory','https://rustsec.org/advisories/RUSTSEC-2026-0192.html'),
('WO2025073762A1   /   Solvent screening publication','https://patents.google.com/patent/WO2025073762A1/en')]):
    source(584+i*24,s,u)
doc.save()
