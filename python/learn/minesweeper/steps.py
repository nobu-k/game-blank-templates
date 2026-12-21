"""The steps of Minesweeper, in order, with the checks that tell when each one works."""

from __future__ import annotations

from random import Random

from games.minesweeper.drawing import KEY, board_from, draw, draw_cells
from games.minesweeper.model import Board, Cell
from games.shared.checks import Step, check


def on_board(board: Board):
    return [("board (row 0 is the top row)", draw(board)), ("key", KEY)]


def board_check(call: str, run, expected: str, board: Board):
    """A check of a function that returns a new board."""
    return check(call, run, expected, draw, on_board(board))


def unchanged_check(call: str, change, drawing: str):
    """A check that the board given to a function is the same afterwards."""

    def run():
        board = board_from(drawing)
        change(board)
        return board

    return check(f"board after {call}", run, draw(board_from(drawing)), draw, on_board(board_from(drawing)))


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    return "\n".join(sorted(repr(Cell(*cell)) for cell in cells)) or "an empty list"


def is_on_board(cell: Cell, size: int) -> bool:
    return all(isinstance(value, int) and 0 <= value < size for value in cell)


def describe_mines(size: int, safe_cell: Cell):
    """What is right and wrong about a list of mines."""

    def describe(mines) -> str:
        mines = [Cell(*mine) for mine in mines]
        amount = lambda count: "none" if count == 0 else str(count)  # noqa: E731
        taken = len(mines) - len(set(mines))
        off = len([mine for mine in mines if not is_on_board(mine, size)])
        near = len([mine for mine in mines if abs(mine.col - safe_cell.col) <= 1 and abs(mine.row - safe_cell.row) <= 1])
        return "\n".join(
            [
                f"{len(mines)} mines",
                f"{amount(taken)} on a square that already has one",
                f"{amount(off)} off the board",
                f"{amount(near)} on or next to {safe_cell!r}",
            ]
        )

    return describe


def all_fine(count: int, safe_cell: Cell) -> str:
    """How describe_mines describes a list without mistakes."""
    return "\n".join([f"{count} mines", "none on a square that already has one", "none off the board", f"none on or next to {safe_cell!r}"])


def same_or_different(pair) -> str:
    first, second = pair
    return "the same mines" if describe_cells(first) == describe_cells(second) else "different mines"


PLAIN = """
. . .
. f .
. . .
"""

SCATTERED = board_from("""
* . . .
. . * .
* . . *
. . . .
""")

FIELD = """
. . . . .
. . . . .
. . . * .
. . . . .
* . . . .
"""

FLAGGING = """
* . .
. 1 .
. . f
"""

LOST = """
* 1 . .
1 1 f .
. . . F
X . * .
"""

CHORDABLE = board_from("""
. . . .
. 1 . .
. . F .
. . . .
""")


def reveal_checks(rules):
    board = board_from(PLAIN)

    def at(cell: Cell, expected: str):
        return board_check(f"reveal(board, {cell!r})", lambda: rules.reveal(board, cell), expected, board)

    return [
        at(Cell(1, 0), ". 0 .\n. f .\n. . ."),
        at(Cell(2, 2), ". . .\n. f .\n. . 0"),
        at(Cell(1, 1), ". . .\n. f .\n. . ."),
        unchanged_check("reveal(board, Cell(col=0, row=0))", lambda each: rules.reveal(each, Cell(0, 0)), PLAIN),
    ]


def neighbors_of_checks(rules):
    def around(cell: Cell, size: int, expected: list[Cell]):
        return check(f"neighbors_of({cell!r}, {size})", lambda: rules.neighbors_of(cell, size), describe_cells(expected), describe_cells)

    return [
        around(Cell(4, 2), 9, [Cell(3, 1), Cell(4, 1), Cell(5, 1), Cell(3, 2), Cell(5, 2), Cell(3, 3), Cell(4, 3), Cell(5, 3)]),
        around(Cell(0, 0), 9, [Cell(1, 0), Cell(0, 1), Cell(1, 1)]),
        around(Cell(8, 5), 9, [Cell(7, 4), Cell(8, 4), Cell(7, 5), Cell(7, 6), Cell(8, 6)]),
        around(Cell(15, 15), 16, [Cell(14, 14), Cell(15, 14), Cell(14, 15)]),
    ]


def place_mines_checks(rules):
    center = Cell(4, 4)
    corner = Cell(15, 0)

    def twice(first: int, second: int):
        return [rules.place_mines(9, 10, center, Random(first).random), rules.place_mines(9, 10, center, Random(second).random)]

    return [
        check(
            f"place_mines(9, 10, {center!r}, random)",
            lambda: rules.place_mines(9, 10, center, Random(1).random),
            all_fine(10, center),
            describe_mines(9, center),
        ),
        check(
            f"place_mines(16, 40, {corner!r}, random)",
            lambda: rules.place_mines(16, 40, corner, Random(2).random),
            all_fine(40, corner),
            describe_mines(16, corner),
        ),
        check(
            "place_mines(3, 5, Cell(col=0, row=0), random)",
            lambda: rules.place_mines(3, 5, Cell(0, 0), Random(3).random),
            ". . *\n. . *\n* * *\n(5 in the list)",
            lambda mines: f"{draw_cells(3, mines)}\n({len(mines)} in the list)",
        ),
        check("place_mines(9, 10, ...) twice, with the same random numbers", lambda: twice(4, 4), "the same mines", same_or_different),
        check("place_mines(9, 10, ...) twice, with other random numbers", lambda: twice(5, 6), "different mines", same_or_different),
    ]


def count_mines_around_checks(rules):
    def count(cell: Cell, expected: int):
        return check(f"count_mines_around(board, {cell!r})", lambda: rules.count_mines_around(SCATTERED, cell), repr(expected), repr, on_board(SCATTERED))

    return [count(Cell(1, 1), 3), count(Cell(3, 3), 1), count(Cell(0, 0), 0), count(Cell(1, 3), 1)]


def reveal_area_checks(rules):
    board = board_from(FIELD)
    flagged = board_from(FIELD.replace(". . . . .", ". . . . f", 1))

    def at(on: Board, cell: Cell, expected: str):
        return board_check(f"reveal_area(board, {cell!r})", lambda: rules.reveal_area(on, cell), expected, on)

    return [
        at(board, Cell(0, 0), "0 0 0 0 0\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . ."),
        at(board, Cell(4, 4), ". . . . .\n. . . . .\n. . . * .\n. 1 1 1 1\n* 1 0 0 0"),
        at(board, Cell(2, 1), ". . . . .\n. . 1 . .\n. . . * .\n. . . . .\n* . . . ."),
        at(flagged, Cell(0, 0), "0 0 0 0 f\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . ."),
        at(board, Cell(0, 4), ". . . . .\n. . . . .\n. . . * .\n. . . . .\nX . . . ."),
    ]


def toggle_flag_checks(rules):
    board = board_from(FLAGGING)

    def at(cell: Cell, expected: str):
        return board_check(f"toggle_flag(board, {cell!r})", lambda: rules.toggle_flag(board, cell), expected, board)

    return [
        at(Cell(0, 0), "F . .\n. 1 .\n. . f"),
        at(Cell(2, 2), "* . .\n. 1 .\n. . ."),
        at(Cell(1, 1), "* . .\n. 1 .\n. . f"),
        unchanged_check("toggle_flag(board, Cell(col=1, row=0))", lambda each: rules.toggle_flag(each, Cell(1, 0)), FLAGGING),
    ]


def mines_left_checks(rules):
    def on(drawing: str, expected: int):
        board = board_from(drawing)
        return check("mines_left(board, 3)", lambda: rules.mines_left(board, 3), repr(expected), repr, on_board(board))

    return [
        on("F . . .\n. . * .\n. f . .\n. . . *", 1),
        on("* . . .\n. . * .\n. . . .\n. . . *", 3),
        on("F f . .\n. . F .\n. f . .\n. . . *", -1),
    ]


def is_won_checks(rules):
    def on(drawing: str, expected: bool):
        board = board_from(drawing)
        return check("is_won(board)", lambda: rules.is_won(board), repr(expected), repr, on_board(board))

    return [
        on("* 1 0\n1 1 0\n0 0 0", True),
        on("* 1 0\n1 1 0\n0 0 .", False),
        on("F 1 0\n1 1 0\n0 0 0", True),
        on("* 1 0\n1 1 0\n0 0 f", False),
    ]


def reveal_mines_checks(rules):
    board = board_from(LOST)
    all_flagged = board_from("F 1\n1 1")
    return [
        board_check("reveal_mines(board)", lambda: rules.reveal_mines(board), "X 1 . .\n1 1 f .\n. . . F\nX . X .", board),
        board_check("reveal_mines(board)", lambda: rules.reveal_mines(all_flagged), "F 1\n1 1", all_flagged),
        unchanged_check("reveal_mines(board)", lambda each: rules.reveal_mines(each), LOST),
    ]


def chord_checks(rules):
    unflagged = board_from(". . . .\n. 1 . .\n. . * .\n. . . .")
    wrong = board_from("f . . .\n. 1 . .\n. . * .\n. . . .")

    def at(board: Board, cell: Cell, expected: str):
        return board_check(f"chord(board, {cell!r})", lambda: rules.chord(board, cell), expected, board)

    return [
        at(CHORDABLE, Cell(1, 1), "0 0 0 0\n0 1 1 1\n0 1 F .\n0 1 . ."),
        at(unflagged, Cell(1, 1), ". . . .\n. 1 . .\n. . * .\n. . . ."),
        at(wrong, Cell(1, 1), "f 0 0 0\n0 1 1 1\n0 1 X .\n0 1 . ."),
        at(CHORDABLE, Cell(3, 3), ". . . .\n. 1 . .\n. . F .\n. . . ."),
    ]


STEPS = [
    Step("reveal", "step01_reveal.py", "Reveal the square that was clicked.",
         "for row, squares in enumerate(board) goes over the rows with their numbers, and for col, square in enumerate(squares) over the squares in a row. "
         "Build each new row as a list: for the square at cell, add replace(square, is_revealed=True); add every other square as it is. "
         "A list comprehension inside a list comprehension does it in one go.",
         "Click some squares: they open. They are all empty, because there are no mines yet.", reveal_checks),
    Step("neighbors_of", "step02_neighbors_of.py", "List the up to eight squares around a square.",
         "Two for loops, one inside the other: rows in range(row - 1, row + 2), and columns in range(col - 1, col + 2). "
         "Skip the cell itself, and every cell with a column or row below 0, or not below size. Cell(c, r) makes a cell.",
         "Reveal some squares: each shows how many neighbors it has, 8 in the middle, 5 along an edge and 3 in a corner. "
         "Point at one to see its covered neighbors light up.", neighbors_of_checks),
    Step("place_mines", "step03_place_mines.py", "Pick random squares for the mines, away from the first click.",
         "int(random() * len(free)) is a random position in the list free. free.pop(index) takes the cell at that position out of the list "
         "and gives it to you, ready to append to mines.",
         "Mines hide under the squares now. The first square you reveal is always safe; keep going and you will hit one. "
         "The numbers still count neighbors, not mines. That's next.", place_mines_checks),
    Step("count_mines_around", "step04_count_mines_around.py", "Count the mines around a square.",
         "Go over neighbors_of(cell, len(board)) and count the neighbors for which board[neighbor.row][neighbor.col].is_mine is True: "
         "with a counter that starts at 0, or with the len() of a list comprehension that has an if.",
         "The numbers count mines now: a 2 has two mines among its neighbors. Reveal some squares and work out where a mine has to be.",
         count_mines_around_checks),
    Step("reveal_area", "step05_reveal_area.py", "Open everything around a square that has no mines around it.",
         "In the loop, reveal_area calls itself with the board so far: result = reveal_area(result, neighbor). Every call reveals more, "
         "and a call on a square that is revealed already gives the board back at once. That is what makes it stop.",
         "Reveal a square without a number: the whole area around it opens, up to the numbers at its edge. This is Minesweeper!",
         reveal_area_checks),
    Step("toggle_flag", "step06_toggle_flag.py", "Put a flag on a covered square, or take it away.",
         "It works like reveal in step 1, with replace(square, is_flagged=not square.is_flagged) as the new square. "
         "not turns True into False and False into True.",
         "Right-click a covered square to flag it, or point at it and press F. A flagged square won't open by accident; "
         "right-click again to take the flag away.", toggle_flag_checks),
    Step("mines_left", "step07_mines_left.py", "Count down the mines as you flag them.",
         "Go over every row, and over every square in that row, and count the squares whose is_flagged is True. "
         "Subtract that from mine_count.",
         "The Mines number at the top goes down with every flag. Plant too many and it goes below 0.", mines_left_checks),
    Step("is_won", "step08_is_won.py", "Find out whether the game is won.",
         "all(...) is True when the test inside it is True for every item, as in all(test for squares in board for square in squares). "
         "Or loop over every row and square, and return False as soon as you find a square without a mine that isn't revealed.",
         "Reveal every safe square to win. The timer stops, the mines get their flags and the game keeps your best time for each level.",
         is_won_checks),
    Step("reveal_mines", "step09_reveal_mines.py", "Show where all the mines were.",
         "Two list comprehensions again, as in step 1. This time the test is about the square itself: does it have a mine, and no flag?",
         "Reveal a mine on purpose: now all the mines show. A crossed-out flag was a wrong guess.", reveal_mines_checks),
    Step("chord", "step10_chord.py", "Reveal the other neighbors of a number once its mines are flagged.",
         "Count the flags among neighbors_of(cell, len(board)). If the square is revealed and that count is the same as "
         "count_mines_around(board, cell), call reveal_area on each neighbor, the way reveal_area itself does in step 5.",
         "Flag the mines around a number, then click the number: its other neighbors open at once. Was a flag wrong? "
         "Then it costs you the game.", chord_checks),
]
