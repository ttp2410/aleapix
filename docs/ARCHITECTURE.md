# Architecture

aleapix-format owns byte serialization, limits and validation. aleapix-core owns pixels, candidate generation, weighted selection and indexed access through Read + Seek. aleapix-cli supplies filesystem and image conversion. The root crate reexports core. Historical experiments retain their separate lockfile and private readers.

Phase 5.1 separates codec frame reuse in aleapix-core/src/cache.rs. Cache records are operation-local and preserve lengths even when payloads are evicted. The format crate recognizes versioned WebP independently from selection. Benchmarks and fuzz harness are separate from runtime dependencies.
