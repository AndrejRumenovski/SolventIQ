"""Paired development diagnostic only. Compare like rows while disclosing missing binary coefficients."""
import statistics as st,csv,json
d=list(csv.DictReader(open("benchmarks/phase_2/feos.csv")))
assert len(d)==104
print(json.dumps(dict(rows=len(d),systems=len({(r['solute_cas'],r['solvent_cas']) for r in d}),solutes=len({r['solute_cas'] for r in d}),with_k=sum(bool(r['published_k']) for r in d),metrics={k:st.mean(abs(float(r[k])-float(r['y'])) for r in d) for k in ['zero_k','ideal','residual','direct']}),indent=2))
