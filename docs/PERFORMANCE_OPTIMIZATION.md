# Optimization protocol

Reuse compressed frame lengths and optionally payloads within one encoding operation. Canonical logical image IDs are based on exact pixel equality and dimensions. Keys include method, ordered collective interval or symmetric XOR pair; codec settings are constant within a run. Retain original enumeration order. Compare each mode on identical workloads and cap. Record bounded retained payload capacities separately from scratch, input and process RSS.

## Implementation and measurements

The cache evaluates each frame key once for its length. Bounded mode retains payload capacities under the configured pool, evicts FIFO and preserves lengths. Retained mode keeps all compressed frames and has no payload cap. LengthOnly records lengths with no compressed retention. Disabled repeats compression like Phase 5. Exact duplicate identity includes dimensions and channels. XOR pairs use sorted identities because XOR is symmetric. Collective keys preserve ordered identities. A per-operation scratch vector handles concatenation and XOR. Only selected frames are materialized into the archive.

The bounded pool counts scratch capacity and retained compressed Vec capacities. The two reported peaks are independent maxima. Admission evicts when their instantaneous sum would exceed the limit. Transient codec output, metadata tables, frame keys, recipe data, input images, selected output and allocator overhead are excluded. A group larger than the pool is skipped, or rejected when a singleton cannot fit. This caps accounted retained data rather than process RSS.

The matched study used 366 processes, two repetitions per case and shuffled order, with 11 frozen groups and five profiles. Phase 5 was restored as a binary from before the changes. New runs wrote directly into a private temporary directory while the Phase 5 worker used atomic persistence. This small write-path difference remains a measurement caveat. The cache regression comparison matched archive sizes and expected costs for every paired original-family choice. Byte equivalence across cache modes was verified separately on mixed duplicates.

WebP 0.2.4 is optional at policy level with --webp. Fast ignores it. Other profiles evaluate independent lossless WebP for RGB8 and RGBA8. Gray stays PNG/Zstandard. The default stays Balanced, with the original codec family. See results/PHASE_5_1_REVIEW.md for measured trade-offs.
