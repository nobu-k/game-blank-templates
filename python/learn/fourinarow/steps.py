"""The steps of Four in a Row, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.fourinarow.drawing import board_from, draw
from games.fourinarow.model import Cell
from games.shared.checks import Step, check

EMPTY = ""

#: Column 0 is full, and column 6 has room for one more.
STACKED = """
Y . . . . . .
R . . . . . R
Y . . . . . Y
R . . . . . R
Y . Y . . . Y
R . R Y . . R
"""

LINES = """
. . . R . . .
. . R Y . . Y
. R Y Y . . Y
R R R R Y . Y
"""

#: Red on top of column 0. Up and to the right of it there is no board, but in
#: Python board[-1] is the bottom row, where red has three that seem to follow on.
TOP_EDGE = """
R . . . . . .
Y . . . . . .
R . . . . . .
Y . . R . . .
R . R Y . . .
Y R Y Y . . .
"""

ACROSS = """
. Y Y Y . . .
. R R R R . .
"""

COLUMN = """
. . . . Y . .
. . . . Y . .
. . . R Y . .
. R R R Y . .
"""

DIAGONAL = """
. . . . Y . .
. . . Y R . .
. . Y R R . .
R Y R Y R . Y
"""

THREES = """
. . R . . . .
. . Y Y Y . .
. R R R Y . .
"""

#: Red can win in column 3, where the disc falls to the bottom.
LANDING = """
. . . . Y Y Y
. . . . R R R
"""

#: No four in a row anywhere.
FULL = """
Y Y R R Y Y R
R R Y Y R R Y
Y Y R R Y Y R
R R Y Y R R Y
Y Y R R Y Y R
R R Y Y R R Y
"""

#: Red to play. A red disc in column 6 makes four across.
RED_CAN_WIN = """
. Y Y R Y Y .
. R Y R R R .
Y Y R R Y Y R
R R Y Y R R Y
Y Y R R Y Y R
R R Y Y R R Y
"""

#: Yellow to play, and yellow had better take column 6.
YELLOW_MUST_BLOCK = """
. Y Y R Y Y .
R R Y R R R .
Y Y R R Y Y R
R R Y Y R R Y
Y Y R R Y Y R
R R Y Y R R Y
"""

#: Yellow to play, and only column 6 has room: right under red's win.
YELLOW_IS_STUCK = """
Y Y R R Y Y .
R R Y R R R .
Y Y R R Y Y .
R R Y Y R R Y
Y Y R R Y Y R
R R Y Y R R Y
"""


def draw_board(board) -> str:
    """A board with column numbers across the top and row numbers down the side."""
    plain = draw(board)
    if not isinstance(board, (list, tuple)):
        return plain
    rows = [f"{row}  {line}" for row, line in enumerate(plain.split("\n"))]
    return "\n".join(["   0 1 2 3 4 5 6", *rows])


def turn_of(drawing: str) -> str:
    """Red begins, so it's red's turn whenever both have played equally often."""
    discs = [disc for row in board_from(drawing) for disc in row]
    return "red" if discs.count("red") == discs.count("yellow") else "yellow"


def on_board(drawing: str, show_turn: bool = False) -> list[tuple[str, str]]:
    """Shows the board a check is about, and whose turn it is there."""
    context = [("board", draw_board(board_from(drawing)))]
    if show_turn:
        context.append(("whose turn", repr(turn_of(drawing))))
    return context


def describe_cell(cell) -> str:
    try:
        return repr(Cell(*cell))
    except TypeError:
        return repr(cell)


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    if not isinstance(cells, (list, tuple)):
        return repr(cells)
    return "\n".join(sorted(describe_cell(cell) for cell in cells)) or "an empty list"


def describe_win(win) -> str:
    disc = getattr(win, "disc", None)
    cells = getattr(win, "cells", None)
    if disc is None or cells is None:
        return repr(win)
    return f"disc: {disc!r}\ncells:\n{describe_cells(cells)}"


def describe_columns(columns) -> str:
    return repr(list(columns)) if isinstance(columns, (list, tuple)) else repr(columns)


def lowest_empty_row_checks(rules):
    def find(drawing, col, expected):
        return check(f"lowest_empty_row(board, {col})", lambda: rules.lowest_empty_row(board_from(drawing), col), repr(expected), repr, on_board(drawing))

    return [find(EMPTY, 3, 5), find(STACKED, 2, 3), find(STACKED, 0, None), find(STACKED, 6, 0)]


def drop_disc_checks(rules):
    def unchanged():
        board = board_from(STACKED)
        rules.drop_disc(board, 6, "yellow")
        return board

    dropped = """
Y . . . . . .
R . . . . . R
Y . . . . . Y
R . R . . . R
Y . Y . . . Y
R . R Y . . R
"""
    return [
        check("drop_disc(board, 3, 'red')", lambda: rules.drop_disc(board_from(EMPTY), 3, "red"), draw_board(board_from(". . . R . . .")), draw_board, on_board(EMPTY)),
        check("drop_disc(board, 2, 'red')", lambda: rules.drop_disc(board_from(STACKED), 2, "red"), draw_board(board_from(dropped)), draw_board, on_board(STACKED)),
        check("drop_disc(board, 0, 'yellow'), where column 0 is full", lambda: rules.drop_disc(board_from(STACKED), 0, "yellow"), draw_board(board_from(STACKED)), draw_board, on_board(STACKED)),
        check("board after drop_disc(board, 6, 'yellow')", unchanged, draw_board(board_from(STACKED)), draw_board, on_board(STACKED)),
    ]


def next_disc_checks(rules):
    cases = [(EMPTY, "red"), (". . . R . . .", "yellow"), (STACKED, "red"), (YELLOW_MUST_BLOCK, "yellow")]
    return [
        check("next_disc(board)", lambda drawing=drawing: rules.next_disc(board_from(drawing)), repr(expected), repr, on_board(drawing))
        for drawing, expected in cases
    ]


def valid_columns_checks(rules):
    cases = [(EMPTY, "[0, 1, 2, 3, 4, 5, 6]"), (STACKED, "[1, 2, 3, 4, 5, 6]"), (RED_CAN_WIN, "[0, 6]"), (FULL, "[]")]
    return [
        check("valid_columns(board)", lambda drawing=drawing: rules.valid_columns(board_from(drawing)), expected, describe_columns, on_board(drawing))
        for drawing, expected in cases
    ]


def line_of_four_checks(rules):
    def walk(drawing, start, direction, expected):
        return check(
            f"line_of_four(board, {start!r}, {direction!r})",
            lambda: rules.line_of_four(board_from(drawing), start, direction),
            describe_cells(expected),
            describe_cells,
            on_board(drawing),
        )

    return [
        walk(LINES, Cell(col=0, row=5), Cell(col=1, row=0), [Cell(col, 5) for col in range(4)]),
        walk(LINES, Cell(col=1, row=5), Cell(col=1, row=0), []),
        walk(LINES, Cell(col=0, row=5), Cell(col=1, row=-1), [Cell(0, 5), Cell(1, 4), Cell(2, 3), Cell(3, 2)]),
        walk(LINES, Cell(col=5, row=0), Cell(col=0, row=1), []),
        walk(LINES, Cell(col=6, row=3), Cell(col=0, row=1), []),
        walk(TOP_EDGE, Cell(col=0, row=0), Cell(col=1, row=-1), []),
    ]


def winner_checks(rules):
    def win(disc, cells):
        return f"disc: {disc!r}\ncells:\n{describe_cells(cells)}"

    cases = [
        (ACROSS, win("red", [Cell(col, 5) for col in (1, 2, 3, 4)])),
        (COLUMN, win("yellow", [Cell(4, row) for row in (2, 3, 4, 5)])),
        (DIAGONAL, win("yellow", [Cell(col, 6 - col) for col in (1, 2, 3, 4)])),
        (THREES, "None"),
        (FULL, "None"),
    ]
    return [
        check("winner(board)", lambda drawing=drawing: rules.winner(board_from(drawing)), expected, describe_win, on_board(drawing))
        for drawing, expected in cases
    ]


def is_full_checks(rules):
    cases = [(EMPTY, False), (STACKED, False), (YELLOW_IS_STUCK, False), (FULL, True)]
    return [
        check("is_full(board)", lambda drawing=drawing: rules.is_full(board_from(drawing)), repr(expected), repr, on_board(drawing))
        for drawing, expected in cases
    ]


def winning_column_checks(rules):
    def find(drawing, disc, expected):
        return check(f"winning_column(board, {disc!r})", lambda: rules.winning_column(board_from(drawing), disc), repr(expected), repr, on_board(drawing))

    return [
        find(THREES, "red", 0),
        find(THREES, "yellow", 1),
        find(LANDING, "red", 3),
        find(LANDING, "yellow", None),
        find(EMPTY, "red", None),
    ]


def minimax_checks(rules):
    def value(drawing, disc, depth, expected):
        return check(
            f"minimax(board, {disc!r}, {depth})",
            lambda: rules.minimax(board_from(drawing), disc, depth),
            repr(expected),
            repr,
            on_board(drawing, show_turn=drawing != FULL),
        )

    return [
        value(RED_CAN_WIN, "red", 1, 1),
        value(YELLOW_MUST_BLOCK, "red", 2, 0),
        value(YELLOW_IS_STUCK, "yellow", 1, 0),
        value(YELLOW_IS_STUCK, "yellow", 2, -1),
        value(FULL, "red", 4, 0),
    ]


STEPS = [
    Step("lowest_empty_row", "step01_lowest_empty_row.py", "Find the row where a dropped disc lands.",
         "range(5, -1, -1) counts down from 5 to 0, so it starts at the bottom row. The first row where board[row][col] is None is the answer. After the loop, return None.",
         "Move the mouse over a column: a faint disc shows at the bottom, where it would land. Clicking does nothing yet.",
         lowest_empty_row_checks),
    Step("drop_disc", "step02_drop_disc.py", "Drop a disc into a column.",
         "[list(row) for row in board] copies every row, so you can change the copy without touching board. Then put the disc into copy[row][col], where row comes from lowest_empty_row. If that's None, return board.",
         "Click a column or press a key from 1 to 7: a disc drops in and lands on top of the others. They're all red for now.",
         drop_disc_checks),
    Step("next_disc", "step03_next_disc.py", "Find out whose turn it is.",
         "row.count('red') counts the red discs in one row. Add that up over every row with for row in board:, and do the same for 'yellow'.",
         "Red and yellow take turns now. Choose 2 players and play both sides. With 1 player, the computer can't find a free column yet.",
         next_disc_checks),
    Step("valid_columns", "step04_valid_columns.py", "List the columns that still have room.",
         "A column has room as long as its top space, board[0][col], is None. Loop over the columns with for col in range(COLS): and append those to a list.",
         "Choose 1 player and Easy: the computer answers each of your discs with a yellow one, in a random column. Nobody wins yet, not even with four in a row.",
         valid_columns_checks),
    Step("line_of_four", "step05_line_of_four.py", "Tell whether four cells in a line hold the same disc.",
         "For step in range(4), the cell step steps away is Cell(start.col + step * direction.col, start.row + step * direction.row). Check that it's on the board before you read board[row][col], and compare what's there with the disc at start.",
         "Get four in a row: they light up. The game still goes on, though.",
         line_of_four_checks),
    Step("winner", "step06_winner.py", "Find who has four in a row, and where.",
         "Loop over the rows with for row in range(ROWS):, and inside that over the columns. For each cell, disc = board[row][col]. If disc isn't None, loop over the directions with for direction in DIRECTIONS:. As soon as line_of_four(board, Cell(col, row), direction) gives four cells, return Win(disc, cells).",
         "Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.",
         winner_checks),
    Step("is_full", "step07_is_full.py", "Tell whether every space has a disc.",
         "You already have a function that lists the columns with room. How long is that list when the board is full? len() tells you.",
         "Fill the board without four in a row: the game ends in a draw, and Draws counts it. One way: choose 2 players and press 1 3 2 4 5 7 6, six times over.",
         is_full_checks),
    Step("winning_column", "step08_winning_column.py", "Find a column that wins at once.",
         "for col in valid_columns(board): loops over the columns with room. drop_disc(board, col, disc) makes the board after that move, and winner tells you whether it has four in a row: it gives None or a Win, and the Win's .disc says whose four they are.",
         "Choose 1 player and Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.",
         winning_column_checks),
    Step("minimax", "step09_minimax.py", "Look a few discs ahead, as if both players play their best.",
         "A list comprehension can collect the results: [minimax(...) for col in valid_columns(board)]. max(results) and min(results) give the highest and the lowest. If max() says its argument is empty, the board was full: check point 2. If the game hangs or you see a RecursionError, check points 1 and 2, and that you pass depth - 1.",
         "Choose Hard and try to beat it. It never leaves you a winning spot right above its disc, and it sets traps of its own.",
         minimax_checks),
]
