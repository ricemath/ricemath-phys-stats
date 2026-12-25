Plan: find spawnSync/execFileSync timeouts under 120000 in excel/ tests, set one constant to 120000, add time-limit message when status null and signal set, run excel test step of gate.
- fixed formatting in docs.test.ts; ran node excel tests: 9 fail without wasm env
- committing; remaining 9 failures need RICEMATH_PHYS_STATS_WASM (wasm not built here)
