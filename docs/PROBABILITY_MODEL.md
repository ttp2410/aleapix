# Probability and access model

For logical indices i in 0..n, use checked nonnegative integer weights w with positive sum W fitting u64. Set p_i = w_i/W. Decimal probabilities can be supplied as exact integer numerators with a shared denominator and must sum to it. Zero weights exclude only random selection. Duplicate entries retain distinct indices. The caller supplies the distribution, so its serialized cost is zero. A seeded SplitMix64 stream with rejection before modulo gives tickets in [0,W). Choose the first cumulative weight strictly above the ticket.

Use one group-count byte, then a four-byte end offset and a one-byte swap index for each contiguous group. Swap the chosen XOR base with local zero before encoding and invert on retrieval. All groups carry their complete inner metadata and payloads. For k groups, D = 1 + 5k. S = D + sum of group lengths. C_i = D + inner metadata + needed frames. An independent or mapped duplicate needs one payload, a collective request needs its whole frame, and a non-base delta needs the reference plus residual. Charge the full directory on each request.

E[C] = sum p_i C_i. E[T] = sum p_i mean(T_i) for timed warm indexed requests. Latency percentiles use the mixture of per-index measurements. Sampling and parsing are separate. Logical bytes are a model of required compressed input. They exclude physical device behavior.

For a path of disjoint ordered intervals, each edge adds 5 + inner size to S and 5W + sum w_i times local access bytes to W E[C]. Initialize at (1,W). Discard dominated prefix pairs. Every suffix adds the same pair to either prefix, so this preserves minima. The primary solution minimizes E[C] then S at B = floor(S_min × (100 + b)/100), b in {0,1,5,10,20}. Report infeasible choices. Separately minimize S + λ E[C] at λ in {0,1,4,16}. Use a common storage-only tie rule at zero.

Use aligned widths 1,2,4,8 plus the entire set up to eight, all five Phase 3 codecs and each possible local XOR base. For larger sets bound prefix state counts and base choices. Preserve the smallest storage state at every prefix. Compare controls within identical families. No optimality outside the enumerated family is assumed.
