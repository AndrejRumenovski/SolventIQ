"""External RDKit reference only. Historic v1 exposure check."""
import csv
from rdkit import Chem
with open('data/raw/phase_2/6984601/BigSolDB.csv') as src, open('data/processed/phase_4e/v1keys.txt','w') as dst:
    for s in sorted(set(r['SMILES'] for r in csv.DictReader(src))):
        print(Chem.MolToInchiKey(Chem.MolFromSmiles(s))[:14], file=dst)
