# Aleapix research proposal

## Problem

Image collections often contain shared visual information, such as common backgrounds, repeated objects, or near-duplicate frames. Encoding every image independently may leave this inter-image redundancy unused. Collection-level compression can exploit those relationships, but shared representations may introduce storage overhead, decoding dependencies, and latency.

Aleapix investigates a self-contained representation of a finite collection of images that exploits inter-image redundancy and supports randomized retrieval. A decoder should select one image according to a configurable distribution and reconstruct it from the stored information without external reference images or dictionaries.

## Research questions

- **RQ1.** How much storage can collection-level methods save relative to independent image compression and generic archive compression across different degrees of image similarity?
- **RQ2.** How do reference-based encoding and shared dictionaries affect total storage, decoding latency, dependency depth, and memory?
- **RQ3.** How accurately can a randomized decoder reproduce a requested probability distribution over the image collection?
- **RQ4.** Can a known access distribution inform representation choices to reduce expected decoding cost at comparable storage and reconstruction fidelity?

## Hypotheses

- **H1.** Collection-level compression yields greater storage savings on related image sets than on unrelated image sets, after accounting for shared data and metadata.
- **H2.** Reference dependencies can lower storage requirements while increasing the work needed to reconstruct some images. Shared dictionaries or shorter dependency paths may mitigate this cost.
- **H3.** Under repeated independent trials, observed selection frequencies converge toward the configured categorical distribution within sampling uncertainty.
- **H4.** When access probabilities are skewed, probability-aware representation choices can lower the probability-weighted mean decoding latency relative to a probability-agnostic representation at a comparable size and fidelity.

These are testable hypotheses. Their validity and applicable conditions remain to be established experimentally.

## Scope and conceptual model

Let the collection contain indexed images `I_1, ..., I_n` with `n >= 1`. The requested distribution is `p = (p_1, ..., p_n)`, where every `p_i >= 0` and the probabilities sum to one. Each randomized request selects a single index from this categorical distribution and reconstructs the corresponding image. Zero-probability images remain represented in the collection and are eligible for retrieval under a different distribution. Uniform selection is a special case. A recorded seed supports reproducible sampling experiments.

Initial experiments will focus on lossless reconstruction of normalized image pixels and dimensions. Pixel normalization and supported input properties will be documented for each dataset. Byte-identical reproduction of the original encoded source files and their metadata is outside this initial fidelity target. Lossy approaches and probability-weighted quality allocation are potential later extensions.

All data needed for image reconstruction, including any shared dictionaries, reference data, and indexing metadata, must be counted as part of the self-contained representation. The requested selection distribution may be supplied by the caller. Any stored probability metadata also counts toward storage cost.

Phase 1 establishes documentation and repository infrastructure. Later phases may prototype and compare techniques. Choices about codec implementation, file layout, binary specification, and interface design are deferred.

## Methodology

1. Establish reproducible image collections spanning near-duplicates, related images, unrelated controls, and mixed similarity. Record provenance, normalization, sizes, and collection membership.
2. Measure independent lossless encoding and a generic compressed archive of the same image data as baselines, including packaging overhead. Where appropriate, compare against the original source-file sizes as an additional descriptive measure.
3. Evaluate reference/delta-based approaches and shared-dictionary approaches under matched fidelity constraints. Include variants with different dependency structures and shared-data budgets.
4. Evaluate randomized retrieval using uniform, skewed, and sparse probability distributions. Compare observed selection frequencies with the requested probabilities across repeated, seeded trials.
5. Compare probability-agnostic and probability-aware representation choices at comparable storage and fidelity. Measure per-image cost and calculate expected decoding cost for each workload.
6. Report paired comparisons across collections, uncertainty, failure cases, and the conditions under which each hypothesis is supported or contradicted.

## Evaluation metrics

| Metric | Definition |
| --- | --- |
| Stored size | Complete self-contained output size in bytes, including overhead |
| Compression ratio | Total normalized uncompressed pixel bytes divided by complete stored bytes (larger is better) |
| Storage savings | `100 * (1 - candidate_bytes / baseline_bytes)` percent, using a matched self-contained baseline |
| Encoding time | Wall-clock time to create the complete representation |
| Decoding latency | Wall-clock time for one retrieval, including required shared data and reconstruction; report median and p95 |
| Expected decoding latency | `sum(p_i * t_i)`, where `t_i` is measured mean retrieval latency for image `i` |
| Peak memory | Peak process memory during encoding and decoding |
| Dependency cost | Number of additional reference images reconstructed and maximum dependency depth per retrieval |
| Reconstruction fidelity | Exact equality of normalized pixels and dimensions for lossless experiments; report any failures |
| Selection accuracy | Empirical frequencies `q_i = count_i / trials`, total variation distance `0.5 * sum(abs(q_i - p_i))`, and sampling uncertainty |

If lossy experiments are introduced, report rate–distortion curves and image-quality measures such as PSNR and SSIM using documented implementations and parameters.

## Research limitations

Findings will depend on collection composition, source preprocessing, codec settings, probability profiles, and hardware. Selection probability controls which stored image is returned and may influence later optimization decisions. Conclusions about generality or novelty require evidence from the literature and reproducible experiments.
