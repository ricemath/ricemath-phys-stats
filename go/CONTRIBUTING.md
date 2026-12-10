# Contributing to the Go module

The Go code is a port. The behaviour comes from the Rust crate and from spec/ of this repository. A change starts there, then the Go code follows.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The configuration of golangci-lint is [.golangci.yml](.golangci.yml).

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-phys-stats/issues.
