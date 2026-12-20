"""Independent geometry reference only. Generates no SolventIQ features and uses no response values."""
import csv, json, multiprocessing, os
from rdkit import Chem, rdBase
from rdkit.Chem import AllChem as ac
def one(row):
    raw=row["raw"]
    if not row["std_inchikey"] or "." in raw or row["unassigned_centers"]!="0": return [raw,"identity",[]]
    try:
        m=Chem.AddHs(Chem.MolFromSmiles(raw))
        if any(x.specified==Chem.StereoSpecified.Unspecified for x in Chem.FindPotentialStereo(m)):return [raw,"stereo",[]]
        if not ac.MMFFHasAllMoleculeParams(m):return [raw,"parameters",[]]
        params=ac.ETKDGv3()
        params.randomSeed=7391
        params.numThreads=1
        params.pruneRmsThresh=.35
        params.enforceChirality=True
        ids=list(ac.EmbedMultipleConfs(m, numConfs=6, params=params))
        if not ids:return [raw,"embed",[]]
        results=ac.MMFFOptimizeMoleculeConfs(m,numThreads=1,maxIters=500,mmffVariant="MMFF94s")
        good=[(e,i) for (flag,e),i in zip(results,ids) if flag==0]
        if not good:return [raw,"convergence",[]]
        lo=min(good)[0]
        return [raw,"ok",[[e-lo,[[*list(m.GetConformer(i).GetAtomPosition(a.GetIdx())), Chem.GetPeriodicTable().GetRvdw(a.GetAtomicNum())] for a in m.GetAtoms()]] for e,i in sorted(good) if e-lo<=3]]
    except Exception as e:return [raw,type(e).__name__,[]]
if __name__=="__main__":
    print(rdBase.rdkitVersion)
    out="data/processed/phase_2"
    os.makedirs(out,exist_ok=True)
    with multiprocessing.Pool(6) as pool,open(out+"/geometry.jsonl","w") as f:
        for r in pool.imap(one,csv.DictReader(open("research/identity/independent_reference.csv"))): print(json.dumps(r,allow_nan=False),file=f,flush=True)
