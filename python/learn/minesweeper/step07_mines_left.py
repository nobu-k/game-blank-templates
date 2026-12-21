"""
Step 7: count down the mines

The Mines number at the top of the window says how many mines you still
have to find. It's mine_count, the number of mines on the board, minus the
number of flags. Right now flags don't count.

Count every flag, also the ones that are wrong: the game won't tell you
which ones those are!
"""

from games.minesweeper.model import Board


def mines_left(board: Board, mine_count: int) -> int:
    # TODO: subtract the flags.
    return mine_count
