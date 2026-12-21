"""The logic of Peg Solitaire as small functions, in the order in which the
exercises in learn/pegsolitaire/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.pegsolitaire.model import SIZE, Board, Cell


def is_on_board(cell: Cell) -> bool:
    """Whether cell is one of the 33 holes of the cross-shaped board."""
    col, row = cell
    is_in_square = 0 <= col < SIZE and 0 <= row < SIZE
    is_in_middle_columns = 2 <= col <= 4
    is_in_middle_rows = 2 <= row <= 4
    return is_in_square and (is_in_middle_columns or is_in_middle_rows)


def peg_at(board: Board, cell: Cell) -> bool:
    """Whether there is a peg at cell. Cells off the board have none."""
    col, row = cell
    if 0 <= row < len(board) and 0 <= col < len(board[row]):
        return board[row][col]
    return False


def middle_of(from_: Cell, to: Cell) -> Cell:
    """The cell halfway between two others."""
    return Cell((from_.col + to.col) // 2, (from_.row + to.row) // 2)


def can_jump(board: Board, from_: Cell, to: Cell) -> bool:
    """Whether the peg at from_ can jump to to: two holes away in a straight
    line, over a peg, into an empty hole."""
    cols = abs(to.col - from_.col)
    rows = abs(to.row - from_.row)
    is_two_in_line = (cols == 2 and rows == 0) or (cols == 0 and rows == 2)
    if not is_two_in_line:
        return False
    return peg_at(board, from_) and is_on_board(to) and not peg_at(board, to) and peg_at(board, middle_of(from_, to))


def jump(board: Board, from_: Cell, to: Cell) -> Board:
    """The board after the peg at from_ jumps over another one to to."""
    after = [list(pegs) for pegs in board]
    after[from_.row][from_.col] = False
    after[to.row][to.col] = True
    middle = middle_of(from_, to)
    after[middle.row][middle.col] = False
    return after


def jumps_from(board: Board, cell: Cell) -> list[Cell]:
    """The holes the peg at cell can jump to."""
    col, row = cell
    landings = [Cell(col - 2, row), Cell(col + 2, row), Cell(col, row - 2), Cell(col, row + 2)]
    return [to for to in landings if can_jump(board, cell, to)]


def pegs_left(board: Board) -> int:
    """How many pegs are on the board."""
    return sum(sum(pegs) for pegs in board)


def any_jump_left(board: Board) -> bool:
    """Whether any peg on the board can still jump."""
    for row in range(len(board)):
        for col in range(len(board[row])):
            if len(jumps_from(board, Cell(col, row))) > 0:
                return True
    return False


def rating_for(pegs: int, peg_in_center: bool) -> str:
    """A word or two about how well a game went."""
    if pegs == 1 and peg_in_center:
        return "Perfect!"
    if pegs == 1:
        return "Excellent"
    if pegs == 2:
        return "Very good"
    if pegs <= 4:
        return "Good"
    return "Keep trying"


def undo(history: list[Board]) -> list[Board]:
    """The boards without the last one, but never without the first."""
    return history[:-1] if len(history) > 1 else history
