# Install physstats

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package uses the standard library only.

## Install

```sh
go get ricemath.com/phys-stats@latest
```

For a fixed version, use `@v<version>`, for example:

```sh
go get ricemath.com/phys-stats@v0.1.1
```

Import the package:

```go
import "ricemath.com/phys-stats"
```

The package name is `physstats`.

## Check

```go
package main

import (
	"fmt"

	physstats "ricemath.com/phys-stats"
)

func main() { z, _ := physstats.AsimovDiscoveryZ(0.0, 1.0); fmt.Println(z) }
```

The program prints `0`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository, and Go reads it from 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-phys-stats
cd ricemath-phys-stats/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The tag of a release is `go/v<version>`. No cgo package exists in go/ today. If one is added, it uses the build tag `ricemath_capi`.
