"""
Step 1: put a mark on the board

The board is a list of nine squares, row by row from the top left. A
square holds 'X', 'O', or None while it's empty. Its number is its place in
the list:

     0 | 1 | 2
    ---+---+---        board = ['X', None, None,
     3 | 4 | 5                  None, 'O', None,
    ---+---+---                 None, None, None]
     6 | 7 | 8

So board[4] is the center square, and on this board it holds an 'O'.

Return a new board with `mark` on square number `square`. But if that square
already has a mark, return `board` as it is: nobody may take a square
that's taken. Leave `board` itself unchanged in both cases.

Right now this returns `board` as it is, so clicking a square does nothing.
"""

from games.tictactoe.model import Board, Mark


def place_mark(board: Board, square: int, mark: Mark) -> Board:
    # TODO: replace this line.
    return board
