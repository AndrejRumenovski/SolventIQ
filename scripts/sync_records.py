"""Administrative index of handoffs and source links. No scientific transformations."""
import json,csv,pathlib
path=pathlib.Path
tasks=json.loads(path('TASK_REGISTRY.json').read_text())
links=set()
def collect(n,obj):
 if isinstance(obj,str):
  if obj.strip().startswith(('http://','https://')):links.add((str(n),obj.strip()))
 elif isinstance(obj,list):
  for x in obj:collect(n,x)
 elif isinstance(obj,dict):
  for x in obj.values():collect(n,x)
for t in tasks:
 h=path(t['handoff'])
 if not h.exists():continue
 v=json.loads(h.read_text())
 t['status']=v['status']
 collect(t['id'],v['sources'])
for n,f in [('00','research/libraries/releases.csv'),('01','research/datasets/acquisition/dataset_catalog.csv')]:
 for row in csv.DictReader(open(f)):collect(n,row)
for url in ['https://zenodo.org/records/'+v for v in ('22648301','18660057','5970538','15094979')]+['https://github.com/levakrasnovs/SoluBench/tree/4ea06a4ef87859c52117cc4afee382402e82584c','https://doi.org/10.1021/acs.jcim.6c00677','https://doi.org/10.1038/s41597-025-05559-8','https://doi.org/10.1038/s41597-026-07047-z','https://doi.org/10.1021/jacs.2c01768']:collect('00',url)
path('TASK_REGISTRY.json').write_text(json.dumps(tasks,indent=2)+'\n')
with open('SOURCE_REGISTRY.csv','w',newline='') as f:
 w=csv.writer(f,lineterminator='\n')
 w.writerow(['agent','url'])
 w.writerows(sorted(links))
