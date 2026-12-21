"""
Step 1: move a piece

The well has 10 columns and 20 rows. Column 0 is on the left, and row 0 is
at the top, so rows count down the screen like lines of text.

A piece looks like this:

    Piece(shape='T', blocks=(...), col=3, row=0)

Its four blocks sit in a small square box, and `col` and `row` say where
the box's top left corner is in the well. (You'll meet the blocks in the
next step.)

Return the piece moved `dx` columns to the right and `dy` rows down. A
negative `dx` moves it to the left. The shape and the blocks stay as they
are.

Right now this returns the piece where it was, so nothing falls and the
arrow keys do nothing. A Piece can't be changed once it's made, so make a
new one: Piece(piece.shape, piece.blocks, col, row) with the new col and
row. Or let replace() copy it for you: replace(piece, col=...) is a copy of
the piece with a different col.
"""

from dataclasses import replace

from games.blocks.model import Piece


def move_piece(piece: Piece, dx: int, dy: int) -> Piece:
    # TODO: replace this line.
    return piece
