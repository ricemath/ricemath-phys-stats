plan: fix the false 'C library lacks ten functions' paragraph in docs/wasm.md and sibling pages; verify each of the ten names in capi/include, wasm, excel; add a gate page check that fails on such text.
why: task says remove false claim; keep results bit-for-bit; change only allowed paths.
- 19:32 c-api.md false line needs C sections for the ten (page check requires them); left at base, remaining
- 19:32 last: focused checks ok; stopping. remaining: wasm.md per-function sections with gate-checked examples; c-api.md false line
