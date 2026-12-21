"""The steps of Reversi, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.reversi.drawing import board_from, draw
from games.reversi.model import Cell, Direction
from games.shared.checks import Step, check


def fresh(board):
    """A new copy for every check, so that a function that changes the board
    can't spoil the checks after it."""
    return [list(squares) for squares in board]


def on_board(board, cell: Cell | None = None):
    """Shows the board a check is about, with + on the cell it's about."""
    if cell is None:
        return [("board", draw(board))]
    return [("board (+ is the cell)", draw(board, [("+", [cell])]))]


def describe_cell(cell) -> str:
    """A cell the way Python writes it, also when it came back as a plain tuple."""
    if isinstance(cell, tuple) and len(cell) == 2:
        return repr(Cell(*cell))
    return repr(cell)


def describe_cells_on(board, cell: Cell | None = None):
    """The cells drawn as * on the board, and how many the list has."""

    def describe(cells) -> str:
        if not isinstance(cells, (list, tuple)):
            return repr(cells)
        marks = [("*", list(cells))] + ([("+", [cell])] if cell is not None else [])
        noun = "cell" if len(cells) == 1 else "cells"
        return f"{draw(board, marks)}\n({len(cells)} {noun} in the list)"

    return describe


def describe_counts(counts) -> str:
    if isinstance(counts, dict):
        return "{" + f"'yellow': {counts.get('yellow')!r}, 'purple': {counts.get('purple')!r}" + "}"
    return repr(counts)


EMPTY = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

START = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . P Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: The start, with a yellow disc on Cell(col=2, row=3).
START_PLUS_ONE = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y P Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: The start, after yellow played on Cell(col=2, row=3).
START_FLIPPED = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y Y Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: Yellow on Cell(col=2, row=3) has a line to check in every direction.
LINES = board_from("""
. . P . . . . .
Y . P . . . . .
. P P . . . . .
. Y . P P P Y .
. P . P . . . .
. . . . Y . . .
. . . . . . . .
. . . . . . . .
""")

#: Yellow has no move here, purple has three.
BLOCKED = board_from("""
Y Y Y . . . . .
Y P Y . . . . .
Y Y Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

ALL_YELLOW = board_from("""
Y Y Y . . . . .
Y Y Y . . . . .
Y Y Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: Yellow could play on Cell(col=4, row=3), if it were empty.
ONE_ROW = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y P P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: Yellow's first move flips one disc, its second one three.
GREEDY = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. Y P . . . . .
. . . . . . . .
. . . . . . . .
. P P P Y . . .
. . . . . . . .
""")

FULL = board_from("""
Y Y Y Y Y Y Y Y
Y Y Y Y Y Y Y Y
Y Y Y P P Y Y Y
Y Y P P P P Y Y
Y P P P P P P Y
P P P P P P P P
P P P P Y Y P P
P P P P Y Y Y P
""")


def piece_at_checks(rules):
    def find(board, cell, expected):
        return check(f"piece_at(board, {cell!r})", lambda: rules.piece_at(fresh(board), cell), repr(expected), repr, on_board(board))

    return [
        find(LINES, Cell(2, 0), "purple"),
        find(LINES, Cell(0, 1), "yellow"),
        find(LINES, Cell(0, 0), None),
        find(LINES, Cell(8, 3), None),
        find(LINES, Cell(2, -1), None),
        # In Python, board[0][-1] is the last square of the top row, not an error.
        find(FULL, Cell(-1, 0), None),
    ]


def next_cell_checks(rules):
    def step(cell, direction, expected):
        return check(f"next_cell({cell!r}, {direction!r})", lambda: rules.next_cell(cell, direction), repr(expected), describe_cell)

    return [
        step(Cell(3, 4), Direction(1, 0), Cell(4, 4)),
        step(Cell(3, 4), Direction(-1, 1), Cell(2, 5)),
        step(Cell(0, 7), Direction(0, 1), Cell(0, 8)),
    ]


def place_discs_checks(rules):
    def unchanged():
        board = fresh(START)
        rules.place_discs(board, [Cell(5, 4)], "purple")
        return board

    return [
        check(
            "place_discs(board, [Cell(col=2, row=3)], 'yellow')",
            lambda: rules.place_discs(fresh(START), [Cell(2, 3)], "yellow"),
            draw(START_PLUS_ONE),
            draw,
            on_board(START),
        ),
        check(
            "place_discs(board, [Cell(col=2, row=3), Cell(col=3, row=3)], 'yellow')",
            lambda: rules.place_discs(fresh(START), [Cell(2, 3), Cell(3, 3)], "yellow"),
            draw(START_FLIPPED),
            draw,
            on_board(START),
        ),
        check("place_discs(board, [], 'purple')", lambda: rules.place_discs(fresh(START), [], "purple"), draw(START), draw, on_board(START)),
        check("board after place_discs(board, [Cell(col=5, row=4)], 'purple')", unchanged, draw(START), draw, on_board(START)),
    ]


def flips_in_direction_checks(rules):
    def look(cell, direction, expected):
        describe = describe_cells_on(LINES, cell)
        return check(
            f"flips_in_direction(board, {cell!r}, {direction!r}, 'yellow')",
            lambda: rules.flips_in_direction(fresh(LINES), cell, direction, "yellow"),
            describe(expected),
            describe,
            on_board(LINES, cell),
        )

    cell = Cell(2, 3)
    # An empty square ends the line, even with a yellow disc beyond it.
    gap = Cell(3, 1)
    return [
        look(cell, Direction(1, 0), [Cell(3, 3), Cell(4, 3), Cell(5, 3)]),
        look(cell, Direction(1, 1), [Cell(3, 4)]),
        look(cell, Direction(-1, 1), []),
        look(cell, Direction(0, -1), []),
        look(cell, Direction(-1, 0), []),
        look(gap, Direction(-1, 0), []),
    ]


def flips_for_checks(rules):
    def find(board, cell, player, expected):
        describe = describe_cells_on(board, cell)
        return check(
            f"flips_for(board, {cell!r}, {player!r})",
            lambda: rules.flips_for(fresh(board), cell, player),
            describe(expected),
            describe,
            on_board(board, cell),
        )

    return [
        find(LINES, Cell(2, 3), "yellow", [Cell(1, 2), Cell(3, 3), Cell(4, 3), Cell(5, 3), Cell(3, 4)]),
        find(START, Cell(5, 4), "yellow", [Cell(4, 4)]),
        find(START, Cell(2, 3), "yellow", [Cell(3, 3)]),
        find(START, Cell(0, 0), "purple", []),
    ]


def legal_moves_checks(rules):
    def find(board, player, expected):
        describe = describe_cells_on(board)
        return check(f"legal_moves(board, {player!r})", lambda: rules.legal_moves(fresh(board), player), describe(expected), describe, on_board(board))

    return [
        find(START, "yellow", [Cell(3, 2), Cell(2, 3), Cell(5, 4), Cell(4, 5)]),
        find(START, "purple", [Cell(4, 2), Cell(5, 3), Cell(2, 4), Cell(3, 5)]),
        find(ONE_ROW, "yellow", [Cell(5, 3)]),
        find(BLOCKED, "yellow", []),
    ]


def count_discs_checks(rules):
    def count(board, yellow, purple):
        return check(
            "count_discs(board)",
            lambda: rules.count_discs(fresh(board)),
            describe_counts({"yellow": yellow, "purple": purple}),
            describe_counts,
            on_board(board),
        )

    return [count(START, 2, 2), count(LINES, 4, 9), count(FULL, 33, 31), count(EMPTY, 0, 0)]


def next_player_checks(rules):
    def next_turn(board, player, expected):
        return check(f"next_player(board, {player!r})", lambda: rules.next_player(fresh(board), player), repr(expected), repr, on_board(board))

    return [
        next_turn(START, "yellow", "purple"),
        next_turn(BLOCKED, "purple", "purple"),
        next_turn(ALL_YELLOW, "yellow", None),
        next_turn(FULL, "purple", None),
    ]


def most_flips_checks(rules):
    def find(board, player, expected):
        return check(f"most_flips(board, {player!r})", lambda: rules.most_flips(fresh(board), player), repr(expected), describe_cell, on_board(board))

    return [
        find(GREEDY, "yellow", Cell(0, 6)),
        find(LINES, "yellow", Cell(2, 3)),
        find(BLOCKED, "yellow", None),
    ]


def square_value_checks(rules):
    cases = [(Cell(7, 0), 10), (Cell(6, 1), -2), (Cell(0, 6), -2), (Cell(3, 7), 1), (Cell(2, 5), 0)]
    return [check(f"square_value({cell!r})", lambda cell=cell: rules.square_value(cell), repr(value)) for cell, value in cases]


STEPS = [
    Step(
        "piece_at",
        "step01_piece_at.py",
        "Find out what is on a square.",
        "board[row] is a row, and board[row][col] is a square. First check 0 <= cell.row < len(board), and then "
        "0 <= cell.col < len(board[cell.row]). Only when both are True, return board[cell.row][cell.col]. Otherwise return None.",
        "The four discs in the middle appear: yellow discs and purple rings. The dots mark where you may play. "
        "For now that’s every empty square, and clicking does nothing yet.",
        piece_at_checks,
    ),
    Step(
        "next_cell",
        "step02_next_cell.py",
        "Take one step from a cell in a direction.",
        "Return a new Cell, with the column of cell plus the column of direction, and the same for the row: "
        "Cell(col=cell.col + direction.col, row=...)",
        "Press an arrow key: a white frame appears on the board. Press the arrow keys again: it moves from square to square.",
        next_cell_checks,
    ),
    Step(
        "place_discs",
        "step03_place_discs.py",
        "Put a disc of one player on each of some cells.",
        "[list(squares) for squares in board] copies every row. Then a for cell in cells: loop can put the disc in "
        "the copy: copy[cell.row][cell.col] = player.",
        "Click an empty square, or press Enter on it: a disc appears there. The computer answers on the first free "
        "square from the top left. Nothing flips yet.",
        place_discs_checks,
    ),
    Step(
        "flips_in_direction",
        "step04_flips_in_direction.py",
        "Find the discs that a new disc traps in one direction.",
        "Keep the cell you are on in a variable: current = cell. Then for _ in range(7): with "
        "current = next_cell(current, direction) inside walks one step each time round. "
        "Use return inside the loop as soon as you know the answer.",
        "Click the square just left of the upper purple ring in the middle: the ring flips to yellow! Point at a "
        "square to see what a move there would flip. So far, only lines to the right of the new disc flip.",
        flips_in_direction_checks,
    ),
    Step(
        "flips_for",
        "step05_flips_for.py",
        "Find the discs that a new disc traps in all eight directions.",
        "for direction in DIRECTIONS: loops over the directions. If flips is your list, flips.extend(cells) adds "
        "every cell of the list cells to it at once.",
        "Lines flip in every direction now. Find a move that flips discs in two directions at once.",
        flips_for_checks,
    ),
    Step(
        "legal_moves",
        "step06_legal_moves.py",
        "List the empty squares where a player flips something.",
        "Join a second test to the if with and. flips_for(board, Cell(col, row), player) lists the discs a disc "
        "there would flip: how long is that list when nothing flips? len() tells you.",
        "The dots only mark squares where something flips, and you can only play there. The computer plays by the rules too.",
        legal_moves_checks,
    ),
    Step(
        "count_discs",
        "step07_count_discs.py",
        "Count the discs of each player.",
        "Start with counts = {'yellow': 0, 'purple': 0}. Loop over every row, and over every square in it. "
        "counts[square] is the number for the player named in square, so counts[square] += 1 counts one more.",
        "The numbers at the top count the discs. Watch them jump with every move.",
        count_discs_checks,
    ),
    Step(
        "next_player",
        "step08_next_player.py",
        "Find out whose turn it is, or that the game is over.",
        "len(legal_moves(board, other)) > 0 tells you whether the other player has a move. Check the other "
        "player first, then player, and return None last.",
        "Play a game to the end: when nobody can move, the game says who won. A player without a move passes, "
        "and the text under the board says so.",
        next_player_checks,
    ),
    Step(
        "most_flips",
        "step09_most_flips.py",
        "Find the move that flips the most discs.",
        "Before the loop: best = None and best_count = 0. For each move, len(flips_for(board, move, player)) is "
        "how many it flips. If that beats best_count, remember the move and its count.",
        "Choose 1 player and Medium: the computer now flips as many discs as it can each turn. Does that make it good?",
        most_flips_checks,
    ),
    Step(
        "square_value",
        "step10_square_value.py",
        "Tell how much a square is worth.",
        "Write a small helper first, such as def is_edge(n): return n == 0 or n == 7. Then return 10 if "
        "is_edge(cell.col) and is_edge(cell.row), and so on, from the top of the list down.",
        "Choose Hard: the computer grabs corners and stays off the squares next to them. Can you still beat it?",
        square_value_checks,
    ),
]
