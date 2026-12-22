# API design

Archive owns its reader, with mutable decode operations because seeking changes position. Independent readers can be opened per thread. Encoder owns input images and checked weights. Limits are configurable. Profiles select actual compressed candidates. Embedded weights control sampling; optimization can assume uniform or supplied access weights.

Image validates dimensions, channels and byte length when added. Archive::open_with_limits configures file limits. Archive::from_reader accepts seekable streams, Archive::from_memory owns a byte vector. metadata exposes logical entries, frame offsets, checksums, complete archive length and metadata size. payload_bytes counts the compressed frame and any base. expected_bytes adds complete metadata per request. verify checks every image. All operations use typed errors. No shared mutable reader is provided.

Fast considers singleton Zstandard. Balanced explores all compatible contiguous groups up to eight and minimizes uniform expected bytes at 5% over the shared storage minimum. Compact chooses the minimum size. ProbabilityAware uses the supplied weights under that budget. Robust compares the feasible uniform path and weighted path using supplied weights, then size and uniform-first ties. The Pareto beam retains at most 32 states per prefix, including minimum storage. Access accounting includes all metadata and referenced frames. The guarantee is conditional on the same uniform path and modeled access costs. Actual latency is measured separately.

## Phase 5.1 options

EncodeOptions.cache selects Bounded (default), Retained, LengthOnly or Disabled. EncodeOptions.webp opts into the validated WebP candidate. EncodeOptions.limits includes input bytes, pixels, frame bytes, candidate pool, reference depth and frontier width. The frontier must be at least two. Encode_profiled returns archive bytes and EncodeStats. Profile choice and allowed storage slack retain their Phase 5 meaning. Archive.metadata().minor_version identifies the actual emitted version. Decoder sampling iterates validated weights directly without allocating an intermediate vector.
