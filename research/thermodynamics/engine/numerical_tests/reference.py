"""External published-method reproduction only. Does not read Rust predictions."""
import csv,math
from pathlib import Path
from chemicals.solubility import solubility_eutectic
from scipy.constants import R, calorie
from scipy.optimize import brentq
from thermo.nrtl import NRTL_gammas
b12,b21=-121.2691*calorie/R,1337.8574*calorie/R
def gammas(t,x):
    return NRTL_gammas([x,1.-x],[[0,b12/t],[b21/t,0]],[[0.,.2974],[.2974,0.]])
print(R,b12,b21,gammas(343.15,.252))
with Path(__file__).with_name("independent.csv").open("w") as f:
    w=csv.writer(f,lineterminator="\n")
    w.writerow(["method","T_K","Tm_K","H_J_mol","dCp_J_mol_K","gamma_fixed","x"])
    w.writerow(["fixed",260.,278.68,9952.,0.,3.0176,solubility_eutectic(260.,278.68,9952.,0.,0.,3.0176)])
    for t in (240.,280.,300.,340.,380.,399.999):
        for cp in (-25.,0.,50.):
            ideal=solubility_eutectic(t,400.,23000.,100.+cp,100.,1.)
            w.writerow(["ideal",t,400.,23000.,cp,1.,ideal])
            # Purely numerical model-composition test. Synthetic fusion parameters.
            root=brentq(lambda lx:lx+math.log(gammas(t,math.exp(lx))[0])-math.log(ideal),-100.,0.,xtol=1e-14)
            w.writerow(["nrtl",t,400.,23000.,cp,"",math.exp(root)])
