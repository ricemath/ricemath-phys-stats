Start: read AGENTS.md, benchmarks, simd sources; measure, fix or remove AVX2 paths.
Measured: f64 loop 19ns vs simd 33ns; f32 ok-ish. Cause a+b (per-group arrays, closures, non-feature fns). Rewriting x86 kernel as one target_feature fn per type.
x86 kernel rewritten: f32 ~8ns, f64 ~14ns vs loop 38/19. Next: tests, docs, commit.
