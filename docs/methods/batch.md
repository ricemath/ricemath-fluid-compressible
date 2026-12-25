# Methods: batch

## batch_kernel

Returns the name of the arithmetic that batch calls use: `"avx2"` when the build has the features `simd` and `std`, the target is x86_64 and the processor reports AVX2; `"neon"` on aarch64 in the same way; otherwise `"scalar"`. It is a definition: a lookup of a build and processor fact, with no formula.
