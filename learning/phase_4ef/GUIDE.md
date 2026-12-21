# Directing a scientific AI project • from an error to a release decision

Start by specifying the decision, what is observable at the moment of the decision, the quantity to predict, the unit of independence and the test that would overturn your idea. A request for the smallest possible MAE alone leaves the computer free to solve the wrong problem. The examples below use the [Phase 4EF evidence](../../reports/phase_4f/PHASE_4EF_FINAL_REPORT.md).

## 1. Use the error structure to choose the next experiment

A measurement has a material, form, solvent, temperature, method and source. A CSV can have three unit columns for one measurement. A ten-point temperature curve can have ten values but one common method error. Tie a document and its samples into the same component before splitting. Otherwise learning an author's offset can masquerade as molecular generalization.

    raw observations → identity and source links → whole components
                                                        ↓
    fit 3–4 → compare on 2 → lock → refit 2–4 → calibrate 1 → evaluate 0

The historical scores were already visible, so this is a rehearsal. Only a custodian withholding future labels can protect a prospective result. Replaying the 79 tests and the archived traces prevented a version mismatch from being mistaken for a new discovery. A hash can certify identical bytes even if those bytes encode an incorrect unit.

Take log errors .8, 1 and 1.2. Total squared error is 3.08. A common offset of 1 explains 3.00, leaving .08. Our real shared fraction was 70.13% on panels of at least three. It suggests learning a common shift separately. It does not prove that the missing cause is crystal energy. An unreported preparation difference could do the same thing.

**Prompt to reuse.** Before fitting anything, break squared error into within-panel and between-panel terms. Hold panels together, repeat with a larger minimum panel size and state which missing measurements would distinguish the possible causes.

## 2. Ask what a feature actually knows

Two molecules can share mass and polar surface area yet place their donor atoms differently. A graph stores atoms and bonds. A fingerprint records local neighborhoods. Tanimoto overlap for bit sets {1,2,4} and {2,4,7} is 2/4. Folding speeds comparison by merging bit positions. Here it also changed 70 top neighbors. Verify runtime and neighbor identity separately.

An interaction feature can multiply the solute donor count by the solvent acceptor count. Two donors times three acceptors gives six possible pairings. That number cannot establish six actual hydrogen bonds. Surface profiles add how much calculated surface occurs at each charge. We integrated three sets of 51 bins, checked the area and admitted only unique exact keys. The surface arm reduced pooled MAE but increased average group error. A few large campaigns can dominate a row average.

A diffraction file tied to a sample can support form identification. A molecular string alone cannot. The Kaskiewicz workbook supplied a median SD of .238 K over replicate conditions. That describes repeated temperatures and has no automatic conversion to log concentration uncertainty. The Leeds dissolution series supported a temperature comparison in log g/L, without being relabeled an equilibrium mole-fraction validation.

**Prompt to reuse.** Audit names, forms, units, acquisition rights and key collisions before the join. Compare feature sets on identical rows. Report row, group and worst-group errors and count decisions changed by compression.

## 3. Teach a network the quantity that matters

A small model takes standardized inputs, forms weighted sums, passes them through smooth tanh gates and combines the outputs. Training moves weights in a direction that reduces a chosen loss. Prediction later reads the stored means, scales and weights, without recomputing them on new data. Three independent initializations average out some optimization noise. They cannot recover missing experimental information.

MSE gives a large error proportionally more influence. Huber changes to bounded slope, here .45. On errors [.4, .8, 1.2] the centered errors are [−.4, 0, .4]. Penalizing these deviations teaches the separation of solvents. An additional logistic objective asks whether the higher measurement is given the higher score, ignoring tiny differences in training. Training whole panels makes both losses possible. Shuffling individual rows would break the comparison.

The simpler 17-input model won development at .70977. On the historical challenge it reached .75251, worse than the earlier forest. We kept that failure. The contrast model did better after one measurement, a different task. Choosing it retrospectively as the primary winner would invalidate the selection procedure. Parallelize independent seeds and record per-fit timings alongside total stage memory. Verify saved weights by making the prediction a second way.

**Prompt to reuse.** Give every arm the same epochs, seeds and development groups. Precommit one selection rule. Keep even losing models and unphysical predictions. Compare rank loss to a strong regression control before attributing the gain to ranking.

## 4. Separate crystal energy from liquid interactions

At equilibrium the chemical potential matches across phases. A convenient dimensionless equation is ln x + ln γ = ln a. Here a describes the cost of escaping the crystal under a specified standard state. Gamma describes how the liquid environment shifts activity. If a = .02 and γ = 2, x = .01. If γ changes with x, one division no longer solves the problem.

    melting and heat → ideal log activity ──────┐
                                                ├→ mismatch → adjust x → repeat
    composition → charged surfaces → log gamma ┘

COSMO-SAC averages segment contacts. Like-charge and opposite-charge surface regions have different energy penalties. A fixed point balances each segment with its environment. The outer bisection halves a bracket for log x. After ten halvings a 14-log-wide bracket is about .014 wide. Verify residual, bounds and phase stability separately. A root can occur in an unstable mixture. A negative tangent-plane distance is evidence for a lower-energy decomposition.

The infinite dilution approximation produced 24 nonphysical values with the refit. Solving for composition recovered bounded roots on every supported row. MAE .3419 on 31 groups is close to joint measured-property ML at .3339. This comparison requires two surface profiles and measured thermal data. It cannot establish that blind .50 has been beaten. A learned residual also contains form and measurement errors. Calling it a measured activity coefficient would misstate its meaning.

**Prompt to reuse.** Write the standard state, units, parameter sources and pure limits first. Compare dilute and finite concentration on the same chemicals. Recompute every accepted answer with another equation implementation. State what a solver cannot establish.

## 5. Condition on a measurement without leaking an answer

Suppose a prior predicts [−3,−2] and a reference gives a residual of +.5. Adding .5 produces [−2.5,−1.5]. The ranking stays the same. A Gaussian update uses a covariance matrix to distribute the residual differently to similar and dissimilar solvents. With a scalar variance 1, noise variance .25 and covariance .5, the transmitted correction is .5 × .5 / 1.25 = .2. This is a worked example, not a fitted noise estimate.

On 2,367 panels the locked result improved MAE by .0400 and hit by 8.03 percentage points. On the 258 rich panels one anchor lowered contrast MAE yet slightly reduced hit. The same 258 must be followed from zero through ten measurements. Otherwise a change in target difficulty can look like learning. Always separate concentration, near-tie accuracy, top-k retention and regret. If the best measured log x is −1.1 and the chosen is −1.3, regret is .2 log, a ratio of about 1.58.

**Prompt to reuse.** Freeze the hidden solvents. Let each algorithm see exactly the same ordered references. Publish broad and fixed panels separately. Resample complete groups and keep both absolute intervals and paired differences.

## 6. Respect the information budget of a mixture

If endpoint logs are −3 and −2, the straight midpoint is −2.5. Add 4z(1−z) times .8 and the midpoint becomes −1.7, above both pure endpoints. Both lines fit the endpoints exactly. An extra measurement distinguishes them. Reversing A and B must send z to 1−z and preserve the answer. A mass fraction cannot replace a mole fraction in the same fitted equation.

The learned endpoint curve had .226 mole-basis error and many false alarms. With two interiors a spline was stronger. The app therefore requires an interior reading and plots adjacent measured segments. Its shaded band propagates the supplied limits only.

**Prompt to reuse.** Separate endpoint-only and interior-assisted tasks. Test reversal, endpoint identity, peak location, false alerts and phase support. Never score an observed anchor as a successful prediction.

## 7. Calibrate decisions as well as intervals

A simultaneous interval must cover all required values for an experimental group. With 19 calibration groups the 90% order statistic is ceil(.9 × 20) = 18. Use one maximum residual per group. A half width .3 log means a factor of about two in either direction. A full width four means a factor of 100 each way. A nominal 90% rate can still be useless.

We also calibrated how far down the predicted order to keep candidates. In six-way panels the ranking calculation retained 4.93 candidates on average at 91.61% simultaneous coverage. It did little to reduce the lab workload. Count abstentions and false exclusions. An empty accepted cohort has undefined MAE.

**Prompt to reuse.** Set useful width and maximum set size before scoring. Show rejected-case performance, shifts by family and the fraction of groups fully covered. Do not optimize widths against the returned test labels.

## 8. Turn a concentration into an engineering decision

For 10 mol feed, x_hot = .05 and unit loading, r_hot = .05/.95. Charge 190 mol solvent. At x_cold = .01, dissolved solute is 190 × .01/.99 = 1.919 mol, leaving 8.081 theoretical mol, or 80.81% recovery. For water the point charge is 3.42285 kg. Lower the hot reading to .049 and the maximum charge becomes 3.49638 kg. An inventory of 3.45 kg passes one check and fails the other.

Half padding looks attractive until the direction of the stress changes. Adverse retention was just 75.13%. More cautious recommendations can lose worthwhile options. Measure invalid selections among selections and valid retention among feasible menus. The adaptive rival check found 170 leaders versus 171 for the simple rule. Without measured joint errors or costs there is no defensible probability of plant success.

**Prompt to reuse.** Replay the same menus under exact, opposite-sign, common and unit-error cases. Include abstention costs, mass balance, worst charge and paired uncertainty. Distinguish equilibrium recovery from actual isolated yield.

## 9. Challenge a competitive or product claim

A different unit convention can make the same symbols mean different things. With x=.1 and ρ/M=10, xρ/M gives 1, but xρ/[(1−x)M] gives 1.111. A true solution volume needs more information. FastSolv exposure screening removes many easy cases, yet does not prove novelty. Replicating public inference and establishing generalization are different jobs.

For speed, include launch, mapping, save and export. The current 20k median is about 269 ms. A fast resident GPU kernel loses when copies are included. Preserve customer work with revision-specific inputs, method IDs, digests, backups and a tested recovery path. Reject stale results before export. Repeating the arithmetic in a second program is useful but still falls short of an external lab study.

**Prompt to reuse.** Compare matched chemical systems on the same device and complete output contract. Keep external packages isolated. Show the rendered UI, close and reopen a revision, check PDF numbers and exercise an invalid import. List exactly which claims still require an independent user, a license or a protected experiment.
