# Caching fixed isotherms

For 100,000 binary ln γ evaluations on the same synthetic composition grid and source example at 310 K, median 1.733 ms vs .415 ms after preparation, about 4.17×. For 10,000 identical log-bracket solves the median fell from 5.489 to 3.125 ms (1.76×). Construction outside timing, full convergence and residual checks inside. Recompute when temperature changes. Raw repeated results in kernels.csv.

The fixture uses the historical NRTL parameter example and hypothetical fusion properties only as a numerical control. Exact agreement over 999 interior points plus root equality on that bracket. The developer tests also compare local curvature with finite differences. No proof of better chemical predictions, parameter quality or global equilibrium. The Workbench does not fit NRTL parameters.

Two adjacent-anchor f64 evaluations including exponentiation took .981 and 1.067 ms per 100,000 calls in the isolated linear and reciprocal kernels. These costs cannot explain end-to-end report latency.
