"""Independent timing gate. Supply two CSV logs produced by pairs.sh."""
from statistics import median
from pathlib import Path
import csv,sys
def parse(path):
 with Path(path).open() as f: data=list(csv.DictReader(f))
 return [x for x in data if x['rows']=='20000' and x['arm']=='new' and int(x['repeat'])>0]
ref,new=map(parse,sys.argv[1:])
assert min(len(ref),len(new))>=7
assert len({x['sha256'] for x in ref+new})==1
passed=True
for k in ['wall_ns','peak_kib','export_us']:
 a,b=[median(float(x[k]) for x in v) for v in [ref,new]]
 print(k,a,b,b/a)
 if k!='export_us' and b>1.15*a:passed=False
if not passed:raise SystemExit('Repeat and investigate on the same idle host')
