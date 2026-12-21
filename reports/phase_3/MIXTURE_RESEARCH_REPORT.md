# One more interior measurement

The historical endpoint-only accuracy floors remain missed. The best original row MAEs were .19099 mole and .20386 mass. Endpoint detector recall/precision .629/.405 and .329/.326. The new line is a transparent baseline, not the original best. Query is log10 solute x. z is solvent-only fraction on the declared basis. No pooling or volume conversion.

| Basis, interior budget, method | Remaining n | MAE | Recall | Precision | Grid hit |
|---|---:|---:|---:|---:|---:|
| Mole 0 log blend | 5459 | .3065 | 0 | undefined | .721 |
| Mole 1 constant | 4718 | .0868 | .861 | .881 | .735 |
| Mole 2 segments | 3978 | .0668 | .632 | .981 | .861 |
| Mole 2 linear RK | 3978 | .0646 | .777 | .842 | .844 |
| Mass 0 log blend | 10544 | .3651 | 0 | undefined | .840 |
| Mass 1 constant | 9253 | .1149 | .535 | .570 | .781 |
| Mass 2 segments | 7967 | .0745 | .239 | .922 | .859 |
| Mass 2 linear RK | 7967 | .0883 | .692 | .772 | .883 |

Two endpoints plus k interior reveals, without charging a reused endpoint as a separate experiment. Select nearest .5 then nearest .25 left in canonical solvent order. No method can choose its own anchors. Remove the disclosed points, keep observed endpoints as possible grid maxima. Hit if selected truth is an actual maximum in this reduced grid. No inference about continuous optima. An event means interior x over both endpoints by >.1 in log10. Nonphysical forecasts are counted, withheld from positive calls and retained in raw error and peak diagnostics. The two-point RK arm has 1 invalid mole and 7 invalid mass predictions. Mole/mass false positive rates .0162/.0150 and mean log regret .00856/.00706 over 36/39 components. Full maxima, intervals, denominators and paired differences to log blend in mix.json.

**Controls and information.** Blend L(z)=za+(1−z)b. Segments join adjacent log readings. Excess fits normalize (y−L)/[4z(1−z)]. Use the average for constant, a linear function for first-order Redlich–Kister, or a zero-noise Gaussian interpolant exp(−2Δz²). The isothermal constant term is analogous to a reduced Jouyban–Acree term, with no separately identified temperature parameter. Exchanging solvents mirrors z and all reference coordinates. Grid tests and row checks enforce this. On identical remaining rows, one vs two segments give .10125→.06679 mole and .12723→.07453 mass. Gaussian .08021→.07478 and .10445→.09988. Two-anchor constant actually worsens both. No comparison across budgets can satisfy endpoint-only gates.

Phase stability, final liquid composition, antisolvent dilution, precipitation path, sampling resolution, solvate formation and cost are unresolved. Excluding anchors changes the peak task. Phase compatibility was not measured. Keep all mixture optimization disabled.
