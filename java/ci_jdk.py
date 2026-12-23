"""Select a runner JDK 25, or install Temurin 25 for the native runner architecture.

Used only by the online Maven workflow; the offline gate uses its installed JDK.
"""

import hashlib
import json
import os
import shutil
import tarfile
import urllib.request
import zipfile
from pathlib import Path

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
    link = package["link"]
    if not link.startswith("https://"):
        message = "Temurin download must use HTTPS"
        raise SystemExit(message)
    with urllib.request.urlopen(f"https://{link[8:]}", timeout=60) as response:
        archive.write_bytes(response.read())
    if hashlib.sha256(archive.read_bytes()).hexdigest() != package["checksum"]:
        message = "Temurin JDK checksum mismatch"
        raise SystemExit(message)
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as zipped:
            for entry in zipped.infolist():
                destination = (root / entry.filename).resolve()
                destination.relative_to(root.resolve())
                if entry.is_dir():
                    destination.mkdir(parents=True, exist_ok=True)
                else:
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    with zipped.open(entry) as source, destination.open("wb") as output:
                        shutil.copyfileobj(source, output)
    else:
        with tarfile.open(archive) as packed:
            packed.extractall(root, filter="data")
    executable = "java.exe" if os_name == "windows" else "java"
    home = next(root.glob(f"**/bin/{executable}")).parent.parent
with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as output:
    output.write(f"JAVA_HOME={home}\n")
with Path(os.environ["GITHUB_PATH"]).open("a", encoding="utf-8") as output:
    output.write(f"{home / 'bin'}\n")
