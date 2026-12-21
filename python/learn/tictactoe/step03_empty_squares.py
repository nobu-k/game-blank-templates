"""
Step 3: find the free squares

Return a list of the numbers of the squares that are still empty, from low
to high. For this board:

    X . O         0 1 2
    . X .         3 4 5        empty_squares(board) is [1, 3, 5, 7, 8]
    O . .         6 7 8

When you play against the computer, it picks one of these squares for its
O. Right now the list is always empty, so the computer can't find a square.
"""

from games.tictactoe.model import Board


def empty_squares(board: Board) -> list[int]:
    # TODO: replace this line.
    return []
