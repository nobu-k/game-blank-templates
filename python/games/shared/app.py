"""What the runner needs from a game. Each game's app.py has a class App like this."""

from __future__ import annotations

from types import ModuleType

import pygame


class GameApp:
    """A game on the screen.

    `rules` is the module with the game's functions: games/<id>/game.py for the
    finished game, or the learner's learn/<id>/ package. Call every step
    function through it, as in `self.rules.group_at(board, cell)`, never by
    importing game.py directly, so that learning mode can swap it.
    """

    def __init__(self, rules: ModuleType) -> None:
        self.rules = rules

    def handle_event(self, event: pygame.event.Event) -> None:
        """Mouse positions are window coordinates; remember your layout from draw()."""

    def update(self, seconds: float) -> None:
        """Called before every frame with the seconds since the last one."""

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        """Draws the game inside rect."""
