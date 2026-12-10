# pyrmathphysstats wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | Python tag | Tested in the workflow |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux`, x86_64 | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux`, aarch64 | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx`, x86_64 | `cp311-abi3` | yes |
| macOS | arm64 | `macosx`, arm64 | `cp311-abi3` | yes |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | yes |

For each tested wheel, the workflow installs it and compares its results with the Rust crate.

The workflow gives maturin the target `matrix.arch` for the Linux entries, so the musl wheels are built for musl.
After the build, the workflow checks each musllinux wheel with `readelf -d`: the step fails if a shared object
needs `libc.so.6` or `ld-linux`, which a musl system does not have.

## Minimum system versions

The musl wheels use the tag `musllinux_1_2`, for musl 1.2.
The workflow sets `manylinux: auto` for the glibc wheels.
It does not set a minimum glibc version number.
The workflow and `pyproject.toml` do not set a minimum macOS version.

## Content of a wheel

- The compiled `pyo3` module `pyrmathphysstats._native_pyo3`, which contains the Rust core.
- The `ctypes` layer: `__init__.py`, `_errors.py`, `_functions.py`, `_missing.py` and `_native.py`.
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.

A wheel does not contain the C library.
The `ctypes` layer needs a C library that you build.
See [the installation guide](python-install.md).

## Runtime dependencies

There are none: `pyproject.toml` has `dependencies = []`.

## Source distribution

The workflow builds wheels only.
It does not build a source distribution.
To build from source, use a copy of the repository.

## How the wheels are made

A push of a tag that begins with `v` starts the workflow.
A person can also start it by hand.
The workflow keeps each wheel as a workflow artifact.
It has no step that uploads to a package index.
