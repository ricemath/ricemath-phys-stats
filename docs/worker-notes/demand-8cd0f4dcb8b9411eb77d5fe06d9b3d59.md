start: read AGENTS.md, inspect wasm/, excel/, ratio-of-counts rust API, then port.
read wasm lib.rs dispatch; plan: add ids 41/42 via call_array-style, JS wrapper, replay test, excel, docs
wasm/src/lib.rs ids 45/46 added; next: unit test, js wrapper, d.ts, replay mjs, README, excel, docs
wasm done+committed (rust, js, d.ts, tests/count_ratio.mjs, gate line); next: wasm README sections, excel, docs
excel functions/test done; next generate functions.json, prettier/tsc, docs (wasm README, functions.md, excel.md, wasm.md, CHANGELOG)
excel ts fixed; fixing excel docs (docs/excel.md, guide), then wasm README, functions.md, CHANGELOG
committed excel+docs; running lints (clippy wasm, fmt, tsc lint, python tools checks)
final: all focused checks pass; done
