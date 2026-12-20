"""Optional independent reference. No Python dependency in the Rust pipeline."""
from pathlib import Path
from hashlib import sha256
import numpy as np
import scipy
from scipy.sparse import hstack, csr_matrix
from scipy.linalg import solve
import pandas as pd
import sklearn
from sklearn.feature_extraction.text import CountVectorizer
from sklearn.preprocessing import normalize

base = Path("experiments/pure_solvents")
print("numpy", np.__version__, "scipy", scipy.__version__, "pandas", pd.__version__, "sklearn", sklearn.__version__)
data = pd.read_csv("data/raw/22648301/BigSolDBv2.2.csv", keep_default_na=False, low_memory=False)
ref = pd.read_csv(base / "predictions.csv")
y = np.log10(data["Solubility(mole_fraction)"].to_numpy())
assert np.all(np.isfinite(y) & (y < 0)) and (data.Temperature_K > 0).all()
for axis, group in [("solute",data.SMILES_Solute),("publication",data.Source.str.strip().str.lower())]:
    part = group.map(lambda s: int(sha256(s.encode()).hexdigest()[:16],16)%5)
    train = (part >= 2).to_numpy()
    test = (part == 0).to_numpy()
    seen = ref[ref.axis == axis]
    np.testing.assert_array_equal(seen.data_ordinal, np.flatnonzero(test)+1)
    by_solv = pd.Series(y[train]).groupby(data.SMILES_Solvent.to_numpy()[train]).median()
    baseline = data.SMILES_Solvent[test].map(by_solv).fillna(np.median(y[train]))
    np.testing.assert_allclose(seen.solvent, baseline, atol=1e-12,rtol=0)
    np.testing.assert_allclose(seen["global"], np.median(y[train]), atol=1e-12,rtol=0)
    blocks = [csr_matrix(np.ones((len(data), 1)))]
    for col in [data.SMILES_Solute,data.SMILES_Solvent]:
        vector = CountVectorizer(analyzer="char",lowercase=False,ngram_range=(1,3),min_df=3,dtype=np.float64)
        vector.fit(col[train].unique())
        keys,idx = np.unique(col,return_inverse=True)
        blocks.append(normalize(vector.transform(keys))[idx])
    blocks.append(csr_matrix((data.Temperature_K.to_numpy()[:,None]-298.15)/25))
    x = hstack(blocks, format="csr")
    gram = (x[train].T @ x[train]).toarray()
    gram[1:,1:] += np.eye(x.shape[1]-1)
    coef = solve(gram,x[train].T@y[train],assume_a="pos")
    error = np.abs(x[test] @ coef - seen.ridge_T.to_numpy())
    print(axis, "n", test.sum(), "max absolute Rust ridge prediction discrepancy", error.max(), "MAE", np.mean(np.abs(x[test] @ coef-y[test])))
    assert error.max() < 1e-8
