"""Fleets and shots as text, for tests and for the learner's checks."""

from __future__ import annotations

from typing import Callable

from games.seabattle.model import SIZE, Cell, Direction, Ship

KEY = "\n".join([
    ".  water",
    "a  a square of ship a (b, c and",
    "   so on for the others)",
    "x  a ship square that was hit",
    "o  a shot that missed",
])


def ship(col: int, row: int, length: int, direction: Direction = "across") -> Ship:
    return Ship(Cell(col, row), length, direction)


def cells_of(ship: Ship) -> list[Cell]:
    """The squares of a ship. Worked out here rather than with game.py, so
    that what the checks expect never depends on a learner's code."""
    start, length, direction = ship
    if direction == "across":
        return [Cell(start.col + i, start.row) for i in range(length)]
    return [Cell(start.col, start.row + i) for i in range(length)]


def has(cells, cell) -> bool:
    return any(each[0] == cell[0] and each[1] == cell[1] for each in cells)


def draw_grid(char_at: Callable[[Cell], str]) -> str:
    """The grid with a character for every cell, and numbers along the edges."""
    numbers = range(SIZE)
    lines = ["  " + " ".join(str(number) for number in numbers)]
    for row in numbers:
        lines.append(f"{row} " + " ".join(char_at(Cell(col, row)) for col in numbers))
    return "\n".join(lines)


def draw_sea(fleet, shots=(), marked=()) -> str:
    """Draws a fleet and the shots at it, in the characters of KEY, and the
    marked cells as *."""

    def char_at(cell: Cell) -> str:
        if has(marked, cell):
            return "*"
        index = next((index for index, each in enumerate(fleet) if has(cells_of(each), cell)), -1)
        if index == -1:
            return "o" if has(shots, cell) else "."
        return "x" if has(shots, cell) else "abcdefghij"[index]

    return draw_grid(char_at)


def draw_cells(cells) -> str:
    """Draws only where the cells are, as *."""
    return draw_grid(lambda cell: "*" if has(cells, cell) else ".")


def fleet_problems(fleet) -> list[str]:
    """What is wrong with a fleet: overlapping, touching or off the grid."""
    problems = []
    for index, each in enumerate(fleet):
        cells = cells_of(each)
        if any(col < 0 or row < 0 or col >= SIZE or row >= SIZE for col, row in cells):
            problems.append(f"ship {index + 1} is off the grid")
        for before, other in enumerate(fleet[:index]):
            close = any(abs(cell.col - taken.col) <= 1 and abs(cell.row - taken.row) <= 1 for taken in cells_of(other) for cell in cells)
            if close:
                problems.append(f"ships {before + 1} and {index + 1} touch")
    return problems
