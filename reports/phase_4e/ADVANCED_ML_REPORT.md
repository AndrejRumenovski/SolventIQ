# Learning common and relative errors

The dominant shared shift motivates two interventions. One introduces measured solid properties. The other teaches solvent contrasts while preserving the shared prediction. Existing forest, kernel, message-passing and boosted controls remain in the [prior inventory](../phase_4bcd/MODEL_CAPABILITY_MATRIX.csv). No evidence justified a larger transformer search on 472 training components or an unverified new framework. The small network uses explicit Rust derivatives, seeded shuffling and Rayon over independent fits.

## Run contract

[Source](../../experiments/phase_4e/src/net.rs) and [full development grid](../../benchmarks/phase_4e/dev.csv). Fit only on folds 3–4. Standardize training features, cap standardized magnitudes at 6. One hidden layer of 32 tanh units, linear scalar readout, 609 parameters for 17 inputs or 1,921 for 58. Fixed seeds 192, 7391 and 981. Twenty epochs, 24 intact panels per update, clipped gradient components ±1, Adam moments .9/.999 and linearly decaying .003 initial step. No label-derived augmentation. Equal passes within a population. MSE, absolute and Huber gradients, transition .45, inverse square root component frequency weighting, panel-centered squared penalty and logistic order penalty tested. Average three predictions. The centered penalty adds 3 times the within-panel deviation of each error. Ranking ignores pairs within .10 log during training.

| Arm | Development MAE | Historical MAE | Raw historical invalid |
|---|---:|---:|---:|
| Simple MSE | .70977 | .75251 | 0 |
| Interactions MSE | .75001 | — | — |
| Huber | .74049 | — | — |
| Absolute | .72426 | — | — |
| Balanced | .73026 | — | — |
| Contrast | .72037 | .72866 | 2 |
| Ranking | .74228 | .75274 | 8 |

Development uses 23,598 rows in 240 components. The simple winner was committed at 065cf9e before the final refit on 76,337 rows in 712 groups. Historical extended forest .72496 remains stronger. Winner minus forest +.02756 [−.00895,+.06566]. The development curve for seed 192 ends at .5882 running training and .7236 development. A gap is compatible with shift and overfitting. The reported ensemble uses fixed epoch 20. Each development fit and unsuccessful attempt remains available. An interaction-rich architecture alone did worse. Training a contrast objective helps ordering much more than the absolute level.

See [training](../../benchmarks/phase_4e/training.log), [refit](../../benchmarks/phase_4e/refit.log) and [binary](../../benchmarks/phase_4e/mixture.log) for counts, bytes, timings, layer sizes, batch sizes, reload and digests. Peak RSS is per concurrent stage. Log scores use dimensionless mole fraction unless expressly relabeled. Keep unbounded raw failures and historical upper cap −1e−10 only for scoring. Refuse invalid predictions for physical use. No production neural entrant. Additional architecture tuning on fold 0 is prohibited.
