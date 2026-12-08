# Install pyrmathphysstats

## Install with pip

```sh
pip install pyrmathphysstats
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels are for CPython and have the tag `cp311-abi3`.
One wheel serves CPython 3.11 and all later versions on one platform.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install pyrmathphysstats
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathphysstats
```

## Check the installation

```sh
python -c "import pyrmathphysstats as stats; print(stats.upper_limit(0, 0.9))"
```

The command prints a number near `2.3026`.
You can also run the check in Python:

```python
import pyrmathphysstats as stats

print(f"upper limit = {stats.upper_limit(0, 0.9):.4f}")
```

## Build from source

Use this procedure when no wheel matches your platform.

1. Get a copy of the [repository](https://github.com/ricemath/ricemath-phys-stats).
2. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
3. Install maturin, version 1.8 or later and earlier than 2.
4. Go to the root folder of the repository.
5. Build the wheel.

The `pyo3` module needs Rust 1.85 or later.
The repository checks use this build command on Linux:

```sh
cd python && maturin build --release --offline --locked --compatibility linux -i python3 --out ../target/wheels
```

The option `--offline` stops all downloads.
Remove it if cargo must download dependencies.
The option `--compatibility linux` is for Linux only.
Remove it on macOS and Windows.
On Windows, use `-i python` if you have no `python3` command.

Then install the wheel file from the folder `target/wheels`.
The command above leaves you in the folder `python`.
Replace `<wheel file>` with the name of your file.

```sh
python -m pip install "../target/wheels/<wheel file>"
```

## Use a C library that you built

The package normally uses its compiled `pyo3` module.
If Python cannot import that module, the package uses a `ctypes` layer.
The `ctypes` layer needs the C library of this repository.
The wheel does not contain that library.

Build the library from the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-phys-stats-capi
```

The result is in the folder `target/release`.
The file name depends on the operating system.

| Operating system | File name |
|---|---|
| Linux | `libricemath_phys_stats_capi.so` |
| macOS | `libricemath_phys_stats_capi.dylib` |
| Windows | `ricemath_phys_stats_capi.dll` |

Set the variable `RICEMATH_PHYS_STATS_LIB` to the path of the file.
Do this before you import the package.
On Linux, from the root folder of the repository:

```sh
export RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so"
```

Only the `ctypes` layer uses this variable.

## When no library is found

The import fails with `LibraryNotFoundError`, which is a subclass of `OSError`.
The message has this form:

```text
Cannot load RICEMATH_PHYS_STATS_LIB=None; installed wheel library: <path>; checkout default: <path>
```

If you set the variable, the message shows your value instead of `None`.

## Uninstall

```sh
python -m pip uninstall pyrmathphysstats
```
