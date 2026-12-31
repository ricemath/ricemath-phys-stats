# Copyright 2026 Kevin J. Rice
"""Assistant catalogue contracts for source and installed packages."""

import importlib.resources
import json
from pathlib import Path


def test_package_assistant_resource() -> None:
    """Given an installed package, when opened, then its catalogue equals the documentation."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    resource = importlib.resources.files("pyrmathphysstats").joinpath("assistant.json")
    if resource.read_bytes() != source.read_bytes():
        message = "The packaged assistant catalogue differs from the documentation"
        raise AssertionError(message)
    data = json.loads(resource.read_text(encoding="utf-8"))
    if data["library"] != "pyrmathphysstats":
        message = "The assistant catalogue names the wrong library"
        raise AssertionError(message)
    if not data["functions"]:
        message = "The assistant catalogue contains no functions"
        raise AssertionError(message)
