# Conditioning on the same observations

Rebuilt the residual panel in Rust from the historical blind blend, archived row identifiers and ordered reference prefix. Group on solute, source, form label and temperature. Verify three queries and exact original Gaussian prediction before adding alternatives. The Gaussian covariance combines a shared .42 term, scaled radial .19 term and .09 Tanimoto. Assumed variance .0324 is an algorithm setting. The sharpened local estimate weights residuals by the eighth power of the nonshared kernel. Half averages the two raw log predictions before the original upper cap. [All 126 summaries](../../benchmarks/phase_4bcd/conditional.csv) include raw invalid counts, RMSE, worst group, regret, top two and simultaneous widths.

| Fixed references | Gaussian MAE | Nearest MAE | Half MAE | Half first hit |
|---:|---:|---:|---:|---:|
|0|.5803|.5803|.5803|54.65%|
|1|.3169|.3360|.3217|55.81%|
|2|.2632|.2340|.2343|66.28%|
|3|.2356|.2159|.2094|70.93%|
|5|.2189|.2037|.1920|72.09%|
|10|.2180|.2057|.1906|72.87%|

At ten the paired row MAE change against nearest was −.01508 [−.02876, −.00240] and against Gaussian −.02744 [−.03991, −.01591]. The sample is 258 panels from 33 components. At five vs nearest −.01166 [−.02394, −.00051]. At two the difference is essentially zero. Neither a postulated site effect nor stackable gains are established.

Broad one-reference has 2,367 panels from 203 groups. Gaussian .450895, half .457385, offset and nearest .475400. Half is worse by .00649 [.00127, .01148] vs Gaussian. No single universal champion, no customer-specific evidence, no production promotion. Differences are clustered, descriptive and unadjusted for the family of comparisons.
