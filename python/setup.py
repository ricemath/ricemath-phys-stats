#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Build a platform wheel that carries the Rust C library in pyrmphysstats/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARY = {
    "darwin": "libricemath_phys_stats_capi.dylib",
    "win32": "ricemath_phys_stats_capi.dll",
}.get(sys.platform, "libricemath_phys_stats_capi.so")

# pyproject.toml names these licence files; the one copy lives in the repository root.
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    if (ROOT / licence).is_file():
        shutil.copy2(ROOT / licence, HERE / licence)


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of the package."""

    def run(self) -> None:
        """Run cargo in the repository root, then the normal build_py, then copy the library."""
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmphysstats wheel"
            raise RuntimeError(message)
        # The manifest path pins the workspace root, found from this file, as cargo's root.
        manifest = str(ROOT / "Cargo.toml")
        package = "ricemath-phys-stats-capi"
        self.spawn(
            [cargo, "build", "--release", "--locked", "-p", package, "--manifest-path", manifest],
        )
        super().run()
        target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = target_dir / triple / "release" if triple else target_dir / "release"
        source = release / LIBRARY
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / "pyrmphysstats" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI, the library a platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the native library and drop the interpreter ABI."""
        _, _, platform = super().get_tag()
        if not self.distribution.has_ext_modules() or platform == "any":
            message = "the pyrmphysstats wheel must carry a platform tag, never -any"
            raise RuntimeError(message)
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as binary so the wheel is never tagged -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the bundled C library."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(ROOT / "target" / "python-build")},
        "egg_info": {"egg_base": str(ROOT / "target" / "python-build")},
    },
)
