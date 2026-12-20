"""Independent validation only, no generated features used by Rust."""
import csv, json
from pathlib import Path
from collections import defaultdict, Counter
from rdkit import Chem, rdBase
from rdkit.Chem import Descriptors, rdMolDescriptors as desc, Crippen, Lipinski
out = Path(__file__).resolve().parent.parent
rows = list(csv.DictReader((out/'molecule_validation_results.csv').open()))
col = ['mw', 'heavy','hbd','hba','tpsa','logp','rotors','charge']
tol = [0.05,0,0,0,0.05,0.01,0,0]
summary = dict(rdkit=rdBase.rdkitVersion, strings=len(rows), tolerance=dict(zip(col,tol)))
metrics = defaultdict(list)
counter = Counter()
by_key = defaultdict(lambda: defaultdict(set))
domains = defaultdict(lambda:defaultdict(set))
with (out/'independent_reference.csv').open('w',newline='') as f:
    w=csv.writer(f)
    w.writerow(['raw','rdkit_iso','std_inchi','std_inchikey','rdkit_roundtrip_match','nonisomeric','unassigned_centers','fragments',*col,'tpsa_with_S_P'])
    for row in rows:
        s = row['input']
        raw = Chem.MolFromSmiles(s)
        ok = row['status']=='ok'
        counter['rust_ok'] += ok
        for tag in ['pure_solute_rows','pure_solvent_rows','mix_solute_rows','mix_solvent_occurrences']:
            if int(row[tag]):
                domains[tag]['strings'].add(s)
                if ok: domains[tag]['rust_ok'].add(s)
                else: counter['rejected_'+tag] += int(row[tag])
        if raw is None:
            counter['rdkit_reject']+=1
            w.writerow([s]+['']*16)
            continue
        iso=Chem.MolToSmiles(raw)
        noniso=Chem.MolToSmiles(raw,isomericSmiles=False)
        inchi=Chem.MolToInchi(raw)
        key=Chem.InchiToInchiKey(inchi) if inchi else ''
        centers=sum(1 for _,ch in Chem.FindMolChiralCenters(raw,includeUnassigned=True) if ch=='?')
        fragments=len(Chem.GetMolFrags(raw))
        counter['missing_inchi']+=not bool(key)
        counter['multiple_fragments']+=fragments>1
        counter['unassigned_centers_any']+=centers>0
        counter['multiple_CAS']+=int(row['cas'])>1
        counter['multiple_CID']+=int(row['cid'])>1
        for tag in domains:
            if int(row[tag]):
                domains[tag]['rdkit_iso'].add(iso)
                if key: domains[tag]['std_keys'].add(key)
                if fragments>1:domains[tag]['multi'].add(s)
                if centers:domains[tag]['unknown_stereo'].add(s)
        by_key['isomeric'][iso].add(s)
        by_key['nonisomeric'][noniso].add(iso)
        if key: by_key['inchikey'][key].add(iso)
        vals=[Descriptors.MolWt(raw),raw.GetNumHeavyAtoms(),Lipinski.NumHDonors(raw),Lipinski.NumHAcceptors(raw),desc.CalcTPSA(raw),Crippen.MolLogP(raw),Lipinski.NumRotatableBonds(raw),Chem.GetFormalCharge(raw)]
        rt=''
        if ok:
            reparse=Chem.MolFromSmiles(row['candidate'])
            rt=(reparse is not None and Chem.MolToSmiles(reparse)==iso)
            counter['roundtrip_mismatch']+=not rt
            counter['fingerprint_changed']+=row['roundtrip_fp']!='true'
            by_key['rust_candidate'][row['candidate']].add(iso)
            metrics['tpsa_with_S_P'].append(abs(float(row['tpsa'])-desc.CalcTPSA(raw,includeSandP=True)))
            for field,expected in zip(col,vals):metrics[field].append(abs(float(row[field])-expected))
        else: counter['rdkit_ok_rust_reject']+=1
        w.writerow([s,iso,inchi,key,rt,noniso,centers,fragments,*vals,desc.CalcTPSA(raw,includeSandP=True)])
summary.update(counter)
summary['domains']={k:{j:len(d) for j,d in v.items()} for k,v in domains.items()}
summary['tolerance']['tpsa_with_S_P']=0.05
summary['descriptor_errors']={c:dict(count=len(v),mae=sum(v)/len(v),max=max(v),outside=sum(a>summary['tolerance'][c] for a in v)) for c,v in metrics.items()}
summary['ambiguous_groups']={c:sum(len(x)>1 for x in v.values()) for c,v in by_key.items()}
with (out/'identity_review_queue.csv').open('w',newline='') as f:
    w=csv.writer(f)
    w.writerow(['kind','key','member'])
    for k,v in by_key.items():
        for key,ss in sorted(v.items()):
            if len(ss)>1:
                for s in sorted(ss):w.writerow([k,key,s])
(out/'validation_summary.json').write_text(json.dumps(summary,indent=2)+'\n')

# Independent challenge to P1 and P2 raw-string partitions. Optional P1 artifact.
import hashlib
lookup = {r['raw']:r for r in csv.DictReader((out/'independent_reference.csv').open())}
sets = defaultdict(lambda: defaultdict(lambda: defaultdict(set)))
def observe(run, split, s):
    for key in ['rdkit_iso','std_inchikey','nonisomeric']:
        v = lookup[s][key]
        if v: sets[run][key][split].add(v)
def partition(s):
    i = int.from_bytes(hashlib.sha256(s.encode()).digest()[:8],'big')%5
    return ('test','calibration','train','train','train')[i]
for row in rows:
    for col,name in [('pure_solute_rows','P2_solute'),('pure_solvent_rows','P2_solvent')]:
        if int(row[col]): observe(name,partition(row['input']),row['input'])
path = out.parents[1]/'experiments/transfer/predictions.csv'
if path.exists():
    counts=Counter()
    for row in csv.DictReader(path.open()):
        observe('P1_solute',row['partition'],row['solute'])
        if not lookup[row['solvent']]['std_inchikey']:counts[row['partition']]+=1
    summary['P1_solvent_unresolved']=dict(counts)
summary['test_overlap_by_identity']={run:{key:{split:len(v['test']&v[split]) for split in v if split!='test'} for key,v in keys.items()} for run,keys in sets.items()}
(out/'validation_summary.json').write_text(json.dumps(summary,indent=2)+'\n')
