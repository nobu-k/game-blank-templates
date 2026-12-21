"""The logic of Dots and Boxes as small functions, in the order in which the
exercises in learn/dotsandboxes/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import math
import random
from dataclasses import replace
from typing import Callable

from games.dotsandboxes.model import Box, GameState, Line, Owners, Point, Scores


def nearest_line(point: Point) -> Line:
    """The line closest to point. The game keeps the point on the board: x and
    y are 0 or more, and less than the number of boxes in a row."""
    across = Line("across", math.floor(point.x), round(point.y))
    down = Line("down", round(point.x), math.floor(point.y))
    return across if abs(point.y - across.row) <= abs(point.x - down.col) else down


def all_lines(size: int) -> list[Line]:
    """Every line on a board of size x size boxes."""
    lines = []
    for row in range(size + 1):
        for col in range(size + 1):
            if col < size:
                lines.append(Line("across", col, row))
            if row < size:
                lines.append(Line("down", col, row))
    return lines


def is_drawn(lines: list[Line], line: Line) -> bool:
    """Whether lines has a line with the same direction, column and row."""
    return line in lines


def sides_drawn(lines: list[Line], box: Box) -> int:
    """How many of the four sides of box are drawn."""
    col, row = box
    sides = [Line("across", col, row), Line("across", col, row + 1), Line("down", col, row), Line("down", col + 1, row)]
    return len([side for side in sides if is_drawn(lines, side)])


def boxes_of(line: Line, size: int) -> list[Box]:
    """The one or two boxes that line is a side of."""
    if line.dir == "across":
        boxes = [Box(line.col, line.row - 1), Box(line.col, line.row)]
    else:
        boxes = [Box(line.col - 1, line.row), Box(line.col, line.row)]
    return [box for box in boxes if 0 <= box.col < size and 0 <= box.row < size]


def completed_by(lines: list[Line], line: Line, size: int) -> list[Box]:
    """The boxes that line completes: those with three sides drawn already."""
    return [box for box in boxes_of(line, size) if sides_drawn(lines, box) == 3]


def draw_line(state: GameState, line: Line) -> GameState:
    """The game after the player whose turn it is draws line. They get every
    box the line completes, and if there is one, they draw again. Otherwise
    it's the other player's turn."""
    boxes = completed_by(state.lines, line, state.size)
    owners = [list(row) for row in state.owners]
    for box in boxes:
        owners[box.row][box.col] = state.turn
    other = "red" if state.turn == "blue" else "blue"
    return replace(state, lines=state.lines + [line], owners=owners, turn=state.turn if boxes else other)


def scores(owners: Owners) -> Scores:
    """How many boxes each player owns."""
    return Scores(
        blue=sum(row.count("blue") for row in owners),
        red=sum(row.count("red") for row in owners),
    )


def is_over(state: GameState) -> bool:
    """Whether the game is over: every line is drawn."""
    return len(state.lines) == len(all_lines(state.size))


def safe_lines(lines: list[Line], size: int) -> list[Line]:
    """The lines that are free and don't draw the third side of any box."""
    return [
        line
        for line in all_lines(size)
        if not is_drawn(lines, line) and all(sides_drawn(lines, box) < 2 for box in boxes_of(line, size))
    ]


def choose_line(state: GameState, random: Callable[[], float] = random.random) -> Line | None:
    """The computer's line on Medium, picked at random from the lines that take
    a box. If there are none, from the safe lines, and if there are none of
    those either, from all free lines. None once every line is drawn."""
    lines, size = state.lines, state.size
    free = [line for line in all_lines(size) if not is_drawn(lines, line)]
    taking = [line for line in free if completed_by(lines, line, size)]
    safe = safe_lines(lines, size)
    choices = taking or safe or free
    if not choices:
        return None
    return choices[int(random() * len(choices))]
