"""Render the internal Phase 3 decision study. Run from the project root."""
import csv,json,io
from pathlib import Path
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics as fm
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.utils import simpleSplit
from pypdf import PdfReader

base=Path("benchmarks/phase_3")
def load(key):
    return json.loads((base/(key+".json")).read_bytes())
f,p,m,d,u=map(load,["forest","panels","mix","decision","diagnostics"])
e=list(csv.DictReader(open(base/"economics.csv")))
for face,file in [("N","noto/NotoSans-Regular"),("B","noto/NotoSans-Bold"),("T","noto/NotoSerif-Bold"),("M","dejavu/DejaVuSansMono")]:
    fm.registerFont(TTFont(face,f"/usr/share/fonts/truetype/{file}.ttf"))
ink="#123044"; teal="#00766B";blue="#3561A5";rust="#A84625";gray="#465F6A"
light="#E2F3ED";cloud="#F0F5F6";line="#CEDDDF";white="#FFFFFF"
W,H=595,842
buffer=io.BytesIO()
c=Canvas(buffer,pagesize=(W,H),invariant=1)
c.setTitle("SolventIQ | Phase 3 • Measurement analysis and qualification")
c.setAuthor("SolventIQ • Internal research")
def rect(x,y,w,h,color):
    c.setFillColor(HexColor(color));c.rect(x,H-y-h,w,h,stroke=0,fill=1)
def rule(x,y,a,b,color=line,width=.7):
    c.setStrokeColor(HexColor(color));c.setLineWidth(width);c.line(x,H-y,a,H-b)
def text(x,y,s,size=10,font="N",color=ink,right=False):
    s=str(s)
    c.setFillColor(HexColor(color));c.setFont(font,size)
    if right:x-=fm.stringWidth(s,font,size)
    assert x>=0 and x+fm.stringWidth(s,font,size)<W-5 and y<830,(x,y,s)
    c.drawString(x,H-y,s)
def para(y,s,x=44,w=507,size=11,leading=17,color=ink,font="N"):
    for v in simpleSplit(s,font,size,w):
        text(x,y,v,size,font,color);y+=leading
    return y
def title(y,s):
    text(44,y,s,14,"B")
def band(y,topic,explain):
    rect(44,y,507,85,light);rect(44,y,3,85,teal)
    text(57,y+21,topic,10,"B",teal)
    last=para(y+40,explain,57,480,10.2,15)
    assert last<y+92,(topic,last)
def start(no,label,head,subtitle,source):
    if no>1:c.showPage()
    c.bookmarkPage(str(no));c.addOutlineEntry(head,str(no))
    rect(44,32,17,5,teal)
    text(69,38,"SOLVENTIQ    /    PHASE 3",9,"B",ink)
    text(551,38,label.upper(),9,"B",teal,True)
    rule(44,53,551,53)
    size=24
    while fm.stringWidth(head,"T",size)>507:size-=.5
    text(44,94,head,size,"T")
    assert para(122,subtitle,size=11.5,leading=17,color=gray)<=175
    text(44,778,source,8,"N",gray)
    rule(44,792,551,792)
    text(44,810,"LOCAL RESEARCH     /     21 DEC 2026     /     SCIENTIST REVIEW REQUIRED",8,"B",gray)
    text(551,810,f"{no:02d}",10,"B",teal,True)
def table(y,widths,head,rows,height=26,sz=9.5):
    assert sum(widths)==507
    for i,row in enumerate([head]+rows):
        rect(44,y,507,height,ink if not i else (cloud if i%2 else white))
        x=44
        for j,(s,w) in enumerate(zip(row,widths)):
            font="B" if not i or not j else "N";size=sz if i else min(sz,9)
            while fm.stringWidth(str(s),font,size)>w-12:size-=.2
            assert size>7.3,(s,w)
            text(x+w-7 if j else x+8,y+height/2+3.3,s,size,font,white if not i else ink,bool(j))
            x+=w
        y+=height
    rule(44,y,551,y)
    return y
def chart(y,series,labels,limit,h=137):
    left,right=83,526
    for j in range(5):
        k=y+h-h*j/4
        rule(left,k,right,k)
        text(left-9,k+3,f"{limit*j/4:.2f}",8,"N",gray,True)
    for i,lab in enumerate(labels):
        x=left+i*(right-left)/(len(labels)-1)
        text(x+6,y+h+16,lab,8.5,"B",gray,True)
    for j,(label,values,color) in enumerate(series):
        x=left+j*197
        rect(x,y-25,12,4,color);text(x+17,y-20,label,9,"B",color)
        prev=None
        for i,v in enumerate(values):
            x=left+i*(right-left)/(len(labels)-1);k=y+h*(1-v/limit)
            if prev:rule(*prev,x,k,color,2.1)
            prev=(x,k)
            c.setFillColor(HexColor(color));c.circle(x,H-k,3.3,stroke=0,fill=1)
def pct(x):return f"{x*100:.1f}%"
def num(x):return f"{x:.3f}"
def bars(y,items,limit):
    for label,v,col in items:
        text(44,y+11,label,9.5,"B")
        rect(189,y,299,14,cloud)
        rect(189,y,299*v/limit,14,col)
        text(551,y+11,num(v),10,"B",col,True)
        y+=26

# Cover
rect(0,0,W,H,ink);rect(43,58,36,7,"#55D6B5")
text(44,108,"SOLVENTIQ     /     PHASE 3",13,"B","#69DEC3")
text(43,190,"Adaptive solvent",38,"T",white)
text(43,240,"screening",38,"T",white)
para(290,"Which measurements improve a decision?",44,496,17,23,white)
para(342,"A reproducible review workflow, a historical benchmark replay and a test of whether a laboratory could justify buying the result.",44,464,13,21,"#C7DCE3")
rule(44,451,551,451,"#506D79")
text(44,491,"RECOMMENDED STATUS     /     02 OF 05",10,"B","#69DEC3")
text(44,531,"Measurement-analysis prototype",22,"T",white)
para(569,"Keep the local measurement checks and equilibrium comparisons. Withhold automatic selection, predictive release and commercial rollout.",44,466,12.5,20,white)
for x,v,l in [(44,"44 / 44","frozen outputs replayed"),(230,"64","clean-build tests passed"),(411,"0","customer studies")]:
    text(x,696,v,23,"B","#69DEC3");text(x,718,l,9,"N",white)
text(44,796,"21 DECEMBER 2026     /     PRIVATE RESEARCH     /     NO PROCESS AUTHORIZATION",9,"B",white)
start(2,"Decision brief","What changed the decision","One reference improves concentration estimates. Better estimates still do not reliably identify the best solvent. The working product is a measurement review aid.","Evidence  /  targets.csv from Phase 2, Phase 3 acceptance matrix and independent verification")
title(186,"Frozen goals and their outcomes")
table(204,[165,125,140,77],["Task","Requirement","Historical result","Status"],[
["Blind log error","below 0.50","0.725","Miss"],
["Broad one-reference","below 0.40","0.451","Miss"],
["Endpoint MAE, mole / mass","below 0.15","0.191 / 0.204","Miss"],
["Enhancement, mole","recall >70%, PPV ≥50%","62.9% / 40.5%","Miss"],
["Enhancement, mass","same","32.9% / 32.6%","Miss"],
["Simultaneous coverage","≥90%, useful width","136/151 historical","Open"],
["Risk and retention","<5% and ≥90%","0.66% and 79.9%","Miss"],
["Experiment choice","paired advantage","interval spans zero","Open"]],25)
title(470,"How to read the evidence")
para(494,"Historical means previously inspected outcomes. Replayed means the earlier numerical result matched its frozen digest. New retrospective experiments use those same historical groups. Exploratory extensions were recorded separately after primary scoring.")
para(579,"The new article case uses one publicly available paper. Verification by another code path can find numerical errors but cannot establish external scientific replication. There is no independently validated result or buyer commitment.")
band(666,"Commercial decision","Keep the prototype local. Require independent custody, a useful-width agreement, a timed incumbent comparison and a funded sponsor before considering an external pilot.")
start(3,"Data  /  replay and new case","Count groups before observations","The original two chemical tables contain 300,918 row links. Connecting publications and solute identities leaves 1,295 groups. Laboratory independence remains unknown.","Sources  /  DATA_REVIEW.md, acquired.sha256, source.json and reference.json")
title(183,"Which evidence can answer which question?")
table(202,[163,78,91,175],["Source","Rows","Systems","Permitted use here"],[
["BigSolDB 2.2","125,752","13,447","Historical pure-solvent tests"],
["MixtureSolDB","175,166","2,984","Separate composition bases"],
["Wen et al. 2026","64","8","One temperature case"],
["Ren et al. 2026","298","3","Quarantine, pH and hydration"]],28)
title(378,"A new case for a worksheet comparison")
para(403,"Daptomycin in eight solvents. Use measured x only. Estimate 278.15 K from 293.15 and 313.15 K, then estimate 293.15 K from the extremes separately. Both tasks reuse the same systems. The source discusses amorphous material.")
source=load("source")["daptomycin"]
table(476,[180,105,104,118],["Estimator","Cold MAE","Interior MAE","Best hit, both"],[[label,num(source["cold"][k]["mae"]),num(source["interior"][k]["mae"]),"Yes"] for k,label in [("carry","Carry nearest"),("worksheet","Linear in T"),("inverse","Linear in 1/T")]],27)
para(615,"By contrast, the historical 665-series article challenge favored direct temperature, 0.066 vs 0.074. Its paired article interval crosses zero.",size=10.5)
band(666,"One compound is one case","No DOI match was found for the new papers. Meropenem name matches exist in 126 older rows. Name absence for daptomycin cannot prove new chemistry or a new laboratory.")
start(4,"Molecular models  /  retrospective","What additional features bought","The same 36-tree model was trained with controlled additions. Simple string counts capture most of the observed change. The blind error target remains out of reach.","Source  /  forest.json, forest_times.csv and FEATURE_ABLATION_REPORT.md. Error units are log10 mole fraction.")
title(177,"Error on 24,129 hidden historical observations")
bars(199,[(lab,f[k]["evaluation"]["all"]["mae"],col) for lab,k,col in [("A   Existing inputs","A",blue),("B   Motif counts","B",teal),("C   Interactions","C",blue),("D   Folded bits","D",rust),("G   Counts + pairs","G",teal)]],.9)
para(351,"The paired mean group change for B vs A is bounded by -0.050 and -0.004 in a 95% component bootstrap. C spans zero. The protocol fixes split budget per node, so a large bit vector can dilute useful candidates.",size=10.4)
title(435,"Training-group learning curve")
chart(482,[("A   /   historical evaluation MAE",[f[k]["evaluation"]["all"]["mae"] for k in ("A25","A50","A")],blue)],["178","356","712"],1,104)
para(629,"Error falls from 0.839 to 0.818 to 0.751. Nested source IDs can change chemistry mix.",size=9.7)
band(666,"Geometry remains optional","On 19,260 matched observations, adding archived StericX channels changed 0.710 to 0.725. The interval for change crosses zero. BitMako preserved same-bit neighbors but did not speed the matched scan.")
start(5,"Conditioning  /  retrospective","How much information helps?","Each panel reserves three hidden solvents. The model receives the same measured references as the correction controls. The fixed cohort comprises only 33 components.","Source  /  panels.json. Points are equally spaced budget categories. The unit of MAE is log10 x.")
ks=[0,1,2,3,5,10]
def gp(k,t="available"):return p[f"{t}_3_{k}_gp"]
chart(211,[(label,[gp(k,t)["mae"] for k in ks],col) for label,t,col in [("Available at each budget","available",blue),("Fixed 258 panels","fixed",teal)]],ks,.8,134)
text(295,381,"Reference measurements per panel",9,"N",gray,True)
table(399,[69,75,83,88,93,99],["Budget","Panels","Groups","MAE","Best hit","Fixed MAE"],[[k,gp(k)["panels"],gp(k)["groups"],num(gp(k)["mae"]),pct(gp(k)["hit"]),num(gp(k,"fixed")["mae"])] for k in ks],25)
para(602,"With one reference a common offset costs 0.475 and the Gaussian correction 0.451. The paired component change is -0.0165 with 95% interval [-0.0268, -0.0053].",size=10.5)
band(666,"Information and algorithm have different prices","A random hashed first reference with the same Gaussian update costs 0.536. The 0.387 result at two references has different eligibility and cannot qualify the one-reference feature.")
start(6,"Ranking  /  new retrospective test","Does the winner survive?","Top three is automatic with three choices. We instead hide six solvents on 1,520 panels across 143 components. Higher concentration is the only objective here.","Source  /  panels.json, six-query cohort. The top-k column counts retention of any true maximum.")
title(182,"Best-solvent identification")
arms=[("Blind blend","0_offset"),("Pairwise logistic","0_pair"),("Listwise softmax","0_list"),("One reference","1_gp")]
bars(205,[(lab,p["available_6_"+key]["hit"],teal if i==3 else blue) for i,(lab,key) in enumerate(arms)],.5)
table(345,[141,72,73,75,72,74],["Estimator","Top 3","Top 5","Pairs","Spearman","Regret"],[[lab,pct(r["top3"]),pct(r["top5"]),num(r["pairs"]),num(r["spearman"]),num(r["regret"])] for lab,key in arms for r in [p["available_6_"+key]]],27)
title(518,"Regression gains can leave a shortlist unchanged")
para(547,"One measured reference reduces six-query MAE from 0.708 to 0.413. Yet best identification edges from 42.2% to 42.5%, while regret rises slightly. The paired hit interval against a matched one-reference offset crosses zero.")
para(617,"Pair and list scores are trained linear alternatives. Their performance cannot isolate the effect of the loss from model capacity.",size=10.3)
band(666,"No automatic ranking","Historical menu membership does not certify chemical suitability. Apply site restrictions, inventory, form and equilibrium checks before any process comparison.")

start(7,"Uncertainty  /  diagnostic extension","Coverage at a useful width","A simultaneous band must cover every scored query in a group. Ranking component maxima protects against counting repeated temperatures as independent trials.","Sources  /  panels.json and diagnostics.json. Width limits are illustrations without site approval.")
title(180,"Mean full width in log10 mole fraction")
bars(202,[(lab,x,col) for lab,x,col in [
("Blind forest",f["G"]["bands"]["width"],rust),("One reference",gp(1)["scaled"]["width"],rust),("Ten, dense only",gp(10)["scaled"]["width"],blue),("Two warm anchors",u["cold_distance"]["width"],teal),("Interior, two anchors",u["middle_constant"]["width"],teal)]],5.5)
para(365,"These are different tasks. One-reference coverage is 90.6% at width 4.24, a span of approximately 17,400-fold. A two-log limit rejects every broad one-shot estimate.",size=10.4)
title(427,"Temperature stress at maximum width 0.5")
table(449,[161,78,83,93,92],["Scale and direction","Median","Reject","MAE kept","MAE rejected"],[[label,num(a["median"]),pct(a["abstention"]),num(a["accepted_mae"]),num(a["rejected_mae"])] for label,k in [("Cold, distance","cold_distance"),("Cold, disagreement","cold_disagreement"),("Interior, disagreement","middle_disagreement")] for a in [u[k]]],27)
para(590,"Disagreement between direct and reciprocal fits changes which cases are retained. Overall component coverage before rejection is 92.5% for cold and 91.7% for interior. This does not establish coverage among accepted cases.",size=10.5)
band(666,"Protect the next evaluation","Freeze an independently chosen useful width, hold entire sites out and account for every abstention. The historical 136/151 complete-article result was obtained after those sources had been inspected.")
start(8,"Thermodynamics and binary mixtures","One more measurement changes the task","The physical residual comparison requires matched thermal data. Composition recovery requires its own measurements. Neither can stand in for blind molecular prediction.","Sources  /  Phase 2 thermal.json, Phase 3 mix.json, THERMODYNAMIC_VALIDATION.md")
title(178,"Thermal controls on 9,238 matched DSC observations")
bars(200,[("Ideal activity",.70437,blue),("Structure",.59951,blue),("Ideal plus residual",.51345,teal)],.8)
para(302,"An effective residual includes observation error. No transferable activity model follows from this gain. The FeOs development probe covers two solutes, without matched fitted pair interactions or independent liquid stability proof.",size=10.4)
title(381,"Composition predictions by solvent-only basis")
mr=[("Mole / 1 excess","mole_1_constant"),("Mole / 2 segments","mole_2_segment"),("Mole / 2 linear RK","mole_2_rk"),("Mass / 1 excess","mass_1_constant"),("Mass / 2 segments","mass_2_segment"),("Mass / 2 linear RK","mass_2_rk")]
table(399,[137,72,66,73,79,80],["Extra anchors","Queries","MAE","Recall","Precision","Peak hit"],[[label,a["n"],num(a["mae"]),pct(a["recall"]),pct(a["precision"]),pct(a["peak_hit"])] for label,k in mr for a in [m[k]]],25)
para(604,"RK fits a linear Redlich-Kister excess. Reported hits use the remaining measured grid plus pure endpoints. Removed interior anchors change the targets.",size=10.5)
band(666,"No composition recommendation","Segment errors improve on matched remaining rows, yet two mass-based segments miss three quarters of strong enhancements. No compatible liquid-phase validation or optimization authority.")
start(9,"Cooling decisions  /  237 menus","Confirmation and solvent burden","A candidate can meet a 75% equilibrium floor and still consume much more solvent than necessary. The two objectives point to different experiments.","Sources  /  decision.json, diagnostics.json, reference.json. Minimum hits use 189 feasible menus.")
title(180,"What does each choice protect?")
arms=[("Worksheet","direct_0"),("Five-point margin","margin_0"),("Highest, confirm","high_confirm_1"),("Gross first, confirm","confirm_1"),("Gross first, confirm","confirm_20pct"),("Highest, confirm","high_confirm_20pct")]
table(200,[149,73,93,93,99],["Strategy","Checks","Bad / made","Valid / 189","Gross minima"],[[label,a["checks"],f"{int(a['failed'])} / {int(a['selected'])}",int(a["valid"]),u[k]["minimum_hits"]] for label,k in arms for a in [d[k]]],27)
title(427,"The price of one extra check per menu")
para(455,"Confirming the highest predicted recovery retains 187 of 189 feasible menus, with a component bootstrap interval of 97.3% to 100%. Requiring a confirmed minimum predicted gross choice retains 173, or 87.4% to 95.5% by interval. The latter finds 93 more true gross minima.")
para(554,"All options assume 3,604 warm measurement slots. A 20% budget adds 456 cold checks. The historical expected-loss rule beat highest first by four best-recovery hits at that budget, but its paired interval crosses zero and it adds a failure.")
band(666,"Perfect checks manufacture a zero","A confirmed-only policy scores against the value it just revealed. A +0.05 log stress to true cold x after selection causes 13 failures among 187 highest-first selections. No failure probability is inferred.")
start(10,"Local prototype  /  synthetic demo","What a scientist can inspect","The Rust CLI creates a private report, preserves the original files and configuration inside it, and shows a comparison in the supplied order. No ranking is issued.","Sources  /  crates/review, experiments/phase_3/demo and PRODUCT_WORKFLOW_GUIDE.md")
title(182,"Example review of a fictional single-form campaign")
table(203,[43,211,77,176],["ID","Evidence","Recovery","Review action"],[
["A","Measured","80.81%","Check supplied joint bounds"],
["B","Interpolated","81.67%","Confirm the missing 280 K value"],
["C","Extrapolated","-","No balance, measure endpoint"],
["D","Insufficient evidence","-","Second endpoint required"],
["E","Excluded by user restriction","-","Leave out of comparison"],
["F","Unresolved scientific assumption","-","Verify identity and phase"],
["G","Invalid scientific input","-","Reconcile conflicting readings"]],27)
title(458,"Inspect the balance, then inspect its support")
para(484,"At 0.05 hot and 0.01 cold mole fraction, the saturated molar ratios are 1/19 and 1/99. Recovery at fixed solvent inventory is 1 - 19/99, or 80.81%. This theoretical balance assumes one unchanged solid and one stable liquid.")
para(574,"The program checks the concentration basis, graph and mass agreement, declared form, method, source, duplicate conditions and site limits. Users remain responsible for confirming every approval. A model spread is not a joint uncertainty interval.")
band(666,"Confidentiality is part of the workflow","Keep the complete JSON under the same controls as the notebook. No automatic telemetry, external training or cloud inference. Role enforcement, signing and approved retention are still open.")
start(11,"Competition and commercial sensitivity","Does the price fit both sides?","The buyer must realize enough net hours to cover the fee. The provider must cover engineering, support, validation and acquisition within a founder's available hours.","Sources  /  economics.csv, COMMERCIAL_ECONOMICS.md and COMPETITIVE_ASSESSMENT.md. USD scenarios only.")
title(183,"Illustration with three hours saved per campaign")
table(202,[133,76,99,97,102],["Offer","Fee","Buyer cap","Supplier floor","Need / capacity"],[[r["offer"].replace("_"," ").capitalize(),f"{float(r['price']):,.0f}",f"{float(r['ceiling_roi25']):,.0f}",f"{float(r['provider_floor_at_capacity']):,.0f}",r["break_even"]+" / "+r["capacity"]] for r in e if r["net_hours"]=="3"],26)
para(439,"Buyer cap assumes 25% first-year ROI. Supplier floor recovers startup over three years at modeled capacity. NA denotes negative contribution. The review-site case needs 80 campaigns and all 30 assumed sites. At one hour saved its buyer ceiling falls to $4,930.",size=10.3)
title(539,"The incumbent can use the same formulas")
para(566,"A competent spreadsheet can reproduce the direct-temperature line and both confirmation policies. DWSIM documents hot/cold comparisons. The prior FastSolv comparison is confounded by training exposure and unit mapping. There is no measured workflow lead.",size=10.6)
band(666,"The next purchase decision needs evidence","Six public organizations have relevant activities. None has expressed purchase interest here. Only an authorized timed evaluation could establish net labor savings and integration burden.")
start(12,"Engineering and verification","Replay before interpreting","The sole investigator compared two implementations. A second code path can detect arithmetic errors while retaining the same scientific assumptions and source artifacts.","Sources  /  benchmarks/phase_3, scripts/phase_3 and INDEPENDENT_VERIFICATION.md")
title(180,"Local checks on the locked source")
table(200,[215,292],["Check","Result"],[
["Archived build and science replay","65 tests and 44 scientific digests matched"],
["Clean Phase 3 archive, offline cache","64 tests, strict Clippy and exact demo output"],
["Group graph and conditional forecasts","1,295 components, zero difference vs prior GP trace"],
["Decision and composition reconstruction","3,318 choices and 40 mixture arms checked"],
["Printed measurements, alternate extraction","64 daptomycin and 298 meropenem values matched"],
["Commercial equations","28 scenarios independently recounted"]],26)
title(421,"Performance on one shared Linux host")
para(448,"Ranking workflow at 1, 2 and 6 threads took 2.97, 2.73 and 2.40 seconds with identical panel digests. The separate forest replay took 31.61 seconds and about 567 MiB peak RSS. Fifty CLI launches with file synchronization took 47.6 seconds total. Hardware and storage load affect these observations.",size=10.5)
rect(44,540,507,97,cloud)
for i,t in enumerate(["bash scripts/phase_3/check.sh","bash scripts/phase_3/baseline.sh","bash scripts/phase_3/replay.sh",".venv/bin/python scripts/phase_3/verify.py"]):
    text(58,560+20*i,t,9.6,"M")
band(666,"Reproduction boundary","The product demo requires only Rust. Scientific replay also needs authorized source snapshots, Poppler and the reference environment. Read REPRODUCING.md before running. Do not rewrite prior benchmarks.")
start(13,"Decision and primary references","What would justify a pilot?","First test whether auditable review saves enough staff time to matter. Keep prospective prediction and autonomous decisions behind their own evidence gates.","Local artifacts  /  PHASE_3_FINAL_REPORT.md, PHASE_4_ROADMAP.md and the 10-part learning guide")
title(179,"A bounded next study")
para(204,"Require authority and a named custodian. Enroll consecutive campaigns, lock the analyst's inputs, agree useful widths, preserve excluded cases and time every correction. Compare with the incumbent worksheet at equal evidence cost. Stop for any prohibited recommendation or privacy failure.")
para(292,"At historical paired variance, detecting a 0.02 log improvement needs roughly 120 independent groups. A one-point hit gain could require 670. These are planning approximations, not enrollment targets for a customer time study.")
title(379,"Selected sources and provenance")
links=[
("Krasnov et al.  /  BigSolDB v2.2","https://zenodo.org/records/22648301"),
("Malikov et al.  /  MixtureSolDB","https://zenodo.org/records/18660057"),
("NIST  /  ThermoML archive","https://doi.org/10.18434/mds2-2422"),
("Wen et al.  /  Daptomycin","https://doi.org/10.3390/pharmaceutics18060657"),
("Ren et al.  /  Meropenem","https://doi.org/10.3390/molecules31111855"),
("FastSolv  /  public comparison","https://doi.org/10.1038/s41467-025-62717-7"),
("DWSIM  /  screening","https://dwsim.org/help/main/63-results.html"),
("HSPiP  /  pricing","https://hansen-solubility.com/buy-HSPiP-software.php"),
("Ardena  /  screening services","https://ardena.com/services/solid-state/solid-state-research-quote/")]
for i,(name,url) in enumerate(links):
    y=410+25*i
    text(44,y,name,9,"B");text(230,y,url,8.6,"N",teal)
    c.linkURL(url,(230,H-y-3,545,H-y+10),relative=0,thickness=0)
    rule(44,y+8,551,y+8)
band(666,"Final recommendation   /   Measurement-analysis prototype","Preserve the tested CLI and teach the review workflow. Demand, external calibration, independent laboratory performance, commercial rights and economically viable deployment remain unresolved.")
c.save()
pdf=buffer.getvalue()
doc=PdfReader(io.BytesIO(pdf))
assert len(doc.pages)==13 and all(len(page.extract_text())>250 for page in doc.pages)
assert "187" in doc.pages[8].extract_text()
Path("output/pdf/SolventIQ-Phase-3.pdf").write_bytes(pdf)
print("13 selectable pages",len(pdf))
