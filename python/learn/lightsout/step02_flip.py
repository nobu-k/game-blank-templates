"""
Step 2: switch one light

Return a new board on which the light at `cell` is switched: on becomes
off, and off becomes on. Every other light stays as it was.

    . # .                                    . # .
    # # #   flip(board, Cell(col=0, row=1))  . # #
    . # .                              --->  . # .

Make a new board, and leave `board` itself unchanged: Restart goes back to
the board the game started with.

The cell can also be off the board, such as Cell(col=-1, row=0). Then
nothing is switched: return a board with every light as it was. Watch out:
in Python, row[-1] is the last light of a row, not "nothing".

Right now this returns the board unchanged, so pressing a light does
nothing.

A list comprehension makes a new list from an old one:
[n * 10 for n in [1, 2, 3]] is [10, 20, 30]. enumerate() gives you each
item together with its place in the list:
[i for i, letter in enumerate(["a", "b"])] is [0, 1].
"""

from games.lightsout.model import Board, Cell


def flip(board: Board, cell: Cell) -> Board:
    col, row = cell
    # TODO: replace this line.
    return board
