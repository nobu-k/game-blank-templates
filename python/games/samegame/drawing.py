"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.samegame.model import Board, Tile


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, each number a color and . an empty cell."""
    rows = [line.split() for line in drawing.strip().splitlines()][::-1]
    next_id = 0
    board = []
    for col in range(len(rows[0])):
        column = []
        for row in rows:
            if row[col] != ".":
                column.append(Tile(next_id, int(row[col])))
                next_id += 1
        board.append(column)
    return board


def draw(board: Board, tiles: list[Tile] | None = None) -> str:
    """Draws a board the way board_from reads it, or just some of its tiles."""
    height = max((len(column) for column in board), default=0)
    lines = []
    for from_top in range(height):
        row = height - 1 - from_top
        cells = []
        for column in board:
            tile = column[row] if row < len(column) else None
            cells.append(str(tile.color) if tile is not None and (tiles is None or tile in tiles) else ".")
        lines.append(" ".join(cells))
    return "\n".join(lines)
