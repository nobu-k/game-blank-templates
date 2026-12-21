"""
Step 5: take the jumped peg off

Return the board after the peg at from_ jumps to to.

The first line makes a new board: [list(pegs) for pegs in board] copies every
row, so changing after leaves board as it was. That matters, because the game
keeps every old board, for Undo. The next two lines move the peg: the hole at
from_ gets empty, and the one at to gets the peg.

But the peg it jumps over stays where it is. Take it off: find its cell with
middle_of(from_, to), and make that hole empty in after too.
"""

from games.pegsolitaire.model import Board, Cell
from learn.pegsolitaire.step03_middle_of import middle_of


def jump(board: Board, from_: Cell, to: Cell) -> Board:
    after = [list(pegs) for pegs in board]
    after[from_.row][from_.col] = False
    after[to.row][to.col] = True
    # TODO: take the peg in between off the board.
    return after
