"""Snakes as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.snake.model import COLS, ROWS, Cell, Snake


def describe_cell(cell) -> str:
    """Cell(col=1, row=2), also for a plain (1, 2)."""
    if isinstance(cell, tuple) and len(cell) == 2:
        return repr(Cell(*cell))
    return repr(cell)


def describe_snake(snake: Snake) -> str:
    """One cell per line, head first, because the order matters."""
    if len(snake) == 0:
        return "an empty list"
    count = f"{len(snake)} {'cell' if len(snake) == 1 else 'cells'}"
    return "\n".join([*(describe_cell(cell) for cell in snake), f"({count}, head first)"])


def draw(snake: Snake, food: Cell | None = None) -> str:
    """Draws the part of the board around the snake, with numbered columns and
    rows. H is the head, o the body, * the food, and X a head on its own body.
    Only for cells on the board."""
    marks: dict[tuple[int, int], str] = {}
    for part in snake[1:]:
        marks[tuple(part)] = "o"
    if food is not None:
        marks[tuple(food)] = "*"
    head = tuple(snake[0])
    marks[head] = "X" if marks.get(head) == "o" else "H"

    cells = [*snake, food] if food is not None else list(snake)
    cols = [cell[0] for cell in cells]
    rows = [cell[1] for cell in cells]
    col_numbers = range(max(min(cols) - 1, 0), min(max(cols) + 1, COLS - 1) + 1)
    row_numbers = range(max(min(rows) - 1, 0), min(max(rows) + 1, ROWS - 1) + 1)
    lines = ["col   " + "".join(f"{col:>3}" for col in col_numbers)]
    for row in row_numbers:
        lines.append(f"row{row:>3}" + "".join(f"{marks.get((col, row), '.'):>3}" for col in col_numbers))
    return "\n".join(lines)
