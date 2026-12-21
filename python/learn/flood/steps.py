"""The steps of Flood, in order, with the checks that tell when each one works."""

from __future__ import annotations

import random

from games.flood.drawing import KEY, board_from, draw, draw_cells
from games.flood.model import Cell
from games.shared.checks import Step, check

COLOR_NAMES = ["red", "yellow", "blue", "green", "purple", "white"]


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    return "\n".join(sorted(repr(Cell(*cell)) for cell in cells)) or "an empty list"


def describe_color(color) -> str:
    """Such as "2 (blue)"."""
    is_color = isinstance(color, int) and not isinstance(color, bool) and 0 <= color < len(COLOR_NAMES)
    return f"{color} ({COLOR_NAMES[color]})" if is_color else repr(color)


def describe_region_on(size: int):
    """The cells in the list as # on a grid as big as the board."""
    return lambda cells: f"{draw_cells(size, cells)}\n({len(cells)} in the list)"


def describe_shape(board) -> str:
    """How many rows a board has, and how many squares in each."""
    widths = list(dict.fromkeys(len(squares) for squares in board))
    return f"{len(board)} rows of {' or '.join(str(width) for width in widths) or 'no'} squares"


def on_board(drawing: str):
    return [("board (row 0 is the top row)", draw(board_from(drawing))), ("colors", KEY)]


def board_check(call: str, drawing: str, run, expected: str, describe=repr, extra=()):
    """A check of a call on a board. Each call gets its own copy of the board, so
    a function that changes its board can't spoil the checks after it."""
    return check(call, lambda: run(board_from(drawing)), expected, describe, [*on_board(drawing), *extra])


def unchanged_check(call: str, drawing: str, change):
    """A check that a function leaves the board it gets as it was."""

    def run(board):
        change(board)
        return board

    return board_check(f"board after {call}", drawing, run, draw(board_from(drawing)), draw)


def numbers(*values: float):
    """A random that gives these numbers, one after the other, again and again."""
    position = {"next": 0}

    def random() -> float:
        value = values[position["next"] % len(values)]
        position["next"] += 1
        return value

    return random


SAMPLE = """
0 0 4
2 0 1
3 5 1
"""

PAINTED = """
0 0 1
2 0 1
2 2 1
"""

WINDING = """
0 0 1 2
1 0 0 2
1 1 0 2
2 0 0 0
"""

AHEAD = """
0 1 1 2
0 2 1 2
3 3 1 0
0 0 1 0
"""


def color_at_checks(rules):
    def look(cell, expected):
        return board_check(f"color_at(board, {cell!r})", SAMPLE, lambda board: rules.color_at(board, cell), repr(expected))

    return [look(Cell(0, 0), 0), look(Cell(2, 0), 4), look(Cell(0, 1), 2), look(Cell(1, 2), 5)]


def neighbors_of_checks(rules):
    def around(cell, size, expected):
        return check(f"neighbors_of({cell!r}, {size})", lambda: rules.neighbors_of(cell, size), describe_cells(expected), describe_cells)

    return [
        around(Cell(1, 2), 4, [Cell(1, 1), Cell(0, 2), Cell(2, 2), Cell(1, 3)]),
        around(Cell(0, 0), 4, [Cell(1, 0), Cell(0, 1)]),
        around(Cell(3, 2), 4, [Cell(3, 1), Cell(2, 2), Cell(3, 3)]),
        around(Cell(3, 3), 4, [Cell(3, 2), Cell(2, 3)]),
        around(Cell(0, 0), 1, []),
    ]


def recolor_checks(rules):
    def paint(cells, color, expected):
        return board_check(
            f"recolor(board, cells, {color})", PAINTED, lambda board: rules.recolor(board, cells, color), expected, draw, [("cells", describe_cells(cells))]
        )

    return [
        paint([Cell(0, 0), Cell(1, 0), Cell(1, 1)], 3, "3 3 1\n2 3 1\n2 2 1"),
        paint([Cell(2, 0), Cell(2, 1), Cell(2, 2)], 0, "0 0 0\n2 0 0\n2 2 0"),
        paint([], 5, draw(board_from(PAINTED))),
        unchanged_check("recolor(board, [Cell(col=0, row=0)], 4)", PAINTED, lambda board: rules.recolor(board, [Cell(0, 0)], 4)),
    ]


def region_checks(rules):
    def find(drawing, expected, count):
        size = len(board_from(drawing))
        return board_check("region(board)", drawing, lambda board: rules.region(board), f"{expected}\n({count} in the list)", describe_region_on(size))

    return [
        find(WINDING, "# # . .\n. # # .\n. . # .\n. # # #", 8),
        find("4 4 4\n4 4 4\n4 4 4", "# # #\n# # #\n# # #", 9),
        find("2 2 2\n2 0 2\n2 2 2", "# # #\n# . #\n# # #", 8),
        find("3 1\n1 3", "# .\n. .", 1),
    ]


def is_one_color_checks(rules):
    def on(drawing, expected):
        return board_check("is_one_color(board)", drawing, lambda board: rules.is_one_color(board), repr(expected))

    return [on("2 2\n2 2", True), on("2 2\n2 1", False), on("1 2 2\n2 2 2\n2 2 2", False), on("4", True)]


def moves_left_checks(rules):
    return [
        check(f"moves_left({moves}, {limit})", lambda moves=moves, limit=limit: rules.moves_left(moves, limit), repr(left))
        for moves, limit, left in [(0, 25, 25), (7, 25, 18), (25, 25, 0), (5, 19, 14)]
    ]


def region_size_after_checks(rules):
    def after(color, expected):
        return board_check(f"region_size_after(board, {color})", AHEAD, lambda board: rules.region_size_after(board, color), repr(expected))

    return [
        after(1, 7),
        after(3, 4),
        after(0, 2),
        unchanged_check("region_size_after(board, 1)", AHEAD, lambda board: rules.region_size_after(board, 1)),
    ]


def best_color_checks(rules):
    def best(drawing, expected):
        return board_check("best_color(board)", drawing, lambda board: rules.best_color(board), describe_color(expected), describe_color)

    return [best(AHEAD, 1), best("0 1\n2 0", 1), best("3 0 0\n3 3 0\n2 2 0", 0), best("0 5\n5 5", 5)]


def random_board_checks(rules):
    return [
        check("random_board(2, 6, lambda: 0)", lambda: rules.random_board(2, 6, lambda: 0), "0 0\n0 0", draw),
        check("random_board(2, 3, lambda: 0.99)", lambda: rules.random_board(2, 3, lambda: 0.99), "2 2\n2 2", draw),
        check(
            "random_board(3, 6, random), where random() gives 0, 0.2, 0.4, 0.6, 0.8 and 0.99",
            lambda: rules.random_board(3, 6, numbers(0, 0.2, 0.4, 0.6, 0.8, 0.99)),
            "0 1 2\n3 4 5\n0 1 2",
            draw,
        ),
        check("random_board(14, 6, random.random)", lambda: rules.random_board(14, 6, random.random), "14 rows of 14 squares", describe_shape),
    ]


STEPS = [
    Step("color_at", "step01_color_at.py", "Find the color of a square.",
         "board[row] is a row, and board[row][col] is a square in it. Mind the order: the row comes first.",
         "The board shows its colors, each with its own mark: diagonal stripes, the same in every game until step 9. Picking a color doesn't change the board yet.",
         color_at_checks),
    Step("neighbors_of", "step02_neighbors_of.py", "List the neighbors of a square that are on the board.",
         "The cell on the left is Cell(col - 1, row). Make a list of all four, then keep the ones on the board: col and row must be at least 0 and less than size. A list comprehension with an if does that: [each for each in cells if ...].",
         "The white line around your region now takes in the squares next to the corner that have its color. Picking a color still doesn't change the board: that's next.",
         neighbors_of_checks),
    Step("recolor", "step03_recolor.py", "Paint a list of squares in one color, on a new board.",
         "After result = [list(squares) for squares in board], result is a copy that you may change: result[row][col] = color. Changing board itself would change the board that Restart goes back to.",
         "Pick a color with the buttons, the keys 1 to 6, or by clicking a square: the squares inside the white line take it. But the region never gets past the squares next to the corner. You'll fix that next.",
         recolor_checks),
    Step("region", "step04_region.py", "Find every square connected to the top-left corner by its color.",
         "Two Cells are equal when both their col and their row are equal, so cell in cells tells you whether the list has one like cell. neighbors_of(cell, len(board)) gives you the neighbors, and for neighbor in ...: visit(neighbor) visits them all.",
         "Pick colors one after the other: your region floods across the board, stripe by stripe. This is Flood!",
         region_checks),
    Step("is_one_color", "step05_is_one_color.py", "Find out whether the whole board has one color.",
         "Two for loops, one inside the other, go through every square: for squares in board, then for color in squares. As soon as one has another color than the corner, return False; after the loops, return True. Or count your region: a board has len(board) * len(board) squares.",
         "Fill the whole board: you win, and Best keeps your fewest moves for each size. The small board is quickest.",
         is_one_color_checks),
    Step("moves_left", "step06_moves_left.py", "Work out how many moves are left.",
         "Subtract the moves you made from the limit.",
         "The Left number counts down. Pick two colors again and again, and run out on purpose: then Try again starts the same board over.",
         moves_left_checks),
    Step("region_size_after", "step07_region_size_after.py", "Count the squares your region would have after picking a color.",
         "recolor(board, region(board), color) is the board after the move. Find the region on that board, and return its len().",
         "Point at a color button or at a square: the line under the board says how big your region would grow.",
         region_size_after_checks),
    Step("best_color", "step08_best_color.py", "Find the color that grows your region the most.",
         "for color in range(1, COLORS) goes through the other colors. Use > rather than >= to compare, so that on a tie the lower color stays.",
         "Press Hint: it marks the color that grows your region the most. Follow the hints for a whole game: do they get you there within the moves?",
         best_color_checks),
    Step("random_board", "step09_random_board.py", "Make a board of random colors.",
         "int(random() * colors) is a random color. Two for loops, one inside the other, can append colors to a row and rows to the board. Or put a list comprehension inside another one: [[... for col in range(size)] for row in range(size)].",
         "Press New game: every board is different now. Can you flood one within the moves? Try the other sizes too.",
         random_board_checks),
]
