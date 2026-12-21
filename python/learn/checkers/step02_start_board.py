"""
Step 2: set up the pieces

The board is a list of 8 rows, from the top down. Each row is a list of 8
squares, from left to right. A square holds a piece, or None while it's
empty. A piece says whose it is, and whether it's a king:

    Piece(player='blue', is_king=False)

At the start, each player has 12 pieces on the dark squares of the three
rows on their side: blue at the top and yellow at the bottom. With b for a
blue piece and y for a yellow one:

             col 0 1 2 3 4 5 6 7
    row 0        . b . b . b . b
    row 1        b . b . b . b .
    row 2        . b . b . b . b
    row 3        . . . . . . . .
    row 4        . . . . . . . .
    row 5        y . y . y . y .
    row 6        . y . y . y . y
    row 7        y . y . y . y .

The loops below already build a board, row by row, but they put None on
every square. Change what goes on each square:

  - a blue piece on a dark square in rows 0 to 2,
  - a yellow piece on a dark square in rows 5 to 7,
  - None everywhere else.

Your is_dark_square tells you which squares are dark: the square in
column col of row row is is_dark_square(Cell(col, row)).

Right now the board is empty.
"""

from games.checkers.model import SIZE, Board, Cell, Piece
from learn.checkers.step01_is_dark_square import is_dark_square


def start_board() -> Board:
    board = []
    for row in range(SIZE):
        squares = []
        for col in range(SIZE):
            # TODO: put a piece here on the dark squares of the first and last
            # three rows.
            squares.append(None)
        board.append(squares)
    return board
