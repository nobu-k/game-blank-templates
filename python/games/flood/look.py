"""How each color looks, and its name on the screen."""

from __future__ import annotations

from games.shared import theme, ui

NAMES = ["red", "yellow", "blue", "green", "purple", "white"]
#: Each color also has its own mark, so color is never the only cue.
SHAPES = ui.SHAPES_SIX
FILLS = theme.PIECES_SIX


def is_color(color) -> bool:
    return isinstance(color, int) and not isinstance(color, bool) and 0 <= color < len(NAMES)


def fill_of(color) -> tuple[tuple[int, int, int], tuple[int, int, int]]:
    """A color's fill and the ink of its mark. A number that isn't a color is
    a blank square, its ink the same as its fill."""
    return FILLS[color] if is_color(color) else (theme.BOARD_LINE, theme.BOARD_LINE)


def shape_of(color) -> str | None:
    return SHAPES[color] if is_color(color) else None


def color_name(color) -> str:
    return NAMES[color] if is_color(color) else f"color {color}"


def capital_name(color) -> str:
    """Such as "Blue", to start a sentence with."""
    name = color_name(color)
    return name[0].upper() + name[1:]
