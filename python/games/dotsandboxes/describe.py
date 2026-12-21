"""Words for dots, lines and counts, for the text under the board."""

from __future__ import annotations

from games.dotsandboxes.geometry import ends_of
from games.dotsandboxes.model import Line, Point

COLUMNS = "ABCDEFGH"


def dot_name(point: Point) -> str:
    """Dots are named like on a map: A1 is the top left one, B1 the one beside it."""
    x, y = int(point.x), int(point.y)
    return f"{COLUMNS[x] if 0 <= x < len(COLUMNS) else '?'}{y + 1}"


def line_name(line: Line) -> str:
    """Such as "A1 to B1" for the top left line across."""
    start, end = ends_of(line)
    return f"{dot_name(start)} to {dot_name(end)}"


def box_count(count: int) -> str:
    """Such as "1 box" or "3 boxes"."""
    return f"{count} {'box' if count == 1 else 'boxes'}"


def player_name(player: str) -> str:
    return "Blue" if player == "blue" else "Red"
