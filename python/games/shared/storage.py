"""Keeps small values, such as best scores, between runs. Never raises."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

PATH = Path.home() / ".classic-games" / "python.json"


def _read() -> dict:
    try:
        return json.loads(PATH.read_text())
    except (OSError, ValueError):
        return {}


def load(key: str, fallback: Any) -> Any:
    return _read().get(key, fallback)


def save(key: str, value: Any) -> None:
    data = _read()
    data[key] = value
    try:
        PATH.parent.mkdir(parents=True, exist_ok=True)
        PATH.write_text(json.dumps(data, indent=2))
    except OSError:
        pass
