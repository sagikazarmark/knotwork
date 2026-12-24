---
status: accepted
---
# `knotwork-core` is `no_std + alloc`, takes its RNG by injection, and pins ChaCha8 as the PRNG

The core must run identically in the browser, on desktop and in the CLI, and seeded random designs must be reproducible for CI, share codes and lessons. The core therefore uses no filesystem, threads, time or OS randomness; all randomness enters as `&mut impl RngCore`; the public contract names `ChaCha8Rng` (not `StdRng`, whose algorithm may change) and promises byte-identical Designs for the same seed within a minor version across x86_64, aarch64 and wasm32. Geometry downstream depends on `kurbo` with `libm` so the same guarantee extends to the Scene.
