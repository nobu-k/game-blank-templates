"""Wells and pieces as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.blocks.model import BOX_SIZES, COLS, ROWS, SHAPES, Cell, Piece, Well


def well_from(picture: str) -> Well:
    """A well from a picture of its bottom rows, one line per row, with a
    shape's letter for a block and . for an empty square. The rows above are
    empty:

        well_from('''
            . . . . . . . . . .
            L L L . . . . . I I
        ''')
    """
    lines = [line.split() for line in picture.strip().split("\n")]
    empty = [[None] * COLS for _ in range(ROWS - len(lines))]
    return empty + [[mark if mark in SHAPES else None for mark in line] for line in lines]


def cells_in(piece: Piece) -> list[Cell]:
    """The cells of the well a piece is on. The same as cells_of in game.py."""
    return [Cell(piece.col + col, piece.row + row) for col, row in piece.blocks]


def mark_of(square) -> str:
    if square is None:
        return "."
    return square if square in SHAPES else "?"


def draw_well(well, cells=()) -> str:
    """Draws the bottom of the well, from the row above the highest block, with
    numbered columns and rows. Letters are blocks, . is empty, # marks cells
    (such as a piece's) and ? anything that isn't a shape or None."""
    if not isinstance(well, (list, tuple)):
        return f"not a list of rows, but {well!r}"
    marked = {(cell[0], cell[1]) for cell in cells}

    def is_used(row, index: int) -> bool:
        if not isinstance(row, (list, tuple)):
            return True
        return any(square is not None for square in row) or any(cell[1] == index for cell in cells)

    first_used = next((index for index, row in enumerate(well) if is_used(row, index)), None)
    start = max(len(well) - 3, 0) if first_used is None else max(first_used - 1, 0)

    lines = ["col   " + "".join(f" {col}" for col in range(COLS))]
    if start > 0:
        lines.append(f"(rows 0 to {start - 1} are empty)")
    for index in range(start, len(well)):
        row = well[index]
        label = f"row {index:>2}"
        if not isinstance(row, (list, tuple)):
            lines.append(f"{label} not a row, but {row!r}")
            continue
        marks = "".join(f" {'#' if (col, index) in marked else mark_of(square)}" for col, square in enumerate(row))
        note = "" if len(row) == COLS else f"  ({len(row)} squares, not {COLS})"
        lines.append(f"{label} {marks}{note}")
    if len(well) != ROWS:
        lines.append(f"({len(well)} rows, not {ROWS})")
    return "\n".join(lines)


def describe_cell(cell) -> str:
    """Cell(col=1, row=2), also for a plain (1, 2)."""
    if isinstance(cell, tuple) and len(cell) == 2:
        return repr(Cell(*cell))
    return repr(cell)


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    if not isinstance(cells, (list, tuple)):
        return repr(cells)
    if len(cells) == 0:
        return "an empty list"
    try:
        ordered = sorted(cells, key=lambda cell: (cell[1], cell[0]))
    except (TypeError, IndexError):
        ordered = list(cells)
    return "\n".join(describe_cell(cell) for cell in ordered)


def draw_box(piece: Piece) -> str:
    """A piece's blocks drawn in its box, # for a block."""
    blocks = piece.blocks
    if not isinstance(blocks, (list, tuple)):
        return f"blocks: {blocks!r}"
    size = BOX_SIZES.get(piece.shape, 4)

    def is_in_box(block) -> bool:
        return (
            isinstance(block, tuple)
            and len(block) == 2
            and all(isinstance(number, int) and not isinstance(number, bool) for number in block)
            and 0 <= block[0] < size
            and 0 <= block[1] < size
        )

    if not all(is_in_box(block) for block in blocks):
        return "blocks outside the box:\n" + describe_cells(blocks)
    taken = {(col, row) for col, row in blocks}
    drawing = "\n".join(" ".join("#" if (col, row) in taken else "." for col in range(size)) for row in range(size))
    return drawing if len(blocks) == 4 else f"{drawing}\n({len(blocks)} blocks, not 4)"


def describe_piece(piece) -> str:
    """A piece: its shape, where its box is, and its blocks drawn in the box."""
    if piece is None:
        return "None"
    if not isinstance(piece, Piece):
        return repr(piece)
    return f"{piece.shape} piece at col={piece.col}, row={piece.row}\n{draw_box(piece)}"


def describe_rows(rows) -> str:
    if isinstance(rows, (list, tuple)):
        return repr(list(rows))
    return repr(rows)


def describe_bag(bag) -> str:
    """The bag in the order of SHAPES, because the order doesn't matter."""
    if not isinstance(bag, (list, tuple)):
        return repr(bag)
    return repr(sorted(bag, key=lambda shape: SHAPES.index(shape) if shape in SHAPES else len(SHAPES)))


def describe_draw(draw) -> str:
    if isinstance(draw, tuple) and len(draw) == 2:
        shape, bag = draw
        return f"Draw(shape={shape!r}, bag={describe_bag(bag)})"
    return repr(draw)
