"""Independent RDKit reference keys for one diagnostic. Not needed for Rust inference."""
import csv
from pathlib import Path
import rdkit
from rdkit import Chem
from rdkit.Chem.Scaffolds import MurckoScaffold
assert rdkit.__version__ == "2026.09.3"
with Path("data/raw/22648301/BigSolDBv2.2.csv").open(newline="") as src:
    keys = {row["SMILES_Solute"] for row in csv.DictReader(src)}
with Path("benchmarks/frozen_protocols/scaffolds.csv").open("w", newline="") as out:
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["solute", "scaffold", "canonical_isomeric"])
    for key in sorted(keys):
        mol = Chem.MolFromSmiles(key)
        if mol is None:
            writer.writerow([key, "", ""])
            continue
        scaffold = MurckoScaffold.MurckoScaffoldSmiles(mol=mol,includeChirality=False)
        writer.writerow([key, scaffold or "ACYCLIC", Chem.MolToSmiles(mol, isomericSmiles=True)])
