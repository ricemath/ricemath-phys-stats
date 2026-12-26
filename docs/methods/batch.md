# Methods of src/batch.rs

## batch_kernel

What it calculates: the name of the code path that `onoff_profile_b_batch` uses: `"scalar"` without the
feature `simd`; with the feature, the name that the CPU check gives (`"avx2"` or `"neon"` when available and
not forced off, otherwise `"scalar"`).

Steps: a compile-time choice, then (with `simd`) a run-time check of the CPU and of the switch of
`testing::force_scalar_kernel`. It never fails.

Definition: the result is a label, not a number; its definition is the sentence above.

## testing::force_scalar_kernel

What it does: sets or clears a switch that makes `batch_kernel` and the batch function use the scalar path.
It exists only with the feature `simd`, for tests.

Steps: one call to the private switch of the `simd` module with the flag.

Definition: a plain setter; no formula.
