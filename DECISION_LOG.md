# Decisions

- Local Git only. Keep raw, processed and quarantined records outside version control. Preserve source digests. Use upstream MD5 for transport comparison and SHA-256 for local identity.
- The original benchmark code and split keys were absent. P2 fixes a new comparison upfront. P1 tests the value of collecting two measurements per candidate when predicting a third. These tasks have different information budgets.
