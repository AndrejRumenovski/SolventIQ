# 4B • Why one assay can change a decision

## 1–3 • Problem, representation and algorithm

A scientist needs to know which solvent deserves a measurement. Dissolution depends on the free-energy cost of leaving a solid and the benefit of entering the liquid. A representation of a molecule alone misses form and solvent effects. Record the solute and solvent separately, alongside source, phase, temperature, batch and measurement basis. Keep the original text, normalized fields and hashes. A publication connected to another through a common solute can share systematic error.

```
original assay → normalize and check → one admissible log10 x
          DOI ──────┐
                    ├→ linked group → exactly one fold
     solute block ──┘
graph counts + temperature + solvent → fitted baseline
                 measured residuals → local and Gaussian updates
```

A random forest splits rows into regions of similar target values. Each tree sees a resample. Averaging stabilizes the output but correlated trees can share the same chemical blind spot. An ablation gives each representation the same split budget to see which information changes error. Training on a larger chemical set is a separate experiment.

## 4–6 • Mathematics, choice and assumptions

Mole fraction is dimensionless. With x=.01, y=log10 x=−2. Predicting −1.7 gives a .3 log error, or a factor of 10^.3 ≈ 2. A mean log error is not a percentage. To adjust a blind estimate, first compute residuals at observed solvents. Nearest adds the residual from the most similar reference. A Gaussian correction solves (K + σ²I)w = residuals and adds the query covariance dotted with w. Similar solvents share information. This presumes the noise and similarity structure are useful, which must be tested.

Suppose the blind estimate is −2.30. Nearest adds .60 and Gaussian adds .20. The equal blend is −1.90. Against truth −2.00 the errors are .30, .10 and .10. Change the truth to −1.70 and nearest wins. Averages can help typical error while losing a close ranking. A single offset preserves ordering unless clipping creates ties.

## 7–9 • Failure modes, architecture and hardware

A plausible smooth profile can cross x=1 or span a liquid split. A natural cubic spline enforces continuous derivatives and zero end curvature, without imposing phase stability. For measured log endpoints −3 and −1 the linear midpoint is −2. If measured midpoint is −1.6, the excess is .4. The simple correction A z(1−z) needs A=1.6. It preserves both endpoints and is symmetric under solvent exchange. Using that midpoint to grade the fitted curve would leak the target.

Rust separates experiments/phase_4bcd from crates/review. Trial JSON contains research weights. The desktop loads a known curve identifier and checked project data. Small covariance solves are cheap on CPU. A GPU cannot supply missing phases, resolve structures or create independent observations.

## 10–12 • Tests, interpretation and directing the work

Reverse molecular branch spelling and compare graph counts. Change selected stereochemistry and confirm identity records remain distinct. Compare reference descriptors. Hold out connected components. Check reloaded inference and calibration separately. At ten references the half blend improved MAE by .01508 over nearest across 258 panels, with only 33 groups for resampling. Its first-choice interval includes no change. The strongest single-reference method was Gaussian. A large simultaneous interval can cover nearly everything and be useless for choosing solvents.

**Try this prompt**

> Freeze chemically and publication-linked groups. Compare nearest, Gaussian and a prespecified half blend on identical ordered references. Save every prediction, failure and fold. Bootstrap paired differences by component for MAE, top-one, top-two and regret. Show where the error winner loses a decision. Keep the final test sealed.

[Methods and scorecard](../../reports/phase_4bcd/SCIENTIFIC_ACCEPTANCE_MATRIX.csv) · [Next lesson](../phase_4c/LEARNING_GUIDE.md)
