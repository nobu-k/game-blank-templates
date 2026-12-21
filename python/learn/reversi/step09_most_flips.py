"""
Step 9: grab the most discs

The computer on Medium is greedy: it plays the move that flips the most
discs. Return that move for `player`, or None if they have no move. If
several moves flip just as many, return the first of them in the list
from legal_moves.

One way to do it: go through the moves and remember the best one so far
and how many discs it flips. Whenever a move flips more than that, it's
the new best.

Right now this returns the first move in the list, the one nearest the
top, whatever it flips.
"""

from games.reversi.model import Board, Cell, Player
from learn.reversi.step05_flips_for import flips_for
from learn.reversi.step06_legal_moves import legal_moves


def most_flips(board: Board, player: Player) -> Cell | None:
    # TODO: replace these lines.
    moves = legal_moves(board, player)
    return moves[0] if moves else None
