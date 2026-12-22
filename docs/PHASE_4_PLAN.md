# Phase 4 research plan

The earlier audits established losslessness, identified codec confounding and demonstrated that the smallest layouts can require substantially more input per request. Phase 3.1's 30,560 versus 20,484 mean logical bytes motivates optimizing expected access under a shared cap.

## Hypotheses and design

Test H1 (lower expected input at equal caps), H2 (joint contiguous grouping improves on content-only grouping for some workloads), H3 (weighted bases reduce delta dependencies), H4 (some larger gains under skew), and H5 (uniform predictions coincide under uniform requests). The exploratory target is 10% against the strongest feasible blind comparator at 5% overhead or less. Include signed effects, adverse cases, paired uncertainty and observed latency separately.

Freeze the Phase 3.1 panel, treat its existing test labels as historical, and add disjoint photographs for confirmation and scaling. Before measuring, fix all settings in the model. Rotate hot positions independently of content. Evaluate the same requests for independent, legacy, legacy-adaptive, refined-adaptive, storage-only, uniform, shuffled, stale and informed choices. Restrict the latter to one decision type at a time. Preserve the previous CLI and measurements. Test exactness against enumeration on four images before the full run.

Each collection is a separate release worker. Share the measured candidate bank across optimizers, report its construction separately from searching and packing. Verify full and indexed decoding of every distinct selected serialization. Measure warm lookup samples, sampler calibration, process RSS, overhead, and frontier trade-offs. Archive choices use bytes only. The prototype retains external weights and the benchmark's bounded geometry.

## Related work

- Qiu et al., HotRAP, USENIX ATC 2025, use observed skew to manage hot records across storage tiers. Aleapix varies group boundaries and coding choices under a byte cap. [USENIX](https://www.usenix.org/conference/atc25/presentation/qiu)
- Bille et al. study access to compressed substrings using grammar representations. Here independently indexed frames and dependency counts quantify access granularity. [SIAM](https://epubs.siam.org/doi/10.1137/130936889)
- Knuth's Optimum Binary Search Trees (1971) minimizes average search cost over ordered subproblems. Here contiguous interval edges carry probability-weighted frame costs and a separate storage coordinate. [Paper](https://users.ime.usp.br/~coelho/mac0323-2019/aulas/aula11/Knuth71.pdf)
- The classical Huffman objective weights code length by symbol probability. Here request frequencies weight bytes retrieved while all images remain stored. [Encyclopedia of Mathematics](https://encyclopediaofmath.org/wiki/Huffman_code)
- The image-set prediction, dictionary and priority allocation studies in [the literature review](LITERATURE.md) motivate measured interval costs. These precedents do not establish novelty.
