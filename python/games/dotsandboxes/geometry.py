"""Where lines are, and how the keyboard moves between them."""

from __future__ import annotations

from games.dotsandboxes.model import Box, Line, Point


def on_board(line, size: int) -> bool:
    """Whether line is one of the lines of a board of size x size boxes."""
    if not isinstance(line, Line) or line.dir not in ("across", "down"):
        return False
    _, col, row = line
    if not all(isinstance(number, int) and not isinstance(number, bool) for number in (col, row)):
        return False
    last_col = size - 1 if line.dir == "across" else size
    last_row = size if line.dir == "across" else size - 1
    return 0 <= col <= last_col and 0 <= row <= last_row


def ends_of(line: Line) -> tuple[Point, Point]:
    """The dots at the two ends of a line, as points."""
    dir, col, row = line
    end = Point(col + 1, row) if dir == "across" else Point(col, row + 1)
    return Point(col, row), end


def boxes_for(size: int) -> list[Box]:
    """Every box of a board, row by row from the top left."""
    return [Box(col, row) for row in range(size) for col in range(size)]


def line_after_key(line: Line, key: str, size: int) -> Line:
    """The line an arrow key ("left", "right", "up" or "down") moves to from
    line. Left and right go to the next line of the same kind. Up and down go
    to the closest line in the row of lines above or below: from a line across
    to a line down, and back. At the edge, line itself."""
    dir, col, row = line
    if key == "left":
        after = Line(dir, col - 1, row)
    elif key == "right":
        after = Line(dir, col + 1, row)
    elif key == "up":
        after = Line("down", col, row - 1) if dir == "across" else Line("across", min(col, size - 1), row)
    else:
        after = Line("down", col, row) if dir == "across" else Line("across", min(col, size - 1), row + 1)
    return after if on_board(after, size) else line
