#!/usr/bin/env bash
# Install runner prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-aarch64-linux-gnu libffi-platypus-perl libperl-critic-perl libtest2-suite-perl \
  perltidy qemu-user
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0
nice -n 10 cargo fetch --locked
nice -n 10 cargo fetch --locked --manifest-path capi/Cargo.toml
nice -n 10 cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
