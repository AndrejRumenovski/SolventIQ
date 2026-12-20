"""Separate external comparator. Never participates in fitting, model choice or split selection."""
import os,inspect
os.environ.update(OPENBLAS_NUM_THREADS='1',OMP_NUM_THREADS='2',MORDRED_NUM_PROC='5')
import csv,math,json,collections,statistics,importlib.util
from pathlib import Path
import torch
import numpy as np
from rdkit import Chem
from thermo.chemical import Chemical
from fastprop.descriptors import get_descriptors
from fastprop.defaults import ALL_2D
from fastprop.data import standard_scale,inverse_standard_scale
from functools import lru_cache
@lru_cache(None)
def correction(s,t):
 m=Chemical('InChI='+Chem.MolToInchi(Chem.MolFromSmiles(s)).split('=',1)[1],T=t)
 if m.phase!='l' or m.rho is None:raise ValueError('liquid density unavailable')
 return math.log10(m.rho/m.MW)
def main():
 d=Path('data/processed/phase_2/final')
 old=set()
 for r in csv.DictReader(open('data/raw/15094979/BigSolDBv2.0.csv')):
  old.add(r['SMILES_Solute'])
 prior={Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14] for s in old}
 initial=list(csv.DictReader(open('data/raw/phase_2/6984601/BigSolDB.csv')))
 first={Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14] for s in {r['SMILES']for r in initial}}
 articles={r['Source'].lower().strip() for r in initial};source={i:r['Source'].lower().strip() for i,r in enumerate(csv.DictReader(open('data/raw/22648301/BigSolDBv2.2.csv')),1)}
 predictions=collections.defaultdict(dict)
 for r in csv.DictReader(open(d/'blind.csv')):
  if r['cal']=='false' and r['model'] in ('extended','rf'):
   predictions[int(r['id'])][r['model']]=float(r['prediction'])
 data=[];excluded=collections.Counter()
 for i,r in enumerate(csv.DictReader(open('data/raw/22648301/BigSolDBv2.2.csv')),1):
  if i not in predictions: continue
  s,b,t=r['SMILES_Solute'],r['SMILES_Solvent'],float(r['Temperature_K'])
  if '.' in s or '.' in b or b=='O':excluded['domain']+=1;continue
  try:c=correction(b,t)
  except Exception:excluded['density']+=1;continue
  data.append((i,s,b,t,c,math.log10(float(r['Solubility(mole_fraction)']))))
 order=sorted({r[j] for r in data for j in [1,2]})
 print('descriptor inputs',len(data),len(order),excluded,flush=True)
 assert len(ALL_2D)==1613
 cache=Path("tmp/phase2/mordred.npz")
 if cache.exists() and list(np.load(cache)["names"])==order:desc=np.load(cache)["desc"]
 else:
  desc=get_descriptors(False,ALL_2D,[Chem.MolFromSmiles(s) for s in order]).to_numpy(dtype=np.float32)
  np.savez(cache,names=order,desc=desc)
 features=dict(zip(order,desc))
 spec=importlib.util.spec_from_file_location('external_model','tmp/phase2/source/fastsolv/fastsolv/fastsolv/_classes.py')
 mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
 all_p=[];diff=0
 for path in sorted(Path('data/raw/phase_2/13943074').glob('*.ckpt')):
  obj=torch.load(path,weights_only=True,map_location='cpu');w=obj['state_dict'];args=obj['hyper_parameters']
  model=mod._fastsolv(**{k:v for k,v in args.items() if k in inspect.signature(mod._fastsolv).parameters});model.load_state_dict(w,strict=True);model.eval()
  print(path.name,args['activation_fxn'],args['input_activation'],flush=True)
  pred=[]
  with torch.inference_mode():
   for j in range(0,len(data),256):
    batch=data[j:j+256]
    a,b=(torch.tensor(np.array([features[r[k]]for r in batch]))for k in [1,2])
    t=torch.tensor([[r[3]]for r in batch],dtype=torch.float32)
    p=model.predict_step(((a,b,t),))
    inp=torch.cat([standard_scale(z,w[k+'_means'],w[k+'_vars']) for k,z in zip(['solute','solvent','temperature'],(a,b,t))],dim=1)
    assert args['input_activation']=='clamp3'
    x=inp.clamp(-3,3)
    for k in (2,4,6):
     x=torch.nn.functional.linear(x,w[f'fnn.{k}.weight'],w[f'fnn.{k}.bias'])
     if k<6:x=getattr(torch.nn.functional,args["activation_fxn"].replace("leakyrelu","leaky_relu"))(x)
    out=inverse_standard_scale(x,w['target_means'],w['target_vars'])
    diff=max(diff,float((p-out).abs().max()));assert diff<1e-5
    pred.extend(p.flatten().tolist())
  all_p.append(pred)
 assert len(all_p)==4
 groups=collections.defaultdict(list);report={}
 blocks={s:Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14] for s in order}
 with open(d/'fastsolv.csv','w') as f:
  wr=csv.writer(f);wr.writerow(['id','legacy_block','truth','mapped_prediction'])
  for (i,s,b,t,c,y),p in zip(data,np.mean(all_p,axis=0)):
   legacy=blocks[s] in prior
   wr.writerow([i,legacy,y,p-c])
   for k in ['matched','in_v2' if legacy else 'absent_v2','possible_v1' if blocks[s] in first or source[i] in articles else 'outside_v1']:
    groups[k].append((blocks[s],abs(y-(p-c)),abs(y-predictions[i]['extended']),abs(y-predictions[i]['rf'])))
 for k,v in groups.items():
  report[k]=dict(n=len(v),blocks=len({r[0] for r in v}),fastsolv=statistics.fmean(r[1] for r in v),extended=statistics.fmean(r[2] for r in v),rf=statistics.fmean(r[3] for r in v))
 report.update(excluded=dict(excluded),max_reconstruction_error=diff)
 print(report)
 Path('benchmarks/phase_2/fastsolv.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
if __name__=='__main__':main()
