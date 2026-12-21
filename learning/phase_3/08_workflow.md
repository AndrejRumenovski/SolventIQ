# 8 • Engineering a refusal to calculate

A wrong unit can be more costly than a mediocre model. The prototype accepts a structured JSON configuration and a rectangular CSV. Configuration fixes what is permitted. Measurements carry source IDs, units and form. The program keeps these separate from estimates.

A 6.85 °C point is 280 K. Entering it twice, once in each unit, creates one condition. Equal values receive a warning. Disagreeing values make the curve invalid. A concentration entered as grams per kilogram solvent requires both molar masses. The code rejects molarity because density is missing.

Rust checks syntax, identity, mass, source, method and site restrictions before the balance. When the requested temperature lies between two readings it draws a line in log x against K and shows a reciprocal-K alternative. Extrapolation cannot feed the balance. Tests cover malformed records, duplicate readings, rejected sites, unchanged output on replay, a temperature grid and overwrite refusal.

The JSON embeds original inputs. A hash helps locate unexpected changes, but cannot authorize a user. Local data still need confidentiality controls.

**Prompt improvement.** Specify what happens to each bad row, each affected candidate and the whole campaign separately. Ask for a demo that fails in realistic ways.
