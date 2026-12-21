"""
Step 10: count the pieces

Return how many pieces each player has on the board, kings included, as
a dict with a number for each player. At the start, that's:

    {'yellow': 12, 'blue': 12}

Look at every square of every row. Empty squares hold None: skip those.

The numbers at the top of the game show this. Right now both are always 0.
"""

from games.checkers.model import Board, PieceCounts


def count_pieces(board: Board) -> PieceCounts:
    # TODO: replace this line.
    return {"yellow": 0, "blue": 0}
