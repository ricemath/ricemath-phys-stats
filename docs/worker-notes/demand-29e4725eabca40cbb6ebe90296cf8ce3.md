# Worker notes: PHYSSTAT-REFACTORY-5 (gocritic in 5 Go files)

Plan: find the gocritic suppression sites (nolint / baseline entries) in go/asymptotic_test.go,
go/docs_test.go, go/fc_poisson_test.go, go/lee.go, go/lee_test.go; fix each in code with behaviour
unchanged; remove the suppressions; lower tools/lint/baseline.txt; run gate.

- 2026-12-07T21:54:37Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-29e4725eabca40cbb6ebe90296cf8ce3.md.
