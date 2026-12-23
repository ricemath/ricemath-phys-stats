"""Select a runner JDK 25, or install Temurin 25 for the native runner architecture.

Used only by the online Maven workflow; the offline gate uses its installed JDK.
"""

import hashlib
import json
import os
from pathlib import Path
import tarfile
import urllib.request
import zipfile

arch = "aarch64" if os.environ["RUNNER_ARCH"] == "ARM64" else "x64"
os_name = {"Linux": "linux", "macOS": "mac", "Windows": "windows"}[os.environ["RUNNER_OS"]]
installed = os.environ.get(f"JAVA_HOME_25_{os.environ['RUNNER_ARCH']}")
if installed:
    home = Path(installed)
else:
    url = f"https://api.adoptium.net/v3/assets/latest/25/hotspot?architecture={arch}&image_type=jdk&os={os_name}"
    with urllib.request.urlopen(url, timeout=60) as response:
        package = json.load(response)[0]["binary"]["package"]
    root = Path(os.environ["RUNNER_TEMP"]) / "physstats-jdk"
    root.mkdir()
    archive = root / package["name"]
    urllib.request.urlretrieve(package["link"], archive)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != package["checksum"]:
        raise SystemExit("Temurin JDK checksum mismatch")
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as packed:
            packed.extractall(root)
    else:
        with tarfile.open(archive) as packed:
            packed.extractall(root, filter="data")
    executable = "java.exe" if os_name == "windows" else "java"
    home = next(root.glob(f"**/bin/{executable}")).parent.parent
with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as output:
    output.write(f"JAVA_HOME={home}\n")
with Path(os.environ["GITHUB_PATH"]).open("a", encoding="utf-8") as output:
    output.write(f"{home / 'bin'}\n")
