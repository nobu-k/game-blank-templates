"""
Step 4: press a light

Pressing a light switches it and its neighbors:

    . . .                                     . # .
    . . .   press(board, Cell(col=1, row=1))  # # #
    . . .                               --->  . # .

Right now a press switches only the light itself. Return the board after
the whole press: flip the light at `cell`, then flip each of its neighbors,
one after the other. Each flip starts from the board the one before made:

    board = flip(board, cell)
    board = flip(board, ...)

Giving the name board a new board this way doesn't change the board you
were given: flip makes a new one every time.

neighbors_of gives you the neighbors, and `for neighbor in neighbors:`
goes through a list one by one.
"""

from games.lightsout.model import Board, Cell
from learn.lightsout.step02_flip import flip
from learn.lightsout.step03_neighbors_of import neighbors_of


def press(board: Board, cell: Cell) -> Board:
    # TODO: flip the neighbors too.
    return flip(board, cell)
