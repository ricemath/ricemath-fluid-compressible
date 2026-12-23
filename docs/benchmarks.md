# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Measured on 2026-12-14. The SIMD kernel was `avx2`.
These results do not measure ARM64 NEON.

Each value is nanoseconds per element. Lower is faster.
Each sample runs for at least 10 ms. The table uses the median of five samples.
Each case has one warm-up call. Allocation and the bit check are outside the timer.
The timer includes input checks, output writes and batch dispatch.
The scalar loop writes the same output type as the batch call.
Both inputs vary. Gamma cycles from 1.10 to 1.40 in steps of 0.01.
Mach cycles from 1.00 to 6.00 in steps of 0.05. All inputs are valid and finite.
This test does not measure error paths or extreme inputs.

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---:|---:|---:|---:|
| isentropic_temperature_ratio_batch | f32 | 64 | 20.707 | 21.376 | 15.164 |
| isentropic_temperature_ratio_batch | f32 | 1000 | 14.008 | 19.253 | 17.426 |
| isentropic_temperature_ratio_batch | f32 | 100000 | 14.497 | 19.067 | 17.391 |
| isentropic_temperature_ratio_batch | f64 | 64 | 14.772 | 21.205 | 10.542 |
| isentropic_temperature_ratio_batch | f64 | 1000 | 14.312 | 19.029 | 7.945 |
| isentropic_temperature_ratio_batch | f64 | 100000 | 14.459 | 19.704 | 7.848 |
| normal_shock_pressure_ratio_batch | f32 | 64 | 13.243 | 19.821 | 14.017 |
| normal_shock_pressure_ratio_batch | f32 | 1000 | 12.609 | 19.219 | 14.543 |
| normal_shock_pressure_ratio_batch | f32 | 100000 | 12.815 | 17.968 | 14.832 |
| normal_shock_pressure_ratio_batch | f64 | 64 | 13.693 | 15.664 | 11.445 |
| normal_shock_pressure_ratio_batch | f64 | 1000 | 10.442 | 13.892 | 7.344 |
| normal_shock_pressure_ratio_batch | f64 | 100000 | 10.557 | 15.264 | 7.305 |

At 100,000 elements, AVX2 is about 1.84 times as fast as the scalar loop for
`f64` temperature, and 1.45 times as fast for `f64` shock pressure.
The `f32` gain is smaller. At that size, AVX2 is slower than the scalar loop
for both functions. It is faster than the scalar batch kernel in these runs.
The checks, dispatch and output layout limit the gain from vector arithmetic.
Processor load and clock changes can change these times. No speed threshold is tested.
Results have the same bits as the scalar functions in both types.

Repeat from the repository root with the commands below.
The first run selects SIMD when the feature, `std` and processor support permit it.
Ensure `RICEMATH_COMPRESSIBLE_FORCE_SCALAR` is unset for that run.
The second run forces the scalar batch kernel in the same build.
Read the reported kernel name before you label a timing as SIMD.
The scalar loop column above comes from the first run.
The scalar batch column comes from the second run.

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd benchmark_batches -- --ignored --nocapture
nice -n 10 env RICEMATH_COMPRESSIBLE_FORCE_SCALAR=1 cargo test --offline --locked -j 2 --release --bench batch --features simd benchmark_batches -- --ignored --nocapture
```

The benchmark has no extra dependency. It uses the stable Rust test harness.
The timing test is ignored in normal checks. Each timed case also checks the
result bits against a scalar loop before it measures the batch call.
The gate checks the table shape, the full set of rows and the README instructions.
To run those checks alone:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

## Plain scalar calls

Measured on 2026-12-23 against the unchanged 0.1.2 scalar implementation, with
`rustc 1.100.1`, release optimization and default features. There is no usage
telemetry: these three common temperature and pressure relations are the selected
representative calls. Each entry is the median of five samples of at least 50 ms,
after one warm-up call. Each inner loop makes 1000 calls. Gamma is 1.4; Mach cycles
from 1 to 5.95 in steps of 0.05. Inputs and returned `Result` use `black_box`.
Time includes input checks, indirect calls, loop overhead and result handling;
no allocation occurs in the timed loop. These are f64 measurements, not f32 estimates.
Clock and load affect the result; no performance threshold is asserted.

| Function | Type | ns/call |
|---|---|---:|
| isentropic_temperature_ratio | f64 | 15.898 |
| isentropic_pressure_ratio | f64 | 69.463 |
| normal_shock_pressure_ratio | f64 | 14.938 |

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture
```

The benchmark uses the standard test harness and adds no dependency.
