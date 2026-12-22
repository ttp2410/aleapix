# Phase 5 plan

Phase 4.2 demonstrated conditional storage gains, exact normalized reconstruction and a robust uniform fallback. Its private format assumes square RGB and lacks version and integrity fields. The alpha separates the runtime from frozen experiments. The existing root package is a facade over new core and format crates. The CLI uses the core.

Implement a fixed little-endian metadata table and SHA-256 checks for metadata and each compressed frame. Open only metadata. Support RGB8, RGBA8 and grayscale8 with arbitrary dimensions, preserving order and weights. Reject other sample types. Adapt the measured independent, collective, delta and deduplication methods to compatible contiguous groups. Use a bounded candidate family and Pareto search with a retained uniform alternative. Measure the new format on frozen fixtures before alpha preparation.
