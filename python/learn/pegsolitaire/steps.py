"""The steps of Peg Solitaire, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.pegsolitaire.drawing import board_from, draw, draw_with_numbers
from games.pegsolitaire.model import Cell
from games.shared.checks import Step, check


def on_board(board):
    return [("board (o is a peg, . an empty hole)", draw_with_numbers(board))]


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    return "\n".join(sorted(repr(cell) for cell in cells)) or "an empty list"


# Each check gets its own copy of a board, so one that a step changed by
# mistake can't spoil the checks after it.
START = """
      o o o
      o o o
  o o o o o o o
  o o o . o o o
  o o o o o o o
      o o o
      o o o
"""

MIDDLE = """
      o . o
      o . o
  o o o o . o o
  o . o o o . o
  o o . o o o o
      o o .
      . o o
"""

AFTER_ONE = """
      o o o
      o . o
  o o o . o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
"""

AFTER_TWO = """
      o o o
      o . o
  o . . o o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
"""

ONE_PEG = """
      . . .
      . . .
  . . . . . . .
  . . . . . . .
  . . . . . . o
      . . .
      . . .
"""


def is_on_board_checks(rules):
    def on(cell, expected):
        return check(f"is_on_board({cell!r})", lambda: rules.is_on_board(cell), repr(expected))

    return [
        on(Cell(3, 3), True),
        on(Cell(6, 4), True),
        on(Cell(1, 1), False),
        on(Cell(5, 6), False),
        on(Cell(-1, 3), False),
    ]


def peg_at_checks(rules):
    def look(cell, expected):
        board = board_from(START)
        return check(f"peg_at(board, {cell!r})", lambda: rules.peg_at(board, cell), repr(expected), repr, on_board(board))

    return [
        look(Cell(3, 2), True),
        look(Cell(0, 4), True),
        look(Cell(3, 3), False),
        look(Cell(0, 0), False),
        look(Cell(3, 9), False),
        look(Cell(-1, 3), False),
    ]


def middle_of_checks(rules):
    cases = [
        (Cell(3, 1), Cell(3, 3), Cell(3, 2)),
        (Cell(5, 3), Cell(3, 3), Cell(4, 3)),
        (Cell(2, 4), Cell(4, 4), Cell(3, 4)),
        (Cell(4, 6), Cell(4, 4), Cell(4, 5)),
    ]
    return [
        check(f"middle_of({start!r}, {to!r})", lambda start=start, to=to: rules.middle_of(start, to), repr(expected))
        for start, to, expected in cases
    ]


def can_jump_checks(rules):
    def ask(drawing, start, to, expected, why=""):
        board = board_from(drawing)
        return check(f"can_jump(board, {start!r}, {to!r}){why}", lambda: rules.can_jump(board, start, to), repr(expected), repr, on_board(board))

    return [
        ask(START, Cell(3, 1), Cell(3, 3), True),
        ask(START, Cell(3, 0), Cell(3, 3), False, ", three holes away"),
        ask(MIDDLE, Cell(4, 6), Cell(2, 4), False, ", diagonally"),
        ask(MIDDLE, Cell(3, 2), Cell(3, 0), False, ", with no peg in between"),
        ask(MIDDLE, Cell(2, 4), Cell(2, 6), False, ", from an empty hole"),
    ]


def jump_checks(rules):
    def jump_on(drawing, start, to, expected):
        board = board_from(drawing)
        return check(f"jump(board, {start!r}, {to!r})", lambda: rules.jump(board, start, to), expected, draw, on_board(board))

    def unchanged():
        board = board_from(START)
        rules.jump(board, Cell(3, 1), Cell(3, 3))
        return board

    after_middle = """
      o . o
      o . o
  o o o o o o o
  o . o o . . o
  o o . o . o o
      o o .
      . o o
"""
    return [
        jump_on(START, Cell(3, 1), Cell(3, 3), draw(board_from(AFTER_ONE))),
        jump_on(MIDDLE, Cell(4, 4), Cell(4, 2), draw(board_from(after_middle))),
        check("board after jump(board, Cell(col=3, row=1), Cell(col=3, row=3))", unchanged, draw(board_from(START)), draw),
    ]


def jumps_from_checks(rules):
    def find(drawing, cell, expected):
        board = board_from(drawing)
        return check(f"jumps_from(board, {cell!r})", lambda: rules.jumps_from(board, cell), describe_cells(expected), describe_cells, on_board(board))

    return [
        find(START, Cell(3, 1), [Cell(3, 3)]),
        find(MIDDLE, Cell(3, 3), [Cell(1, 3), Cell(5, 3), Cell(3, 1)]),
        find(MIDDLE, Cell(6, 4), []),
        find(MIDDLE, Cell(1, 3), []),
    ]


def pegs_left_checks(rules):
    def count(drawing, expected):
        board = board_from(drawing)
        return check("pegs_left(board)", lambda: rules.pegs_left(board), repr(expected), repr, on_board(board))

    return [count(START, 32), count(MIDDLE, 25), count(ONE_PEG, 1)]


def any_jump_left_checks(rules):
    def ask(drawing, expected):
        board = board_from(drawing)
        return check("any_jump_left(board)", lambda: rules.any_jump_left(board), repr(expected), repr, on_board(board))

    stuck = """
      . o .
      . . .
  o . . . . . .
  . . . . . . .
  . . . o . . o
      . . .
      . . .
"""
    corner = """
      . . .
      . . .
  . . . . . . .
  . . . o . . .
  . . . . . . .
      . . .
      . o o
"""
    return [ask(START, True), ask(stuck, False), ask(corner, True)]


def rating_for_checks(rules):
    cases = [(1, True, "Perfect!"), (1, False, "Excellent"), (2, True, "Very good"), (4, False, "Good"), (9, False, "Keep trying")]
    return [
        check(f"rating_for({pegs}, {in_center})", lambda pegs=pegs, in_center=in_center: rules.rating_for(pegs, in_center), repr(expected))
        for pegs, in_center, expected in cases
    ]


def undo_checks(rules):
    first = board_from(START)
    second = board_from(AFTER_ONE)
    third = board_from(AFTER_TWO)
    names = {id(first): "start", id(second): "second", id(third): "third"}

    def describe_history(history) -> str:
        return "[" + ", ".join(names.get(id(board), "another board") for board in history) + "]"

    def unchanged():
        history = [first, second, third]
        rules.undo(history)
        return history

    return [
        check("undo([start, second, third])", lambda: rules.undo([first, second, third]), "[start, second]", describe_history),
        check("undo(undo([start, second, third]))", lambda: rules.undo(rules.undo([first, second, third])), "[start]", describe_history),
        check("undo([start])", lambda: rules.undo([first]), "[start]", describe_history),
        check("history after undo(history)", unchanged, "[start, second, third]", describe_history),
    ]


STEPS = [
    Step("is_on_board", "step01_is_on_board.py", "Give the board its cross shape.",
         "Make two more True-or-False values like is_in_square: one for the middle columns (2 <= col <= 4) and one for the "
         "middle rows. Then put the three together with and and or. Parentheses make sure the or goes first.",
         "The board is a cross of 33 holes now. They all look empty: the pegs come next.",
         is_on_board_checks),
    Step("peg_at", "step02_peg_at.py", "Find out whether a hole has a peg in it.",
         "board[row][col] is a hole: the row comes first. First check 0 <= row < len(board). Only then is board[row] a real "
         "row, and you can check 0 <= col < len(board[row]). If either check fails, return False.",
         "The pegs are in! Pick one, then the empty hole: the peg moves there, from anywhere. The real rules come over the next steps.",
         peg_at_checks),
    Step("middle_of", "step03_middle_of.py", "Find the hole between the start and the end of a jump.",
         "Halfway between two numbers is their sum divided by 2. Divide with //, which gives a whole number such as 2, where / "
         "gives 2.0. Do that once for the columns and once for the rows, and return Cell(col, row).",
         "Pick a peg, then point the mouse at the empty hole two holes away, or drag the peg there: the peg in between gets a "
         "cross. That's the peg a jump takes. But the peg still moves anywhere and takes nothing: the rules come next.",
         middle_of_checks),
    Step("can_jump", "step04_can_jump.py", "Allow only real jumps: two holes, straight, over a peg.",
         "abs(x) is x without its minus sign. (cols == 2 and rows == 0) or (cols == 0 and rows == 2) is True for a straight "
         "jump of two holes.",
         "A peg only moves by jumping now: two holes, straight over a peg, into an empty hole. But the peg it jumps over stays "
         "on the board. You'll fix that next.",
         can_jump_checks),
    Step("jump", "step05_jump.py", "Take the peg that was jumped over off the board.",
         "middle = middle_of(from_, to) gives you its cell. Then set after[middle.row][middle.col] to False, the same way as "
         "the line for from_.",
         "Jump: the peg you jump over comes off the board. This is Peg Solitaire! How few pegs can you leave?",
         jump_checks),
    Step("jumps_from", "step06_jumps_from.py", "List the holes a peg can jump to.",
         "The cell two to the left is Cell(col - 2, row). Put it in a list with the other three, then "
         "[to for to in landings if can_jump(board, cell, to)] keeps the ones can_jump allows.",
         "Pick a peg: the holes it can jump to light up. After a jump, the peg stays picked as long as it can jump again, so "
         "you can make a chain of jumps.",
         jumps_from_checks),
    Step("pegs_left", "step07_pegs_left.py", "Count the pegs on the board.",
         "Loop over every row, and over every hole in it, and add 1 for each True. Or use sum(): True counts as 1 and False "
         "as 0, so sum(row) is the number of pegs in a row.",
         "The Pegs number at the top counts down with every jump.",
         pegs_left_checks),
    Step("any_jump_left", "step08_any_jump_left.py", "Find out whether any peg can still jump.",
         "for row in range(len(board)): goes through the rows. Inside it, for col in range(len(board[row])): goes through "
         "the columns. len(jumps_from(board, Cell(col, row))) > 0 is True when that cell has a jump.",
         "Play until no jump is left: the game ends, and Best keeps the fewest pegs you've left.",
         any_jump_left_checks),
    Step("rating_for", "step09_rating_for.py", "Rate a finished game.",
         "A row of if statements, each with its own return, from the best rating down. pegs == 1 and peg_in_center checks "
         "both at once. The last line returns what's left over.",
         "Finish a game: the panel over the board rates it now. One peg in the center is perfect, and it's hard!",
         rating_for_checks),
    Step("undo", "step10_undo.py", "Go back one jump.",
         "history[:-1] is a new list without the last item, and len(history) is how many boards there are.",
         "Make some jumps, then press Undo, or Ctrl+Z: they come back one at a time, all the way to the start. Now go for one "
         "peg in the center!",
         undo_checks),
]
