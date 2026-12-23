# Reliability protocol

Validate structural metadata, decoded lengths, resource limits and frame checksums. Preserve the ALP 0.1 fixture and use a new feature/version for WebP. Exercise repaired-checksum malformed structures and exact small-instance enumeration. SHA-256 checks detect corruption and provide no producer authentication.

## Limits and verification

The reader supports static grayscale8/RGB8/RGBA8, contiguous frame extents, valid group numbering, bounded dimensions and pixel/decoded byte counts. Reference depth is zero or one depending on configuration. Unknown flags and methods, incompatible bases, invalid collective slots and incompatible shared frames are rejected. Zstandard window log is capped at 28. PNG has an allocation allowance derived from expected pixel bytes. WebP checks static lossless geometry before allocating output and configures the codec's memory limit. The codec's internal allocation behavior and cumulative total RSS remain outside the contract. Input byte limits apply to the encoder's owned decoded images, and the CLI uses image decoder limits.

The corpus contains ALP 0.1 and 0.2 fixtures, truncation, corruption and generated mutations. The fuzz target opens arbitrary inputs and also recomputes metadata digests before structural validation. Strict fuzz limits constrain inputs and decoded images. The coverage-guided runs exercise metadata and all indices of any parsed archive. Checksums remain mandatory. Full verification decodes every logical entry.

The local platform is macOS arm64. The CI matrix is prepared for macOS, Linux and Windows. Rust 1.99.1 was used locally. Earlier versions have not been certified. CI runs on the stable channel; remote execution is pending.
