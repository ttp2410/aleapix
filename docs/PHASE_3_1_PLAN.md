# Phase 3.1 plan

## Audit and hypotheses

The Phase 2 audit identified codec confounding and limited data. Phase 2.1 added matched independent Zstandard, explicit mapping overhead and controlled transformations. Phase 3's center strip overlooks local edits. Its early return for any duplicate missed the mixed texture optimum by 41,548 bytes. The joint estimate precedes PNG filtering and cost 128,494 bytes on the shifted and tinted scene. Fixed boundaries can split duplicates or force dissimilar inputs to share a method. Current tests cover payload corruption and index bounds but the outer partition directory lacks a round-trip parser.

Test whether distributed samples improve exact method matches at acceptable prediction cost, whether comparing multiple candidates reduces large misses, and whether variable boundaries reduce storage or retrieval work. Treat the 3% held-out gap and speed targets as hypotheses.

## Design before evaluation

Preserve the legacy path and published runs. Generalize the experimental RGB8 archive to smaller square resolutions and groups. Compare the center rule with bands, sides, distributed and seeded random blocks at different budgets. Measure sample prediction separately inside end-to-end encoding. Estimate entropy, spatial and reference differences and Zstandard costs. Evaluate selective full encodes for ambiguous groups including mixed duplicates. Keep heuristic thresholds fixed before testing.

Use contiguous groups in original index order. Evaluate whole, four, pair and content-derived boundaries with the same candidate set. Compare exhaustive per-group minima plus complete directories across this finite layout family. Report relative to that oracle and to the smaller independent PNG or Zstandard archive per collection. Include sampling-only, selector-only, partition-only and combined ablations.

Retain the historical collections as a separate diagnostic panel. Build at least 500 additional instances from source-disjoint development, validation and test families. Persist generation parameters, source attribution and hashes. Run seeded shuffled isolated release workers with warm-up, repeat timings, peak RSS and logical access costs. Verify every returned pixel and index after serialization. Record regressions and the limited precision of tail estimates, then decide readiness for Phase 4.
