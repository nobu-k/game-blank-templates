"""The steps of Nonogram, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.nonogram.grids import KEY, draw, draw_line, grid_from, line_from
from games.nonogram.model import Cell, Clues
from games.shared.checks import Step, check

KEY_CONTEXT = ("key", KEY)


def show_grid(drawing: str):
    return [("grid (row 0 is the top row)", draw(grid_from(drawing))), KEY_CONTEXT]


def is_list(value) -> bool:
    return isinstance(value, (list, tuple))


def describe_line(line) -> str:
    if not is_list(line):
        return repr(line)
    return draw_line(line) or "an empty list"


def describe_runs(runs) -> str:
    return repr(list(runs)) if is_list(runs) else repr(runs)


def describe_grid(grid) -> str:
    if is_list(grid) and all(is_list(line) for line in grid):
        return draw(grid) or "an empty list"
    return repr(grid)


def draw_corner(symbol) -> str:
    """Draws a 5 × 5 corner of the grid with symbol(col, row) in each square."""
    return "\n".join(" ".join(symbol(col, row) for col in range(5)) for row in range(5))


def is_cell(value) -> bool:
    return is_list(value) and len(value) == 2 and all(isinstance(each, int) for each in value)


def describe_cells(cells) -> str:
    """The cells in a list as #, and how many there are."""
    if not is_list(cells):
        return repr(cells)

    def has(col: int, row: int) -> bool:
        return any(is_cell(cell) and cell[0] == col and cell[1] == row for cell in cells)

    outside = sum(1 for cell in cells if not (is_cell(cell) and 0 <= cell[0] < 5 and 0 <= cell[1] < 5))
    not_drawn = f", {outside} not drawn" if outside > 0 else ""
    return f"{draw_corner(lambda col, row: '#' if has(col, row) else '.')}\n({len(cells)} in the list{not_drawn})"


def describe_clue(clue) -> str:
    return " ".join(str(number) for number in clue) or "0"


def describe_clues(clues: Clues) -> str:
    rows = " | ".join(describe_clue(clue) for clue in clues.rows)
    columns = " | ".join(describe_clue(clue) for clue in clues.columns)
    return f"rows: {rows}\ncolumns: {columns}"


def copy_of(clues: Clues) -> Clues:
    """New lists of the same clues, so each check gets its own."""
    return Clues([list(clue) for clue in clues.rows], [list(clue) for clue in clues.columns])


def numbers(*values):
    """A random that gives these numbers, one after the other, again and again."""
    state = {"next": 0}

    def random():
        value = values[state["next"] % len(values)]
        state["next"] += 1
        return value

    return random


MARKS = """
# . x
. # #
. . #
"""

LINES = """
# # . x
. # . .
x . # #
# . . #
"""

#: A 3 × 3 picture's clues, to compare grids with.
CLUES_3 = Clues(rows=[[2], [1], [3]], columns=[[1, 1], [3], [1]])
#: The clues of two squares on a diagonal, which fit either diagonal.
DIAGONAL = Clues(rows=[[1], [1]], columns=[[1], [1]])


def cell_at_checks(rules):
    def at(col, row, expected):
        cell = Cell(col, row)
        return check(f"cell_at(grid, {cell!r})", lambda: rules.cell_at(grid_from(MARKS), cell), repr(expected), repr, show_grid(MARKS))

    return [
        at(0, 0, "filled"),
        at(2, 0, "crossed"),
        at(2, 1, "filled"),
        at(0, 3, "empty"),
        at(-1, 0, "empty"),
        at(3, 1, "empty"),
    ]


def next_mark_checks(rules):
    return [
        check(f"next_mark({mark!r})", lambda mark=mark: rules.next_mark(mark), repr(following))
        for mark, following in [("empty", "filled"), ("filled", "crossed"), ("crossed", "empty")]
    ]


def row_of_checks(rules):
    return [
        check(f"row_of(grid, {row})", lambda row=row: rules.row_of(grid_from(LINES), row), draw_line(grid_from(LINES)[row]), describe_line, show_grid(LINES))
        for row in [0, 2, 3]
    ]


def column_of_checks(rules):
    return [
        check(f"column_of(grid, {col})", lambda col=col: rules.column_of(grid_from(LINES), col), expected, describe_line, show_grid(LINES))
        for col, expected in [(0, "# . x #"), (1, "# # . ."), (3, "x . # #")]
    ]


def runs_of_checks(rules):
    cases = [("# # . #", [2, 1]), (". . # #", [2]), ("# x # # .", [1, 2]), (". x . .", []), ("# # # # #", [5])]
    return [
        check(f"runs_of(line) for {drawing}", lambda drawing=drawing: rules.runs_of(line_from(drawing)), describe_runs(expected), describe_runs, [("line", drawing), KEY_CONTEXT])
        for drawing, expected in cases
    ]


def line_done_checks(rules):
    cases = [
        ("# # . # .", [2, 1], True),
        ("# . # # .", [2, 1], False),
        ("# # # x #", [3], False),
        ("# . . . .", [1, 1], False),
        (". x . x", [], True),
    ]
    return [
        check(
            f"line_done(line, {clue!r}) for {drawing}",
            lambda drawing=drawing, clue=clue: rules.line_done(line_from(drawing), list(clue)),
            repr(expected),
            repr,
            [("line", drawing), KEY_CONTEXT],
        )
        for drawing, clue, expected in cases
    ]


def is_solved_checks(rules):
    def on(note, drawing, clues, expected):
        return check(
            f"is_solved(grid, clues), {note}",
            lambda: rules.is_solved(grid_from(drawing), copy_of(clues)),
            repr(expected),
            repr,
            [*show_grid(drawing), ("clues", describe_clues(clues))],
        )

    return [
        on("solved, with crosses", "# # x\nx # x\n# # #", CLUES_3, True),
        on("a square missing", "# # .\n. . .\n# # #", CLUES_3, False),
        on("rows right, columns not", ". # #\n. # .\n# # #", CLUES_3, False),
        on("columns right, rows not", "# # #\n. # .\n# # .", CLUES_3, False),
        on("with another answer that fits", ". #\n# .", DIAGONAL, True),
    ]


def paint_line_checks(rules):
    def line(start, end, expected):
        def symbol(col, row):
            if (col, row) == start:
                return "S"
            return "E" if (col, row) == end else "."

        return check(f"paint_line({start!r}, {end!r})", lambda: rules.paint_line(start, end), expected, describe_cells, [("S is start, E is end", draw_corner(symbol))])

    return [
        line(Cell(1, 1), Cell(3, 1), ". . . . .\n. # # # .\n. . . . .\n. . . . .\n. . . . .\n(3 in the list)"),
        line(Cell(3, 2), Cell(0, 2), ". . . . .\n. . . . .\n# # # # .\n. . . . .\n. . . . .\n(4 in the list)"),
        line(Cell(2, 4), Cell(3, 1), ". . . . .\n. . # . .\n. . # . .\n. . # . .\n. . # . .\n(4 in the list)"),
        line(Cell(0, 0), Cell(4, 1), "# # # # #\n. . . . .\n. . . . .\n. . . . .\n. . . . .\n(5 in the list)"),
        line(Cell(2, 2), Cell(2, 2), ". . . . .\n. . . . .\n. . # . .\n. . . . .\n. . . . .\n(1 in the list)"),
    ]


def random_picture_checks(rules):
    def make(size, values, expected):
        """A check with its own random(), giving values over and over."""
        gives = values if len(values) > 3 else values + values
        about = f"{', '.join(str(value) for value in gives)}, …" if len(values) > 1 else str(values[0])
        return check(
            f"random_picture({size}, random), where random() gives {about}",
            lambda: rules.random_picture(size, numbers(*values)),
            expected,
            describe_grid,
            [KEY_CONTEXT],
        )

    return [
        make(3, [0], "# # #\n# # #\n# # #"),
        make(2, [0.6], ". .\n. ."),
        make(2, [0.1, 0.7, 0.5, 0.65], "# .\n# ."),
        make(4, [0.2, 0.8, 0.5], "# . # #\n. # # .\n# # . #\n# . # #"),
    ]


STEPS = [
    Step("cell_at", "step01_cell_at.py", "Find the mark in a square of the grid.",
         "grid[cell.row] is the row, and grid[cell.row][cell.col] the mark in it. Before you look it up, check "
         "0 <= cell.row < len(grid), and then 0 <= cell.col < len(grid[cell.row]). If either isn't so, return 'empty'.",
         "Click some squares: they fill in. Filled squares that touch join up. Clicking again does nothing yet, "
         "but right-clicking crosses a square out.",
         cell_at_checks),
    Step("next_mark", "step02_next_mark.py", "Go round from empty to filled to crossed out, and back to empty.",
         "Two ifs: if mark == 'empty': return 'filled'. Then one more for 'filled'. Whatever is left is 'crossed', "
         "which goes back to 'empty'.",
         "Click a square a few times: filled, crossed out, empty, and round again. Right-click goes straight to a cross.",
         next_mark_checks),
    Step("row_of", "step03_row_of.py", "Take one row out of the grid.",
         "The grid is a list of rows, so this takes one line of code.",
         "Numbers appear beside the rows. For now, each one counts the filled squares in that row of the hidden picture.",
         row_of_checks),
    Step("column_of", "step04_column_of.py", "Take one column out of the grid.",
         "A list comprehension makes a new list: [... for line in grid] goes through the rows. For each row, "
         "take the mark in column col: line[col].",
         "Numbers appear above the columns too. Each square now has a number for its row and one for its column. "
         "Can you fill in the picture?",
         column_of_checks),
    Step("runs_of", "step05_runs_of.py", "List the lengths of the runs of filled squares in a line.",
         "Follow the plan at the top of the file. If [2, 1] comes out as [2], the last run is missing: that’s "
         "point 3. If you get [0, 2, 0, 1], append only runs that are more than 0.",
         "The numbers are real clues now: 2 1 means a run of 2 filled squares, then at least one gap, then a run "
         "of 1. This is a nonogram! Try a 10 × 10 picture.",
         runs_of_checks),
    Step("line_done", "step06_line_done.py", "Tell whether the runs of a line match its clue.",
         "runs_of(line) gives a list, and clue is a list too. runs_of(line) == clue is True or False, and you "
         "can return that.",
         "Fill a row so it matches its numbers: they turn grey. Add a square too many and they light up again.",
         line_done_checks),
    Step("is_solved", "step07_is_solved.py", "Tell whether every row and every column matches its clue.",
         "for row, clue in enumerate(clues.rows): goes through the rows’ clues, with the row number. If not "
         "line_done(row_of(grid, row), clue), return False. Do the same for the columns, and return True after "
         "both loops. Or use all() twice and put them together with and.",
         "Solve a picture: it appears in color and the clock stops. The game keeps your best time for each size.",
         is_solved_checks),
    Step("paint_line", "step08_paint_line.py", "List the cells of a straight line from one cell to another.",
         "If abs(end.col - start.col) >= abs(end.row - start.row), loop with for col in range(min(start.col, "
         "end.col), max(start.col, end.col) + 1): and append Cell(col, start.row) for each. If not, do the same "
         "with the rows.",
         "Press on a square and drag along its row or column: every square on the way gets the same mark. Drag "
         "from a filled square to clear or cross out a line.",
         paint_line_checks),
    Step("random_picture", "step09_random_picture.py", "Make a grid of random filled and empty squares.",
         "A list comprehension in a list comprehension: [[... for col in range(size)] for row in range(size)] "
         "makes size rows of size things. Put 'filled' if random() < FILL_CHANCE else 'empty' where the ... is. "
         "Or use two for loops and append.",
         "Pick Random: every New game is a puzzle nobody has seen before. Some fit more than one picture, and then "
         "any of them counts.",
         random_picture_checks),
]
