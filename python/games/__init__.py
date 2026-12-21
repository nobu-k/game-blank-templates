"""Every folder in games/ whose __init__.py has a META is a game."""

from __future__ import annotations

import importlib
import pkgutil

from games.shared.meta import GameMeta


def all_games() -> list[tuple[str, GameMeta]]:
    """Each game's id (its folder name) and META, easiest first."""
    found = []
    for info in pkgutil.iter_modules(__path__):
        if not info.ispkg or info.name == "shared":
            continue
        meta = getattr(importlib.import_module(f"{__name__}.{info.name}"), "META", None)
        if isinstance(meta, GameMeta):
            found.append((info.name, meta))
    return sorted(found, key=lambda game: game[1].order)
