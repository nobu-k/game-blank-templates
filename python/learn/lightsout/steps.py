"""The steps of Lights Out, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.lightsout.drawing import board_from, draw
from games.lightsout.model import Cell
from games.shared.checks import Step, check


def on_board(board):
    return [("board (row 0 is the top row)", draw(board))]


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    return "\n".join(sorted(repr(Cell(*cell)) for cell in cells)) or "an empty list"


def describe_presses_on(board):
    """A grid as big as the board with an x on every cell in the list."""

    def describe(cells) -> str:
        cells = [Cell(*cell) for cell in cells]
        blank = [[False for _ in lights] for lights in board]
        return f"{draw(blank, cells)}\n({len(cells)} {'press' if len(cells) == 1 else 'presses'}, at the x)"

    return describe


def numbers(*values):
    """A random that gives these numbers, one after the other, again and again."""
    state = {"next": 0}

    def random():
        value = values[state["next"] % len(values)]
        state["next"] += 1
        return value

    return random


DARK = board_from("""
. . .
. . .
. . .
""")

PLUS = board_from("""
. # .
# # #
. # .
""")

UNEVEN = board_from("""
# . .
# . #
. . .
""")

CORNER = board_from("""
. . .
. . .
. . #
""")


def is_lit_checks(rules):
    def look(cell, expected):
        return check(f"is_lit(board, {cell!r})", lambda: rules.is_lit(UNEVEN, cell), repr(expected), repr, on_board(UNEVEN))

    return [
        look(Cell(0, 0), True),
        look(Cell(0, 1), True),
        look(Cell(1, 0), False),
        look(Cell(2, 1), True),
    ]


def flip_checks(rules):
    def flip_on(cell, expected):
        return check(f"flip(board, {cell!r})", lambda: rules.flip(PLUS, cell), draw(expected), draw, on_board(PLUS))

    def unchanged():
        board = board_from(draw(PLUS))
        rules.flip(board, Cell(1, 1))
        return board

    return [
        flip_on(Cell(0, 1), board_from(". # .\n. # #\n. # .")),
        flip_on(Cell(2, 2), board_from(". # .\n# # #\n. # #")),
        flip_on(Cell(-1, 0), PLUS),
        flip_on(Cell(1, 3), PLUS),
        check("board after flip(board, Cell(col=1, row=1))", unchanged, draw(PLUS), draw),
    ]


def neighbors_of_checks(rules):
    return [
        check("neighbors_of(Cell(col=2, row=1))", lambda: rules.neighbors_of(Cell(2, 1)), describe_cells([Cell(1, 1), Cell(3, 1), Cell(2, 0), Cell(2, 2)]), describe_cells),
        check("neighbors_of(Cell(col=0, row=0))", lambda: rules.neighbors_of(Cell(0, 0)), describe_cells([Cell(-1, 0), Cell(1, 0), Cell(0, -1), Cell(0, 1)]), describe_cells),
    ]


def press_checks(rules):
    def press_on(board, cell, expected):
        return check(f"press(board, {cell!r})", lambda: rules.press(board, cell), expected, draw, on_board(board))

    return [
        press_on(DARK, Cell(1, 1), draw(PLUS)),
        press_on(DARK, Cell(0, 0), "# # .\n# . .\n. . ."),
        press_on(PLUS, Cell(1, 1), draw(DARK)),
        press_on(UNEVEN, Cell(2, 2), "# . .\n# . .\n. # #"),
    ]


def count_lit_checks(rules):
    full = board_from("# # # #\n# # # #\n# # # #\n# # # #")
    return [
        check("count_lit(board)", lambda: rules.count_lit(PLUS), "5", repr, on_board(PLUS)),
        check("count_lit(board)", lambda: rules.count_lit(CORNER), "1", repr, on_board(CORNER)),
        check("count_lit(board)", lambda: rules.count_lit(DARK), "0", repr, on_board(DARK)),
        check("count_lit(board)", lambda: rules.count_lit(full), "16", repr, on_board(full)),
    ]


def is_solved_checks(rules):
    return [
        check("is_solved(board)", lambda: rules.is_solved(DARK), "True", repr, on_board(DARK)),
        check("is_solved(board)", lambda: rules.is_solved(PLUS), "False", repr, on_board(PLUS)),
        check("is_solved(board)", lambda: rules.is_solved(CORNER), "False", repr, on_board(CORNER)),
    ]


def random_puzzle_checks(rules):
    return [
        check("random_puzzle(3, 1, lambda: 0)", lambda: rules.random_puzzle(3, 1, lambda: 0), "# # .\n# . .\n. . .", draw),
        check(
            "random_puzzle(3, 2, random), where random() gives 0.9, 0.1, 0.5 and 0.5",
            lambda: rules.random_puzzle(3, 2, numbers(0.9, 0.1, 0.5, 0.5)),
            ". . #\n# # .\n. # .",
            draw,
        ),
        check(
            "random_puzzle(5, 1, lambda: 0.99)",
            lambda: rules.random_puzzle(5, 1, lambda: 0.99),
            ". . . . .\n. . . . .\n. . . . .\n. . . . #\n. . . # #",
            draw,
        ),
        check("random_puzzle(4, 0, lambda: 0.5)", lambda: rules.random_puzzle(4, 0, lambda: 0.5), ". . . .\n. . . .\n. . . .\n. . . .", draw),
    ]


def chase_hint_checks(rules):
    def chase(board, expected):
        describe = describe_presses_on(board)
        return check("chase_hint(board)", lambda: rules.chase_hint(board), describe(expected), describe, on_board(board))

    top = board_from("# . .\n. . .\n. . .")
    wide = board_from("""
. . . #
. # . .
. . . .
# . . #
""")

    def unchanged():
        board = board_from(draw(top))
        rules.chase_hint(board)
        return board

    return [
        chase(top, [Cell(0, 1), Cell(0, 2), Cell(1, 2)]),
        chase(wide, [Cell(3, 1), Cell(1, 2), Cell(2, 2), Cell(3, 2), Cell(0, 3), Cell(2, 3), Cell(3, 3)]),
        chase(CORNER, []),
        check("board after chase_hint(board)", unchanged, "# . .\n. . .\n. . .", draw),
    ]


STEPS = [
    Step("is_lit", "step01_is_lit.py", "Find out whether a light is on.",
         "board[row] is a row, and board[row][col] is a light in it. Mind the order: the row comes first.",
         "Every light is on now. That is the puzzle until step 7. Pressing does nothing yet: that comes next.",
         is_lit_checks),
    Step("flip", "step02_flip.py", "Switch one light on or off.",
         "[[... for c, lit in enumerate(lights)] for r, lights in enumerate(board)] makes a new board, light by light. "
         "Give back not lit where r == row and c == col, and lit everywhere else. That way, cells off the board need no extra code.",
         "Press some lights: each press switches the light you press, and only that one. Too easy? The next two steps make it a puzzle.",
         flip_checks),
    Step("neighbors_of", "step03_neighbors_of.py", "List the four cells around a cell.",
         "The cell on the left is Cell(col - 1, row). Return a list with that one and three more like it.",
         "Move the mouse over the board: the light under it and its neighbors get a ring. Those are the lights a press should "
         "switch, but a press still switches only one. You'll fix that next.",
         neighbors_of_checks),
    Step("press", "step04_press.py", "Switch a light and its four neighbors.",
         "Start with board = flip(board, cell). Then a for neighbor in neighbors_of(cell): loop visits the four neighbors, "
         "and board = flip(board, neighbor) switches each one. Return board after the loop.",
         "Press a light: it switches with its neighbors. This is Lights Out! Press the same light again and it all switches back.",
         press_checks),
    Step("count_lit", "step05_count_lit.py", "Count the lights that are on.",
         "Loop over every row, and over every light in it, and add 1 for each light that is True. "
         "Or use sum(): True counts as 1 and False as 0, so sum(row) is the number of lights that are on in a row.",
         "The Lights on number at the top counts down as you switch lights off.",
         count_lit_checks),
    Step("is_solved", "step06_is_solved.py", "Find out whether every light is off.",
         "A board is solved when the number of lights that are on is 0. count_lit(board) == 0 is True or False, and you can return that.",
         "Switch every light off: you win, and Best keeps your fewest presses. Too hard? Pick 3 × 3 and press the four corners and the middle.",
         is_solved_checks),
    Step("random_puzzle", "step07_random_puzzle.py", "Make a new puzzle by pressing random lights on a dark board.",
         "int(random() * size) is a random whole number from 0 up to size - 1. for _ in range(presses): repeats the right "
         "number of times. Inside it, write board = press(board, Cell(col, row)).",
         "Press New game: every puzzle is different now, and each one can be solved. Try the other sizes too.",
         random_puzzle_checks),
    Step("chase_hint", "step08_chase_hint.py", "List the presses that chase every light down to the bottom row.",
         "Two for loops, one inside the other: for row in range(len(board) - 1): and for col in range(len(board)):. "
         "Use is_lit(current, Cell(col, row)) to look, and append the cell below to your list before you press it.",
         "Press Hint and press the marked lights, in any order: every light moves down to the bottom row. "
         "Press Hint again for the top-row trick, and once more to finish.",
         chase_hint_checks),
]
