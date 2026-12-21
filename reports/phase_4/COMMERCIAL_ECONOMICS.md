# A narrow offer merits testing only
All figures are USD hypotheses, before tax. No verified campaigns, hours saved, renewal, purchase or support requirement. No value assigned to fewer assays, rework avoided or better selection. Reproducible 168-row grid in benchmarks/phase_4/economics.csv generated in Rust.

For active campaigns N, net measured hours h and loaded rate $85/h, annual benefit = 85Nh. Adoption cost = 85 times adoption hours. Fee ceiling = benefit/1.25 minus adoption cost for a 25% buyer return. At h=0 every fee fails. Usage is 50% or 100% of assumed volume. Count training once.

Supplier annual fixed cost $140,000 plus $176,000 startup spread over three years from the prior scenario. Acquisition per win = sales time at $90/h plus $300. Variable cost = $100 + annual support at $90/h + replacement times acquisition and onboarding. Replacement is 15% or 35% for renewals and 100% for one-offs. Capacity = floor of 600 annual service hours divided by support plus replacement-weighted sales and onboarding. The floor fee assumes full capacity, fixed cost divided by seats plus variable expense. Margin excludes fixed costs. Break-even = annual burden divided by positive contribution, rounded up. First year uses full acquisition hours for every client. No pipeline or conversion assumption verified.

| Offer at full usage, 2 h saved | Fee | Buyer ceiling | Supplier floor | Break-even / capacity |
|---|---:|---:|---:|---:|
| Desktop |600|1377|1180|848 / 244|
| Team |3000|6120|4651|105 / 56|
| Site |9000|12240|10587|30 / 24|
| Standard site |4500|10370|3187|54 / 83|
| Pilot |2500|136|9738|1656 / 27|
| Service |1800|−119|6390|1420 / 42|
| Maintenance |1200|5865|2506|361 / 107|
| Calibration |12000|10200|25187|30 / 10|

Use lower churn here. The standard-site hypothesis assumes 80 campaigns, six buyer adoption hours, three provider onboarding hours, six support hours and five sales hours. The fee requires (4500+510)/(68×80) = 0.921 net hours per campaign, twice that at half usage. Just 14 of 168 scenarios pass both modeled steady-state prices, all standard site. This fraction is not a probability. At 35% churn capacity falls to 68 and break-even rises to 57. Only 42 first-year starts fit, below 54 even at low churn. The initial provider acquisition and onboarding burden makes near-term self-funding implausible. Require runway, paid commitments and observed service time before proceeding. Refuse costly customization unless separately funded.
