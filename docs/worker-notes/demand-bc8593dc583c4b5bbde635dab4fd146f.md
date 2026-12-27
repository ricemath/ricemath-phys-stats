I will inspect the release notice tooling and package paths named by the task.
I will compare the current tree with the specified compiled crate licenses and copy rules.
I will make the smallest in-scope fixes and focused verification, since the full gate exceeds this run's budget.
I will record each attempt and any blockers here as the work proceeds.
The NOTICE check passes, but the wheel test cannot collect standalone because the gate's C library and installed wheel are absent. I will run npm packaging independently and then build a local wheel if maturin is available.
- 2026-12-27T05:48:58Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/wheels.yml, NOTICE, docs/worker-notes/demand-bc8593dc583c4b5bbde635dab4fd146f.md, go/NOTICE, python/.gitignore, python/pyproject.toml, python/tests/test_pyo3_wheel.py, tools/gate.sh, tools/third_party_notices.py, wasm/tests/package.mjs.
2026-12-27T05:49:28Z
The gate prerequisite regression is fixed and passes 68/68; the npm package test passes 7/7; the built wheel tests pass 7/7; notice generation/check, copy comparisons, and ruff pass. I did not run the full tools/gate.sh because this run explicitly caps verification to focused steps and the full gate exceeds half the wall-clock budget. No C archive workflow edits were needed because it already compares LICENSE-MIT, LICENSE-APACHE, and NOTICE bytes.
Final: verified focused release packaging and prerequisite behavior; full gate left to the factory run.
