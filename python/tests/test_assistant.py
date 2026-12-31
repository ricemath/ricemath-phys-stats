# Copyright 2026 Kevin J. Rice
"""Assistant catalogue contracts for source and installed packages."""

import importlib.resources
import json
from pathlib import Path


def test_package_assistant_resource() -> None:
    """Given an installed package, when opened, then its catalogue equals the documentation."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    resource = importlib.resources.files("pyrmathphysstats").joinpath("assistant.json")
    assert resource.read_bytes() == source.read_bytes()
    data = json.loads(resource.read_text(encoding="utf-8"))
    assert data["library"] == "pyrmathphysstats"
    assert data["functions"]
