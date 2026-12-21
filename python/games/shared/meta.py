from __future__ import annotations

from dataclasses import dataclass
from typing import Callable

import pygame


@dataclass(frozen=True)
class GameMeta:
    """What the list of games needs to know about a game."""

    title: str
    #: One sentence about how to play.
    blurb: str
    #: Where the game appears in the list, lowest first.
    order: int
    #: Draws a small picture of the game into the given square.
    draw_icon: Callable[[pygame.Surface, pygame.Rect], None] | None = None
