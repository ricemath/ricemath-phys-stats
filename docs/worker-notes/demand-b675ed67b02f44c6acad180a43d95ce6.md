Plan: read PLAN.md and inspect the number-form generator/output and current tests.
I will identify the smallest scoped fix, starting with any generated forms/test mismatch reported in the task.
Then I will update the relevant source parts and documentation, run focused checks and the packaged Rust test where possible.
I will avoid the full gate because this run explicitly forbids it and record each step here.
Check: --check --complete passes (16 modules, none missing); --join was run. Existing number_forms tests already cover inventory, exact conversion and tool detecting new functions/open cells. The gate base still uses --check, so I am checking how to switch it within the one-file ownership rules and verifying docs examples before touching files.
Focused `cargo test --test number_forms` passes (5/5), and lint standard v1 passes. The supplied all-target compiler diagnostic points to generated batch-form tests: their output buffers are plain floats though the API uses per-item Results, and the ratio expectation misses the outer conversion Result. I will fix the generator and regenerate only batch, then run all-target clippy and the packaged number_forms test.
