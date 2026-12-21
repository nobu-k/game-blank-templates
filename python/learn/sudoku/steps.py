"""The steps of Sudoku, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.sudoku.grids import draw, grid_from
from games.sudoku.model import Single


def show_grid(grid):
    return [("grid", draw(grid))]


def cell_numbers_drawing() -> str:
    """Every cell's own number, row by row from the top left."""
    lines = []
    for row in range(9):
        cells = [f"{row * 9 + col:2d}" for col in range(9)]
        line = " | ".join(" ".join(cells[start : start + 3]) for start in (0, 3, 6))
        if row in (3, 6):
            lines.append("---------+----------+---------")
        lines.append(line)
    return "\n".join(lines)


CELL_NUMBERS = [("the number of each cell", cell_numbers_drawing())]


# The answers, worked out another way than learners do, to draw what to expect.
def row_number(cell: int) -> int:
    return cell // 9


def col_number(cell: int) -> int:
    return cell % 9


def box_number(cell: int) -> int:
    return cell // 27 * 3 + cell % 9 // 3


EMPTY = [0] * 81

BOX_NUMBERS = [("the box of each cell", draw(EMPTY, lambda _, cell: str(box_number(cell))))]


def is_list(value) -> bool:
    return isinstance(value, (list, tuple))


def describe_digits(digits) -> str:
    """The digits sorted, because their order doesn't matter."""
    if not is_list(digits):
        return repr(digits)
    try:
        return repr(sorted(digits))
    except TypeError:
        return repr(list(digits))


def describe_grid(grid) -> str:
    return draw(grid) if is_list(grid) else repr(grid)


def digit_name(digit) -> str:
    return "empty" if digit == 0 else str(digit)


def describe_changes(before):
    """What changed from before, one cell per line."""

    def describe(after) -> str:
        if not is_list(after):
            return repr(after)
        if len(after) != 81:
            return f"a list of {len(after)} numbers instead of 81"
        changes = [f"cell {cell}: {digit_name(before[cell])} → {digit_name(digit)}" for cell, digit in enumerate(after) if digit != before[cell]]
        return "\n".join(changes) or "nothing changed"

    return describe


def describe_peers_of(cell: int):
    """The listed cells as #, and cell itself as O unless it's listed too."""

    def describe(found) -> str:
        if not is_list(found):
            return repr(found)
        drawing = draw(EMPTY, lambda _, other: "#" if other in found else "O" if other == cell else ".")
        return f"{drawing}\n({len(found)} in the list)"

    return describe


def describe_cells_on(grid):
    """The digits of the listed cells, and dots everywhere else."""

    def describe(found) -> str:
        if not is_list(found):
            return repr(found)
        if len(found) == 0:
            return "an empty list"
        drawing = draw(grid, lambda digit, cell: str(digit) if cell in found else ".")
        return f"{drawing}\n({len(found)} in the list)"

    return describe


PUZZLE = grid_from("""
    . 4 . | 7 . 9 | 1 5 .
    . . . | . 8 . | 7 4 .
    . . . | 5 . 4 | 2 . .
    . . . | . 7 2 | 4 . .
    5 8 1 | . 4 . | 9 2 7
    . . 4 | 9 5 . | . . .
    . . 2 | 6 . 3 | . . .
    . 7 8 | . 9 . | . . .
    . 9 3 | 8 . 7 | . 6 .
""")
SOLVED = grid_from("""
    2 4 6 | 7 3 9 | 1 5 8
    9 3 5 | 2 8 1 | 7 4 6
    8 1 7 | 5 6 4 | 2 9 3
    3 6 9 | 1 7 2 | 4 8 5
    5 8 1 | 3 4 6 | 9 2 7
    7 2 4 | 9 5 8 | 6 3 1
    4 5 2 | 6 1 3 | 8 7 9
    6 7 8 | 4 9 5 | 3 1 2
    1 9 3 | 8 2 7 | 5 6 4
""")


def without(grid, cells):
    return [0 if cell in cells else digit for cell, digit in enumerate(grid)]


ROW_CLASH = grid_from("""
    . 5 . | . . 2 | . 5 .
    . . . | . . . | . . .
    . . 9 | . . . | . . .
    . . . | . . . | . . .
    . . . | . 5 . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
""")
COL_CLASH = grid_from("""
    . . . | . . . | . . .
    . . . | . 3 . | . . .
    . . . | . . . | . . .
    . . . | . . . | 3 . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . 7 . | . 3 . | . . .
""")
BOX_CLASH = grid_from("""
    8 . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | 8 . . | . . .
    . . . | . 1 . | . . .
    . . . | . . 8 | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
""")
THREE_SEVENS = grid_from("""
    7 . . | . . . | . . 7
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    . . . | . . . | . . .
    7 . . | . . . | . . .
""")

#: Solved but for three cells, each with one candidate.
ALMOST = without(SOLVED, [12, 50, 77])
#: Four cells that could swap two digits either way, so none has one candidate.
STUCK = without(SOLVED, [22, 23, 40, 41])
#: 1 and 3 fit in the first empty cell, cell 10, but only 3 leads to a solution.
GUESS = grid_from("""
    2 4 6 | 7 3 9 | 1 5 8
    9 . 5 | 2 8 . | 7 4 6
    8 . 7 | 5 6 . | . 9 3
    3 6 9 | 1 7 2 | 4 8 5
    5 8 1 | 3 . 6 | 9 2 7
    7 2 4 | 9 5 8 | 6 3 1
    4 5 2 | 6 1 3 | 8 7 9
    6 7 8 | 4 9 . | 3 1 .
    1 . 3 | 8 2 7 | 5 6 4
""")
#: No digit fits in the first empty cell, nor in the other one.
NO_WAY = [2 if cell == 1 else digit for cell, digit in enumerate(without(SOLVED, [0, 46]))]
SWAPPED = [SOLVED[1] if cell == 0 else SOLVED[0] if cell == 1 else digit for cell, digit in enumerate(SOLVED)]
FEW_GAPS = without(SOLVED, [0, 40, 80])

# Every call gets its own copy of a grid, so a function that changes the grid
# it gets can't spoil the checks after it.


def row_of_checks(rules):
    return [check(f"row_of({cell})", lambda cell=cell: rules.row_of(cell), str(row_number(cell)), repr, CELL_NUMBERS) for cell in [0, 8, 9, 40, 80]]


def col_of_checks(rules):
    return [check(f"col_of({cell})", lambda cell=cell: rules.col_of(cell), str(col_number(cell)), repr, CELL_NUMBERS) for cell in [0, 8, 13, 40, 80]]


def box_of_checks(rules):
    return [check(f"box_of({cell})", lambda cell=cell: rules.box_of(cell), str(box_number(cell)), repr, CELL_NUMBERS + BOX_NUMBERS) for cell in [0, 26, 30, 33, 60]]


def set_value_checks(rules):
    def change(cell, value, expected):
        return check(f"set_value(grid, {cell}, {value})", lambda: rules.set_value(list(PUZZLE), cell, value), expected, describe_changes(PUZZLE), show_grid(PUZZLE))

    def unchanged():
        grid = list(PUZZLE)
        rules.set_value(grid, 2, 6)
        return grid

    return [
        change(0, 2, "cell 0: empty → 2"),
        change(80, 4, "cell 80: empty → 4"),
        change(1, 0, "cell 1: 4 → empty"),
        check("grid after set_value(grid, 2, 6)", unchanged, "nothing changed", describe_changes(PUZZLE), show_grid(PUZZLE)),
    ]


def toggle_mark_checks(rules):
    def toggle(marks, digit, expected):
        return check(f"toggle_mark({marks!r}, {digit})", lambda: rules.toggle_mark(list(marks), digit), describe_digits(expected), describe_digits)

    def unchanged(digit):
        def run():
            marks = [1, 8]
            rules.toggle_mark(marks, digit)
            return marks

        return check(f"marks after toggle_mark(marks, {digit}), where marks is [1, 8]", run, "[1, 8]", describe_digits)

    return [
        toggle([2, 7], 5, [2, 5, 7]),
        toggle([2, 7], 7, [2]),
        toggle([], 9, [9]),
        unchanged(4),
        unchanged(8),
    ]


def peers_checks(rules):
    def find(cell):
        expected = [other for other in range(81) if other != cell and (row_number(other) == row_number(cell) or col_number(other) == col_number(cell) or box_number(other) == box_number(cell))]
        return check(f"peers({cell})", lambda: rules.peers(cell), describe_peers_of(cell)(expected), describe_peers_of(cell))

    return [find(cell) for cell in [0, 40, 80, 15]]


def conflicts_checks(rules):
    def find(grid, expected):
        return check("conflicts(grid)", lambda: rules.conflicts(list(grid)), describe_cells_on(grid)(expected), describe_cells_on(grid), show_grid(grid))

    return [
        find(ROW_CLASH, [1, 7]),
        find(COL_CLASH, [13, 76]),
        find(BOX_CLASH, [30, 50]),
        find(THREE_SEVENS, [0, 8, 72]),
        find(PUZZLE, []),
    ]


def candidates_checks(rules):
    def find(grid, cell, expected):
        return check(f"candidates(grid, {cell})", lambda: rules.candidates(list(grid), cell), describe_digits(expected), describe_digits, show_grid(grid))

    return [
        find(PUZZLE, 0, [2, 3, 6, 8]),
        find(PUZZLE, 39, [3]),
        find(PUZZLE, 9, [1, 2, 3, 6, 9]),
        find(EMPTY, 40, [1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ]


def single_candidate_checks(rules):
    def find(grid, expected):
        return check("single_candidate(grid)", lambda: rules.single_candidate(list(grid)), repr(expected), repr, show_grid(grid))

    return [
        find(ALMOST, Single(cell=12, digit=2)),
        find(PUZZLE, Single(cell=2, digit=6)),
        find(STUCK, None),
        find(EMPTY, None),
    ]


def is_solved_checks(rules):
    def on(grid, note, expected):
        return check(f"is_solved(grid), {note}", lambda: rules.is_solved(list(grid)), repr(expected), repr, show_grid(grid))

    return [
        on(SOLVED, "a solved grid", True),
        on(without(SOLVED, [40]), "one empty cell", False),
        on(SWAPPED, "full, with two digits swapped", False),
        on(EMPTY, "an empty grid", False),
    ]


def solve_checks(rules):
    def on(grid, note, expected):
        return check(f"solve(grid), {note}", lambda: rules.solve(list(grid)), describe_grid(expected), describe_grid, show_grid(grid))

    def unchanged():
        grid = list(FEW_GAPS)
        rules.solve(grid)
        return grid

    return [
        on(FEW_GAPS, "three empty cells", SOLVED),
        on(GUESS, "where the first guess is wrong", SOLVED),
        on(SOLVED, "already full", SOLVED),
        on(NO_WAY, "where nothing fits in the top left cell", None),
        check("grid after solve(grid)", unchanged, describe_grid(FEW_GAPS), describe_grid, show_grid(FEW_GAPS)),
    ]


STEPS = [
    Step("row_of", "step01_row_of.py", "Work out which row a cell is in.",
         "// divides and rounds down: 13 // 9 is 1, so cell 13 is in row 1. A plain / would give 1.444…",
         "Click a cell, or move around with the arrow keys: its whole row lights up.", row_of_checks),
    Step("col_of", "step02_col_of.py", "Work out which column a cell is in.",
         "The % operator gives what is left over after dividing: 13 % 9 is 4, because 13 is one 9 and 4 more.",
         "Click a cell: its column lights up as well as its row.", col_of_checks),
    Step("box_of", "step03_box_of.py", "Work out which 3 × 3 box a cell is in.",
         "row_of(cell) // 3 is the band of boxes, from 0 at the top to 2 at the bottom. col_of(cell) // 3 is the box within the band, from 0 on the left to 2 on the right.",
         "Click a cell: its box lights up too. Its digit may appear only once in all that light.", box_of_checks),
    Step("set_value", "step04_set_value.py", "Write a digit into a copy of the grid.",
         "new_grid = list(grid) makes a copy. Change new_grid[cell], then return new_grid.",
         "Click an empty cell and type a digit, or click one of the digits beside the grid. Backspace, 0 or Erase empties the cell again. The digits of the puzzle stay put.",
         set_value_checks),
    Step("toggle_mark", "step05_toggle_mark.py", "Add a pencil mark, or take it out if it’s there already.",
         "digit in marks tells you whether it’s there. [mark for mark in marks if mark != digit] makes a list without it, and marks + [digit] a list with it added.",
         "Press Pencil (or N), then type digits into an empty cell: they appear small. Type one again to rub it out. Press Pencil again to write big digits.",
         toggle_mark_checks),
    Step("peers", "step06_peers.py", "List the 20 cells that share a row, a column or a box with a cell.",
         "Loop over every cell with for other in range(81). Keep the ones that aren’t cell itself and are in the same row, the same column or the same box: or joins the three tests.",
         "Press Pencil and mark a 4 in a few empty cells of one row. Then press Pencil again and write a 4 in another cell of that row: the pencilled 4s in its row, column and box disappear.",
         peers_checks),
    Step("conflicts", "step07_conflicts.py", "Find the cells whose digit is repeated in their row, column or box.",
         "Loop over the cells and skip the empty ones. any(grid[peer] == grid[cell] for peer in peers(cell)) is True when one of the peers has the same digit.",
         "Write a digit that’s already in the same row, column or box: both turn red and get a red corner. Erase it and the red goes away.",
         conflicts_checks),
    Step("candidates", "step08_candidates.py", "List the digits that none of a cell’s peers holds.",
         "[grid[peer] for peer in peers(cell)] lists the digits around the cell. Keep every digit in range(1, 10) that isn’t in that list: not in and a list comprehension help.",
         "Press Fill marks: every empty cell gets pencil marks for the digits that still fit. A cell with a single mark is a sure thing.",
         candidates_checks),
    Step("single_candidate", "step09_single_candidate.py", "Find the first empty cell where only one digit fits.",
         "In a loop over the cells, skip the ones that aren’t 0 with continue. For the others, digits = candidates(grid, cell), and if len(digits) == 1, return Single(cell, digits[0]). After the loop, return None.",
         "Press Hint: it writes a digit where only one fits, and says where. On Easy, you can press it until the grid is full. The game doesn’t notice yet that it’s solved: that’s the next step.",
         single_candidate_checks),
    Step("is_solved", "step10_is_solved.py", "Tell whether the grid is full and nothing clashes.",
         "0 in grid tells you whether a cell is still empty, and len(conflicts(grid)) how many digits clash. not turns True into False and back.",
         "Finish a puzzle: the clock stops and the game says Solved! On Easy, Hint can finish it for you, but only a puzzle solved without hints counts for Best.",
         is_solved_checks),
    Step("solve", "step11_solve.py", "Fill in the whole grid by trying digits and backtracking.",
         "for digit in candidates(grid, cell): loops over the digits that fit. Check what solve(next_grid) gives with is not None. If you see “ValueError: 0 is not in list”, point 1 is missing; if you see RecursionError, the function calls itself with the same grid again and again.",
         "Press Give up: your solver fills in the rest of the puzzle in a flash, even on Hard.",
         solve_checks),
]
