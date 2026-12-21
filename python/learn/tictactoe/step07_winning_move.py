"""
Step 7: look one move ahead

Return a square where `mark` would get three in a row right away, or None
if there is none:

    X X .        winning_move(board, 'X') is 2
    O O .        winning_move(board, 'O') is 5
    . . .

Try each empty square: put `mark` there and ask `winner` about the new
board. You wrote all the functions you need already.

The computer on Medium asks this twice: first where O can win, and then
where X can win, so that it can block you there. Right now it never finds
a square, so Medium plays at random.
"""

from games.tictactoe.model import Board, Mark
from learn.tictactoe.step01_place_mark import place_mark
from learn.tictactoe.step03_empty_squares import empty_squares
from learn.tictactoe.step05_winner import winner


def winning_move(board: Board, mark: Mark) -> int | None:
    # TODO: replace this line.
    return None
