# Where FastSolv leads

[Burns and Attia](https://www.nature.com/articles/s41467-025-62717-7) compare learned and descriptor representations. The [public inference source](https://github.com/JacksonBurns/fastsolv/blob/821cdda8ba5398ecb7a75104baac33195de1b413/fastsolv/fastsolv/_classes.py) uses a much richer descriptor vocabulary than the 17-input model. The published training includes temperature gradient regularization and prior BigSolDB chemistry. The [four checkpoints](https://zenodo.org/records/13943074) were rerun on CPU with strict parameter loading, cached 1,613-descriptor inputs, original prediction routine and tensor reconstruction. All original predictions and paired tables matched. [Environment caveats](../../research/phase_2/competition.md) include library versions and density sources. This verifies the frozen checkpoint comparison. It cannot replicate every condition in the paper.

The common input is the compound pair and kelvin. Reverse the historical approximation S ≈ xρ/M with consistent numerical units. No target-dependent correction. Of 24,129 rows, 3,026 water or disconnected inputs and 66 lacking usable liquid density do not enter this comparison. Eight mapped values in the full set are nonphysical and remain counted in the historical error. The alternative x/(1+x) mapping gives .42185 versus .41783. It does not explain the large full gap.

| Population | Groups | FastSolv | Extended | Locked plain |
|---|---:|---:|---:|---:|
| 21,037 compatible | 217 | .41783 | .69780 | .74018 |
| 10,111 outside v1 | 115 | .64718 | .68611 | .74542 |

Flag any solute connectivity or DOI in [v1](https://zenodo.org/records/6984601). The 10,926 flagged cases have FastSolv .2056. The smaller gap outside the screen is consistent with exposure or a different case mix. Neither can be isolated causally. On 1,814 complete triplets FastSolv hits .7370 versus extended .5551. On 861 outside v1 it hits .6039 versus rank .6179 with a paired interval spanning zero. [Pooled, macro, worst, RMSE, ranking and intervals](../../benchmarks/phase_4e/external.csv).

Apply the identical Gaussian update to each prior on complete four-row panels. With one reference FastSolv-based estimates achieve .23121 versus .34831 for contrast over 1,769 panels. On 831 outside v1, 88 components, contrast .30258 versus .31712, difference −.01454 [−.04920,+.01769]. This tests an imposed common adapter. It implies no native FastSolv conditioning API. [Full paired results](../../benchmarks/phase_4e/conditioned.csv). No competitive victory on new chemistry.

## Additional ambient diagnostic

[SolProp_ML](https://github.com/fhvermei/SolProp_ML) public conda 1.2 py_1 and chemprop_solvation 0.0.3 py_0 contain eggs labeled 1.1 and 0.0.2. Use distribution hashes. Original full 10 Gsolv plus 30 Saq weights verified key for key. Repeated invocation matched all 1,802 rows, and the free-energy transfer identity was checked using the package constants. [Timing](../../benchmarks/phase_4e/solprop.log). No supplied measurements, Hsolv or temperature correction. The package uses 298 K for the ambient approximation applied to 298.15 K, and defines litres of solution.

[BigSolDB 2.2](https://zenodo.org/records/22648301) uses a solvent-volume convention. Use 1000ρx/[(1−x)M] with ρ in g/cm³ and M in g/mol for the three x predictors. Read the published log molar target. A strict single density per named solvent at this T retains only [47 rows](../../benchmarks/phase_4e/ambient_single.csv). After observing that restriction, keep a separate median-of-reports sensitivity. Skip 510 missing density matches and three missing molar entries. Recalculated source targets differ at most .000376 log. This checks the column reconstruction only.

[1,289 paired rows, 167 groups](../../benchmarks/phase_4e/ambient.csv) give .4260 FastSolv mapped, .7073 extended, .7716 plain and 1.3455 SolProp. Extended minus SolProp −.6382 [−.8964,−.4043]. Outside v1 only 147 rows and 18 groups remain. The screen addresses FastSolv history only. Exact solution density at saturation, temperature equivalence and SolProp training history remain unresolved. This is a diagnostic with approximate units. Do not infer a commercial win.
