# 3 • Updating a prediction from a real assay

Imagine that our baseline systematically underestimates a new solute. A reference is a solvent we measure before asking about the remaining candidates. The difference between observed and predicted log concentration is the residual.

If a reading is −2.0 and the prior was −2.4, add .4 to every estimate for a simple offset. That multiplies mole fraction by about 2.51. A Gaussian update gives each solvent a different correction. For covariance .5, prior variance .7 and assumed noise .0324, the change is .4 × .5/.7324 ≈ .273. Similar solvents share more information. This assumption is a hypothesis, not measured chemistry.

Rust stores a square matrix of co-movement, a vector of baseline estimates and only the revealed residuals. It chooses an eligible column whose observation should reduce uncertainty across hidden queries. Subtracting a scaled outer product updates the covariance. The previous independent batch calculation solves all references at once. The new three-query trace matches the earlier solver path exactly.

At one reference error falls to .451 and the average offset gives .475. Only part of the gain comes from the sophisticated algorithm. At five references nearest correction is competitive. A published panel is not a customer identity.

**Prompt improvement.** Require the same disclosed row IDs across methods, an untuned offset and a full common-cohort curve in addition to available-case results.
