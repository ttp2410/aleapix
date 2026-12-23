# Related literature

This initial review identifies established approaches relevant to Aleapix. References were checked against institutional repositories, author-hosted papers, or the RFC Editor. The review is exploratory and will be expanded as the research scope develops.

## Image set compression

- **Karadimitriou, K. (1996).** *Set Redundancy, the Enhanced Compression Model, and Methods for Compressing Sets of Similar Images.* PhD dissertation, Louisiana State University. Introduces methods that exploit information common across image collections, including differential and centroid-based approaches. It provides foundational context for the set redundancy hypothesis. [Institutional record and DOI](https://repository.lsu.edu/gradschool_disstheses/6258/)
- **Corsini, M., Banterle, F., Ponchio, F., & Cignoni, P. (2019).** Image Sets Compression via Patch Redundancy. *European Workshop on Visual Information Processing (EUVIP)*, pp. 10–15. Studies patch-based collection compression using vector quantization with a collection-wide codebook. This motivates measuring the cost and effectiveness of a shared representation. [Research group publication record](https://vcg-legacy.isti.cnr.it/Publications/2019/CBPC19/) · [DOI](https://doi.org/10.1109/EUVIP47703.2019.8946237)

## Delta encoding

- **Korn, D., MacDonald, J., Mogul, J., & Vo, K. (2002).** *The VCDIFF Generic Differencing and Compression Data Format* (RFC 3284). Specifies a portable representation for reconstructing target byte sequences using difference data and available source data. It provides an established reference for studying lossless deltas and dependency costs. [RFC 3284](https://www.rfc-editor.org/rfc/rfc3284.html)

## Shared dictionaries

- **Collet, Y., & Kucherawy, M. (Ed.). (2021).** *Zstandard Compression and the 'application/zstd' Media Type* (RFC 8878). Describes Zstandard, including dictionary-assisted encoding and dictionary identification. In Aleapix, any required dictionary would be included in the measured collection representation to satisfy self-containment. [RFC 8878, section 5](https://www.rfc-editor.org/rfc/rfc8878.html#section-5)

The collection-wide visual codebook studied by Corsini et al. is another relevant form of shared representation. Byte dictionaries and visual codebooks may exhibit different reconstruction guarantees and access costs, which must be measured under the selected fidelity constraints.

## Priority-aware compression and bit allocation

- **Lerner, C., & Cheng, H. (2014).** Rate-Distortion Approach to Bit Allocation in Lossy Image Set Compression. Studies bit allocation across prediction residuals to improve aggregate reconstruction quality at a given bit budget. This is a relevant starting point for investigating whether heterogeneous image importance can inform a compression objective. [Author-hosted paper](https://www.cs.uleth.ca/~cheng/papers/iwssip2014.pdf)
- **Brummer, B., & de Vleeschouwer, C. (2020).** Adapting JPEG XS Gains and Priorities to Tasks and Contents. *Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition Workshops*. Studies task- and content-specific optimization of JPEG XS coding weights. This illustrates how application objectives can affect compression decisions. [CVF paper](https://openaccess.thecvf.com/content_CVPRW_2020/papers/w7/Brummer_Adapting_JPEG_XS_Gains_and_Priorities_to_Tasks_and_Contents_CVPRW_2020_paper.pdf)

## Connection to randomized decoding

The above works motivate shared representations, prediction, and differentiated compression objectives. Aleapix will study categorical image selection and the effects of its access distribution on reconstruction cost. The priority and allocation mechanisms in the cited compression studies serve as conceptual precedents for optimizing an objective with unequal importance across inputs. Their reported results concern their respective experimental settings.

## Phase 4.2 — access and representation

The closest precedents in this review address the dependency graph and the storage objective separately.

- **Barry Gergel, Howard Cheng, Clinton Nielsen and Xiaobo Li, 2006.** [A Unified Framework for Image Set Compression](https://www.cs.uleth.ca/~cheng/papers/ipcv2006.pdf), IPCV 2006, pp. 417–423. The paper models pairwise predictions and derives a spanning-tree solution under its lossless model. This is the closest image-specific reference for choosing dependencies. Aleapix restricts a delta group to a single base and also considers independent, collective and mapped frames.
- **Souvik Bhattacherjee, Amit Chavan, Silu Huang, Amol Deshpande and Aditya Parameswaran, 2015.** [Principles of Dataset Versioning: Exploring the Recreation/Storage Tradeoff](https://www.vldb.org/pvldb/vol8/p1346-bhattacherjee.pdf), PVLDB 8(12), pp. 1346–1357. The workload experiment on page 10 compares access-frequency-weighted reconstruction costs with a uniform model under a storage budget. It uses Zipf exponent two and finds dataset-dependent effects. This is particularly close prior work for the objective and control design. Optimizing weighted dependency cost under a cap is already established.
- **Philip Bille, Gad M. Landau, Rajeev Raman, Kunihiko Sadakane, Srinivasa Rao Satti and Oren Weimann, 2010, revised 2013.** [Random Access to Grammar Compressed Strings](https://arxiv.org/abs/1001.1565). Their string indexing problem illustrates access without full expansion. The experimental archive has explicit frame offsets and different complexity.
- **Danny Harnik, Ronen Kat, Oded Margalit, Dmitry Sotnikov and Avishay Traeger, February 2013.** [To Zip or Not to Zip: Effective Resource Usage for Real-Time Compression](https://www.usenix.org/conference/fast13/technical-sessions/presentation/harnik), FAST 2013. Adaptive compression decisions trade saved space against resources. Here a fixed probability screen targets the extra search cost.
- **Jiansheng Qiu, Fangzhou Yuan, Mingyu Gao and Huanchen Zhang, July 2025.** [HotRAP: Hot Record Retention and Promotion for LSM-trees with Tiered Storage](https://www.usenix.org/conference/atc25/presentation/qiu), USENIX ATC 2025. Access skew affects placement in storage tiers. Aleapix takes fixed weights and chooses an encoding before requests arrive.
- **ISO/IEC, July 2025.** [ISO/IEC 23008-12:2025, Information technology — High efficiency coding and media delivery in heterogeneous environments — Part 12: Image File Format](https://www.iso.org/standard/89035.html). Multi-image packaging and item access have existing standards. This study does not evaluate HEIF performance or compatibility.

The experimental contribution is a measured comparison of bounded contiguous grouping, conditional reference selection and single-item retrieval with embedded weights. Keeping a feasible uniform solution and taking the lower modeled cost is an elementary selection property. The experiments provide no priority proof, new codec claim or evidence that this combination is unique.
