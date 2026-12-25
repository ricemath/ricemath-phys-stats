start: read AGENTS.md, inspect python/pyo3, capi, wheels.yml; then implement items 1-8
plan: reuse gen_capi.functions per capi/src file -> tools/gen_keep.py -> keep.rs; then Cargo/lib.rs/_native.py/sdist script/workflow/gate/docs
done: gen_keep.py, keep.rs, Cargo.toml features, lib.rs pymodule; no shared statics found in pyo3 src. next: release build nm check, _native.py, sdist script
sdist check passes (33s). next: wheels.yml jobs, check_wheels_workflow.py, gate, docs
workflow+checker+rust test edited; next: run cargo test wheels_manylinux, gate step, docs
docs done; running gate
