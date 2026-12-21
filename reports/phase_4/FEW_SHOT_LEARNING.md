# Equal-information replay
Re-score only the three hidden queries on 258 panels from 33 connected components supporting all six budgets. All methods have the same measured prefix and query IDs within each budget. No retraining. Prior molecular predictions, reference policy and dataset exclusions remain shared. Customer adaptation and matched physical residuals lack site metadata and thermodynamic inputs.

|References|Gaussian MAE|Nearest correction MAE|Offset MAE|Gaussian hit|
|---:|---:|---:|---:|---:|
|0|.5803|.5803|.5803|54.65%|
|1|.3169|.3360|.3360|56.20%|
|2|.2632|.2340|.3391|62.40%|
|3|.2356|.2159|.3252|66.67%|
|5|.2189|.2037|.3265|66.67%|
|10|.2180|.2057|.3406|67.83%|

At five, weighted .2921, affine .3026. Nearest is a necessary simple control for a future prospective study. Its five-reference 70.93% hit is descriptive and gives no license to choose it using test data. See conditioning.csv for 30 arms and regret. The original broad one-reference result remains .450895, missing .40. No app weights.
