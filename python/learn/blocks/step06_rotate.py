"""
Step 6: turn a piece

A piece turns in its box, a quarter turn clockwise. Turn the box, and every
block in it moves:

        col 0 1 2               col 0 1 2
    row 0   . # .           row 0   . # .
    row 1   # # #    --->   row 1   . # #
    row 2   . . .           row 2   . # .

In a box that is `size` cells wide, the block Cell(col, row) moves to
Cell(size - 1 - row, col). Try it on the left block of the T,
Cell(col=0, row=1): it moves to Cell(col=1, row=0), the top.

BOX_SIZES[piece.shape] is the size of the piece's box: 4 for I, 2 for O
and 3 for the others.

Return a new piece with every block moved like this, and the box where it
was. Right now this returns the piece as it was, so Up and X do nothing.
"""

from dataclasses import replace

from games.blocks.model import BOX_SIZES, Cell, Piece


def rotate(piece: Piece) -> Piece:
    # TODO: turn the blocks.
    return piece
