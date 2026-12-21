# Exact retrieval check

Rebuilt the existing [pinned BitMako routine](https://github.com/AndrejRumenovski/bitmako/tree/931409ba4336973bca121127910a166f2ba250af) in an isolated benchmark. Compare Chematic ECFP4 little-endian 2048-bit words against OR-folded 1024-bit words and the same folded words in BitMako. Similarity is intersection / union. First maximum wins. [Five optimized portable runs](../../benchmarks/phase_4bcd/bit.csv).

Across 1,952 molecules and 3,808,352 directed non-self pairs, the two folded methods agreed on every first neighbor, yet differed by up to 2.95e−8 in scalar value. Exact scalar equality fails. Folding alone changed 70 neighbors, about 3.6%. Median full scan ~138 ms, folded ~79 ms, BitMako ~79 ms. Input parsing and folding excluded. No large-library inference.

Keep full-width comparison for structure diagnostics. Neither interchangeable fingerprints nor a speed advantage was established. Do not use approximate neighbors to certify absence of overlap. For greater scale, first freeze bit generation, tie order and exact score representation and compare expected query volumes including index construction.
