# Worker notes: PHYSSTAT-REFACTORY-5 (gocritic in 5 Go files)

Plan: find the gocritic suppression sites (nolint / baseline entries) in go/asymptotic_test.go,
go/docs_test.go, go/fc_poisson_test.go, go/lee.go, go/lee_test.go; fix each in code with behaviour
unchanged; remove the suppressions; lower tools/lint/baseline.txt; run gate.

- No `go` binary on this host, so golangci-lint cannot run; no //nolint in the 5 files and no go/ line in baseline.txt.
- Fixed by reading: lee.go unnamedResult (named results of leeGlobalAndLocal, same arithmetic); lee_test.go importShadow (param `errors` -> `errorRows`).
- asymptotic_test.go, docs_test.go, fc_poisson_test.go: no gocritic site found by reading; left unchanged. Next: run tools/gate.sh.
- tools/gate.sh: GATE GREEN; Go build/vet/race tests pass with the edits. But gate lines 236/245/246 call an undefined `have`, so gofumpt/goimports/staticcheck/golangci-lint never run (silently skipped). Left unchanged: turning lint on could fail on files outside this row.
- Running golangci-lint directly needed a permission prompt and was refused; the 3 remaining files stay unverified. Stop: PARTIAL.
- 2026-12-07T21:54:37Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-29e4725eabca40cbb6ebe90296cf8ce3.md.
- 2026-12-07T21:56:38Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-29e4725eabca40cbb6ebe90296cf8ce3.md, go/lee.go, go/lee_test.go.
- 2026-12-07T21:57:38Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-29e4725eabca40cbb6ebe90296cf8ce3.md, go/lee.go, go/lee_test.go.
