# Batch timings

Measured on 2026-12-15 with an Intel Xeon E5-2699 v4 processor (Broadwell,
x86 family 6, model 79). Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
The active kernel was AVX2. These are native measurements. NEON was not measured.

Each cell is the median of seven samples. Each sample runs for at least 15 ms.
Times are nanoseconds per element. Lower is better. Input and output storage is
allocated before timing. Each call reads inputs and writes caller-owned output.
The scalar loop calls `onoff_profile_b` for each element. The scalar batch uses
`onoff_profile_b_batch` with the scalar kernel forced. The SIMD batch permits
hardware dispatch. The program checks both batch outputs against the scalar bits.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Kernel |
|---|---|---|---|---|---|---|
| onoff_profile_b_batch | f32 | 64 | 37.39 | 45.29 | 37.32 | avx2 |
| onoff_profile_b_batch | f64 | 64 | 22.87 | 26.67 | 36.50 | avx2 |
| onoff_profile_b_batch | f32 | 1000 | 43.48 | 47.93 | 38.18 | avx2 |
| onoff_profile_b_batch | f64 | 1000 | 20.64 | 41.50 | 33.97 | avx2 |
| onoff_profile_b_batch | f32 | 100000 | 44.29 | 48.76 | 31.96 | avx2 |
| onoff_profile_b_batch | f64 | 100000 | 19.70 | 30.32 | 38.50 | avx2 |

The gain is small. For 100,000 `f32` elements, SIMD is about 1.39 times as fast
as the scalar loop. For `f64`, SIMD is slower than the scalar loop at every size.
At 100,000 `f64` elements, it is also slower than the scalar batch. There is no
speed guarantee. Processor load and inputs can change the result.

Inputs vary by lane index `i`: `n_on = 10 + i % 101`, `n_off = 20 + i % 79`,
`tau = 0.5 + i % 11`, and `s = i % 37`. All inputs are valid. These timings do
not measure invalid inputs. The feature keeps scalar result bits and errors.

Run these commands from the repository root. They use no new dependency.
`find` locates the dependency in either Cargo artifact layout. Use a clean target
directory if it holds more than one build of `libm`.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --features simd
nice -n 10 rustc --edition=2024 -O --cfg 'feature="simd"' benches/batch.rs \
  --extern ricemath_phys_stats=target/release/libricemath_phys_stats.rlib \
  -L dependency="$(dirname "$(find target/release -name 'liblibm-*.rlib' -print -quit)")" \
  -o target/batch-benchmark
nice -n 10 taskset -c "$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')" \
  target/batch-benchmark
```

The last command pins the process to one allowed CPU on Linux. On other systems,
run `target/batch-benchmark` directly. The program refuses to report a SIMD timing
if only the scalar kernel is available. No target-wide AVX2 or FMA flag is used.
The kernel keeps scalar operation order and does not use fused multiply-add.

Given this document, when `benchmark_table_has_three_paths_at_each_size` in
`benches/batch.rs` reads it, then all six rows have three positive finite timings
and a SIMD kernel name. Given the README, when `readme_explains_simd_and_equal_bits`
reads it, then it finds the feature syntax, the bits promise, and this document.
Run the document tests with `cargo test --offline --locked -j 2 --bench batch`.

## Plain scalar calls

Measured on 2026-12-23 at library head
`8fb25247233881ee79d17bf2db41a9385477c6b5`, with
`rustc 1.100.1 (20ddd0171 2026-11-25)`, release optimization, default features.
No library source changed for these measurements. Each entry is nanoseconds per
call, the median of seven samples of at least 15 ms each, in blocks of 256 calls.
Inputs and returned `Result` values pass through `core::hint::black_box`.
The scalar functions run without a new dependency or timing assertion.

There is no caller-usage telemetry. These three representative common calls cover
Gaussian tails (`normal_sf(2.5)`), counting tails (`poisson_sf(10,3.2)`) and median
sensitivity (`asimov_discovery_z(5,10)`). They are the baseline choices for future
comparison, rather than a measured popularity ranking. Each runs in f64 and f32.
The measurements include input validation. Shared CPU load can change timings.

| Function | Type | Plain (ns/call) |
|---|---|---|
| normal_sf | f64 | 81.47 |
| poisson_sf | f64 | 288.71 |
| asimov_discovery_z | f64 | 147.13 |
| normal_sf | f32 | 42.65 |
| poisson_sf | f32 | 240.67 |
| asimov_discovery_z | f32 | 107.92 |

```sh
nice -n 10 cargo build --offline --locked -j 2 --release
libm_path=$(find target/release -name 'liblibm-*.rlib' -print -quit)
nice -n 10 rustc --edition=2024 -O benches/plain_calls.rs \
  --extern ricemath_phys_stats=target/release/libricemath_phys_stats.rlib \
  -L "dependency=$(dirname "$libm_path")" -o target/plain-calls-benchmark
nice -n 10 target/plain-calls-benchmark
```

Use a target directory with a single libm build. Given this document, when
`plain_benchmark_has_six_positive_timings` runs in `benches/plain_calls.rs`, then
all three functions have a positive finite time for each float type. Run it with
`cargo test --offline --locked -j 2 --bench plain_calls`.
