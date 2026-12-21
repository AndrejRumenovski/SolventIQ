# Supported scientific contract

Input is one user-verified neutral solute, unchanged unsolvated form and batch, one protocol, a single homogeneous liquid per candidate and reviewed site restrictions. x is solute mole fraction. Temperature K = °C + 273.15. For v g/kg solvent, q = v Msolvent/(1000 Msolute) then x = q/(1+q). Require finite 0 < x < 1.

In the versioned local registry the default local-logx/1 uses t = (T−T1)/(T2−T1) between adjacent anchors. local-reciprocal-logx/1 replaces t by t T2/T. Both give log10 x = (1−t)y1 + t y2. Exact anchors take precedence within 1e−8 K. Conflicting observations within 2e−8 K block interpretation. No balance for extrapolated targets. Global least-squares fits estimate an intercept and slope in K or 1/K by minimizing squared log residuals on distinct anchors. Their RMS is diagnostic.

At loading L, feed F mol, r=x/(1−x), solvent moles S=F/(L r_hot), dissolved min(F,S r_cold), crystals C=F−dissolved. Theoretical recovery C/F. Gross S Msolvent/(C Msolute) only if C>0. Charge S Msolvent/1000 kg. Cost is charge × user unit price. Maximum charge inside an approved box occurs at minimum hot x. Recovery lower and gross upper use that same hot corner and maximum cold x. Bounds must enclose the selected estimate and pass the entered log-width and scientific limits. Unknown coverage, loading and phase assumptions remain explicit.

Check F=10, L=1, xhot=.05, xcold=.01, water MW=18.015. S=190 mol and charge 3.42285 kg. C=8.0808 mol. At .049 lower hot x the maximum charge is 3.49638 kg. No rate law, nucleation model, isolated yield or plant design is inferred.
