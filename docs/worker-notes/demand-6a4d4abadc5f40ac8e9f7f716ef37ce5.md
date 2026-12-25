Plan: resolve 13 merge-conflict files keeping both sides (fractions/cash-c bindings and z_bi_fc_gauss additions).
Start by listing conflict markers per file.
lib.rs, small test files, register.ts, functions.ts resolved; ids: fractions 30-35, z_bi/fc 36-40. Next: JS, d.ts, README, json, docs
Done: all 13 files resolved, no markers; functions.json regenerated (69 fns); wasm cargo check ok; excel addin test passes (docs/replay need wasm build, not run). Counts: excel 69, wasm 41.
