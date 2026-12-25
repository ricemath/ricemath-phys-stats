Plan: fix ruff baseline ANN401 for gen_count_ratio.py, add Go ports count_ratio_interval/hardness_ratio_interval, fix exhaustive switch.
- 2026-12-25T19:55:17Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-a403dc4e7a04429e96e88d39cfa2eee9.md, go/count_ratio.go.
Fixed Go exhaustive switch (explicit RatioExact case); lint check_lints ok; go test, golangci-lint, cargo test count_ratio pass. Done.
