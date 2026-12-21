"""Independent synthetic worksheet control and desktop benchmark driver. No real records."""
import csv,sys,json,os,subprocess,time,statistics,tempfile,shutil
from pathlib import Path
import xlsxwriter,openpyxl
D=Path('workbench/example')
csvfile=D/'measurements.csv'
config=D/'config.json'
rows=list(csv.reader(csvfile.open()))
solvents=json.load(config.open())['candidates']
def make(dst,only=False):
    book=xlsxwriter.Workbook(dst,{'strings_to_formulas':False,'strings_to_urls':False})
    s=book.add_worksheet('Assays')
    head=book.add_format({'bold':True,'bg_color':'#164057','font_color':'white'})
    def numbers(row):
        return [float(v) if i in (7,9,14) else v for i,v in enumerate(row)]
    s.write_row(0,0,rows[0],head)
    for i,row in enumerate(rows[1:],1):s.write_row(i,0,numbers(row))
    if only:
        book.close()
        return
    t=book.add_worksheet('Review')
    for sheet in [s,t]:
        sheet.freeze_panes(1,1)
        sheet.set_column(0,23,16)
    s.set_column(1,1,24)
    s.write_row(0,18,['Solvent MW','K','x','Duplicate','Conflict'],head)
    for j in range(2,len(rows)+1):
        for i,formula in enumerate([f'=VLOOKUP(C{j},Review!A$2:B$10,2,0)',f'=IF(I{j}="K",H{j},IF(I{j}="degC",H{j}+273.15,NA()))',f'=IF(K{j}="x",J{j},IF(K{j}="g/kg_solvent",J{j}*S{j}/(151160+J{j}*S{j}),NA()))',f'=COUNTIFS(C$2:C$23,C{j},T$2:T$23,T{j})>1',f'=COUNTIFS(C$2:C$23,C{j},T$2:T$23,T{j},U$2:U$23,"<>"&U{j})>0']):
            s.write_formula(j-1,18+i,formula)
    t.write_row(0,0,['Solvent','MW','Permission','Cold x','Hot x','Recovery','Gross kg/kg','Endpoint gap','Conflict','Basis'],head)
    chart=book.add_chart({'type':'scatter','subtype':'straight_with_markers'})
    for j,v in enumerate(solvents,2):
        sid=v['id']
        perm='excluded' if not v['allowed'] else 'unresolved' if not v['evidence'] else 'review'
        t.write_row(j-1,0,[sid,v['g_mol'],perm])
        data=sorted((float(r[7])+(273.15 if r[8]=='degC' else 0),i) for i,r in enumerate(rows[1:],2) if r[2]==sid)
        by=dict(data)
        t.write(j-1,7,' '.join(str(k) for k in (280,320) if k not in by) if perm=='review' else 'hold')
        t.write_formula(j-1,8,f'=COUNTIFS(Assays!C2:C23,A{j},Assays!W2:W23,TRUE)>0')
        if not by or perm!='review':continue
        for c,k in [(3,280),(4,320)]:
            if k in by:expr=f'Assays!U{by[k]}'
            elif min(by)<k<max(by):
                lo=by[max(x for x in by if x<k)];hi=by[min(x for x in by if x>k)]
                expr=f'Assays!U{lo}*(Assays!U{hi}/Assays!U{lo})^(({k}-Assays!T{lo})/(Assays!T{hi}-Assays!T{lo}))'
                t.write(j-1,9,'Interpolated')
            else:continue
            t.write_formula(j-1,c,f'=IF(I{j},"",{expr})')
        t.write_formula(j-1,5,f'=IF(COUNT(D{j}:E{j})=2,MAX(0,1-D{j}*(1-E{j})/(E{j}*(1-D{j}))),"")')
        t.write_formula(j-1,6,f'=IF(AND(ISNUMBER(F{j}),F{j}>0),B{j}*(1-E{j})/(151.16*E{j}*F{j}),"")')
        if len(by)>1:
            col=24+2*j
            for k,i in enumerate(by.values(),1):
                s.write_formula(k,col,f'=T{i}')
                s.write_formula(k,col+1,f'=U{i}')
            chart.add_series({'name':sid,'categories':['Assays',1,col,len(by),col],'values':['Assays',1,col+1,len(by),col+1]})
    chart.set_title({'name':'Simulated inputs • temperature (K) vs mole fraction'})
    t.insert_chart('A15',chart)
    t.write('A12','Simulated only | 280 / 320 K | saturated charge | equilibrium only | exclusions and solid evidence require manual review')
    book.close()
    # Formula caches are discarded below for a fresh calculation.
    import zipfile
    with zipfile.ZipFile(dst) as src: files={k:src.read(k) for k in src.namelist()}
    with zipfile.ZipFile(dst,"w",zipfile.ZIP_DEFLATED) as dest:
        for k,v in files.items():dest.writestr(k,v.replace(b"</f><v>0</v>",b"</f>") if k.startswith("xl/worksheets/") else v)
def run(out):
    root=Path(tempfile.mkdtemp());print('Local benchmark',root)
    b=os.environ['B'];calc=os.environ.get('CALC','soffice')
    start=time.perf_counter()
    make(root/'screen.xlsx')
    setup=time.perf_counter()-start
    make(root/'source.xlsx',True)
    with (root/'legacy.csv').open('w') as f:csv.writer(f).writerows(r[:12] for r in rows)
    times=[]
    for method in ['workbench','legacy','calc']:
        elapsed=[]
        for run in range(6):
            d=root/(method+str(run));d.mkdir()
            cmd={'workbench':[b,'benchmark',csvfile,d],'legacy':['target/p3/release/solventiq-review',config,root/'legacy.csv',d/'legacy.json'],'calc':[calc,'--headless','--convert-to','xlsx','--outdir',d,root/'screen.xlsx']}[method]
            t=time.perf_counter()
            subprocess.run(cmd,check=True,stdout=subprocess.PIPE,timeout=45)
            elapsed.append(1000*(time.perf_counter()-t))
        times.append([method,round(elapsed[0],3),round(statistics.median(elapsed[1:]),3),round(min(elapsed[1:]),3),round(max(elapsed[1:]),3),round(setup*1000,3) if method=='calc' else 'NA','unobserved'])
    a=json.load(next((root/'workbench5').glob('*.json')).open())['analysis']
    legacy=json.load((root/'legacy5/legacy.json').open())
    assert legacy['candidates']==a['core']['candidates']
    def check_xlsx(path,valid):
        d=root/path.stem;d.mkdir()
        r=subprocess.run([b,'benchmark',path,d],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        assert (r.returncode==0)==valid,r.stderr
        if valid:assert json.load(next(d.glob('*.json')).open())['analysis']['core']['candidates']==legacy['candidates']
    check_xlsx(root/'source.xlsx',True)
    check_xlsx(root/'screen.xlsx',False)
    book=openpyxl.load_workbook(root/'calc5/screen.xlsx',data_only=True)
    t=book['Review'];s=book['Assays']
    assert t['I8'].value and s['V12'].value and not s['W12'].value
    assert all(abs(s['U'+str(i)].value-r['x'])<1e-12 for i,r in enumerate(a['rows'],2))
    for j,v in enumerate(legacy['candidates'],2):
        if 'equilibrium' in v:
            assert abs(t[f'F{j}'].value-v['equilibrium']['recovery'])<1e-12
            assert abs(t[f'G{j}'].value-v['equilibrium']['gross_kg_kg'])<1e-11
        else:assert t[f'F{j}'].value in (None,'')
    assert len(book['Review']._charts)==1
    with (out/'workflow.csv').open('w') as f:
        writer=csv.writer(f);writer.writerow(['arm','first_ms','median_5_ms','min_ms','max_ms','sheet_generation_ms','human_effort']);writer.writerows(times)
    shutil.copy(root/'calc5/screen.xlsx',out/'worksheet.xlsx')
if __name__=='__main__':run(Path(sys.argv[1]))

