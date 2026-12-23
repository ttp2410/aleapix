# Selection contract

With integer weights w, total W, rank feasible layouts by the exact u128 numerator Σ wᵢ Cᵢ, then serialized bytes, then stable priority uniform, informed, storage, independent. Cost includes the entire directory, selected group header and required frames. Probability records add a constant for a given workload. The candidate pool includes the feasible uniform layout even if the informed beam discards it. Taking the minimum cannot increase expected logical bytes against that particular layout. This argument says nothing about future weights, time, physical reads or global optimality.

Use the Phase 4.1 search through 120% of minimum with all contiguous widths through eight, 32 survivors per prefix above eight images. The screen runs the weighted search when maximum probability is at least 0.40 and the uniform layout has a non-singleton collective or delta dependency. Otherwise use uniform. Define a useful search as at least 1% modeled improvement from informed over uniform. Compare the raw informed result on positive screens so the screen has no fallback guarantee. These are fixed exploratory thresholds.

## Candidate and cap accounting

Every interval of length 1 to 8 is eligible. The storage path is the first point on the uniform frontier. The independent fallback is the minimum-size path using only separate PNG High and RGB Zstandard frames. It is distinct from the external WebP comparison. An infeasible fallback is skipped. The extra independent solve can be redundant, but retaining the candidate makes that measurable.

For n logical entries set H = 8n+1 in embedded and manifest modes, zero for caller mode. If M is the bare minimum, B = floor((M+H)(100+b)/100). Run the original optimizer at cap B−H. A bare path of size S consumes S+H deployment bytes. The numerator adds WH to the bare cost. This constant leaves tie breaking unchanged. In D/embedded-audit.csv the minimum, cap, size and expected costs are **bare** after deducting H. The analysis adds it back in the deployment comparisons. The uniform and informed searches share identical compression settings, widths, base candidates and thinning. The independent fallback has an explicit restricted family. A negative result against an external method is allowed.

The standalone policy benchmark measures actual conditional search. The audit deliberately computes all alternatives even when the screen would have skipped search. A useful case compares raw informed to uniform, so screen accuracy does not credit a fallback rescue. The mismatch control rotates actual weights one place right after encoding. No archive is rebuilt using those future weights.

## Candidate memory

The numeric limit covers the reserved RGB scratch capacity plus the capacities of compressed vectors retained in the frame map. A bounded run reserves room for the widest interval and trims codec output before admission. Payloads too large for the remaining pool are bypassed. FIFO eviction drops payloads but retains exact lengths. Only missing selected frames are recompressed. If scratch alone is too large, the benchmark reports scratch_exceeds_pool and no deployment. Length mode retains no compressed frames and uses growing scratch. Retain mode has no cache budget.

These limits exclude inputs, maps, recipes, graph edges, DP nodes, temporary codec buffers and allocations, allocator overhead, output and parser copies. They are not process limits. Peak RSS is measured independently. There is no lazy omission of candidate lengths, strict allocator budget or streaming final writer. The 32-state frontier is approximate. It bounds surviving states per prefix after sorting and does not bound transient candidates.

## Private record and access

A bundle contains the Phase 4.1 indexed representation followed by one little-endian u64 per logical index and a final one-byte count. The count is read from the end, checked against 1–128 and used in checked length subtraction before reading any weights. Checked accumulation rejects overflow and zero total. The inner index must end exactly at the record boundary, and its count must agree. Duplicate payloads retain separate logical weights. The sidecar uses the identical record, and caller mode stores none. This design makes overhead deterministic. It omits versioning, authentication and compatibility promises.

Opening reads the trailer and directory plus group headers. Each draw uses seeded rejection sampling and cumulative integer weights. An independent, duplicate or collective lookup reads one payload. An XOR non-base reads two. A collective frame still expands its group. Only one requested logical image is returned. Use trusted experimental files. Malformed-input tests do not constitute a parser security assessment.
