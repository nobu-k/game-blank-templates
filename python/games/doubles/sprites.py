"""Follows the tiles from one board to the next, so each one can slide to its
new square. The steps only deal in numbers; this works out which tile went
where, the way the rules say they move.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

from games.doubles.model import Board, Cell, Direction


@dataclass(frozen=True)
class Sprite:
    #: Stays the same while the tile is on the board.
    key: int
    value: int
    row: int
    col: int
    #: still: stayed on its square. slid: moved to another. merged: made by two
    #: tiles that met there. gone: one of those two, under the merged one.
    #: added: new on the board.
    kind: str


@dataclass(frozen=True)
class Layout:
    sprites: tuple[Sprite, ...]
    #: The key for the next new tile.
    next_key: int


def is_tile(value) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and value > 0


def rows_of(board) -> list[tuple[int, list]]:
    """The rows of the board with their numbers, leaving out anything that isn't a row."""
    if not isinstance(board, (list, tuple)):
        return []
    return [(index, row) for index, row in enumerate(board) if isinstance(row, (list, tuple))]


def value_at(board, row: int, col: int):
    if 0 <= row < len(board) and isinstance(board[row], (list, tuple)) and 0 <= col < len(board[row]):
        return board[row][col]
    return None


def fresh_layout(board: Board, next_key: int = 0) -> Layout:
    """Every tile on the board, all of them new."""
    sprites = []
    for row, line in rows_of(board):
        for col, value in enumerate(line):
            if is_tile(value):
                sprites.append(Sprite(next_key, value, row, col, "added"))
                next_key += 1
    return Layout(tuple(sprites), next_key)


def match_layout(layout: Layout, board: Board) -> Layout:
    """Keeps the tiles that have the same number on the same square; the rest are new."""
    old = {(sprite.row, sprite.col): sprite for sprite in layout.sprites if sprite.kind != "gone"}
    next_key = layout.next_key
    sprites = []
    for row, line in rows_of(board):
        for col, value in enumerate(line):
            if not is_tile(value):
                continue
            same = old.get((row, col))
            if same is not None and same.value == value:
                sprites.append(replace(same, kind="still"))
            else:
                sprites.append(Sprite(next_key, value, row, col, "added"))
                next_key += 1
    return Layout(tuple(sprites), next_key)


def line_of(direction: Direction, index: int, size: int) -> list[Cell]:
    """The squares of one line of the board, from the edge the tiles slide to."""
    cells = []
    for step in range(size):
        back = size - 1 - step
        if direction == "left":
            cells.append(Cell(index, step))
        elif direction == "right":
            cells.append(Cell(index, back))
        elif direction == "up":
            cells.append(Cell(step, index))
        else:
            cells.append(Cell(back, index))
    return cells


def move_layout(layout: Layout, board: Board, direction: Direction, added: Cell | None) -> Layout:
    """Where the tiles of layout went when they slid direction and made board,
    with a new tile on added. If the boards don't fit together that way, as
    with unfinished steps in learning mode, tiles that stayed put keep their
    place and the rest appear anew."""
    if not isinstance(board, (list, tuple)):
        return match_layout(layout, board)
    size = len(board)
    at = {(sprite.row, sprite.col): sprite for sprite in layout.sprites if sprite.kind != "gone"}

    def value_of(cell: Cell):
        if added is not None and (added.row, added.col) == (cell.row, cell.col):
            return 0
        return value_at(board, cell.row, cell.col)

    next_key = layout.next_key
    sprites = []
    for index in range(size):
        line = line_of(direction, index, size)
        found = [at[(cell.row, cell.col)] for cell in line if (cell.row, cell.col) in at]
        taken = 0
        packed = True
        for cell in line:
            value = value_of(cell)
            if not is_tile(value):
                packed = False
                continue
            first = found[taken] if taken < len(found) else None
            second = found[taken + 1] if taken + 1 < len(found) else None
            if not packed or first is None:
                return match_layout(layout, board)
            if first.value == value:
                kind = "still" if (first.row, first.col) == (cell.row, cell.col) else "slid"
                sprites.append(replace(first, row=cell.row, col=cell.col, kind=kind))
                taken += 1
            elif second is not None and second.value == first.value and first.value * 2 == value:
                sprites.append(replace(first, row=cell.row, col=cell.col, kind="gone"))
                sprites.append(replace(second, row=cell.row, col=cell.col, kind="gone"))
                sprites.append(Sprite(next_key, value, cell.row, cell.col, "merged"))
                next_key += 1
                taken += 2
            else:
                return match_layout(layout, board)
        if taken != len(found):
            return match_layout(layout, board)

    value = value_at(board, added.row, added.col) if added is not None else None
    if added is not None and is_tile(value):
        sprites.append(Sprite(next_key, value, added.row, added.col, "added"))
        next_key += 1
    return Layout(tuple(sprites), next_key)
