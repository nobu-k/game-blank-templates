"""
Step 11: think one move ahead

This is the brain of the computer on Medium, and the biggest step. Take
your time!

Right now Medium plays like Easy: it picks any legal move at random, and
so it walks into your jumps. Make it look one move ahead instead. For each
of its moves, it imagines your best answer, and counts the pieces after
it. Then it plays the move where that count is best for it.

  1. Work out `other`, the other player.
  2. Make an empty list `best` for the best moves so far, and a variable
     `best_score` that starts at float('-inf'), lower than any number.
  3. For each `move` in legal_moves(board, player):
       a. `after` is the board after the move: apply_move(board, move).
       b. The score of the move starts at float('inf'), higher than any
          number. For each `reply` in legal_moves(after, other), count
          the pieces on apply_move(after, reply): player's pieces minus
          other's. If that's lower than the score, it's the new score.
          (If other has no reply at all, the score stays at float('inf'):
          that move wins!)
       c. If the score is higher than best_score, start best afresh with
          only this move. If it's equal, add the move to best. Either
          way, best_score becomes the score.
  4. Return a random move from best, as the code below does from moves,
     or None if best is empty.

random() gives a number from 0 up to, but not including, 1, so
int(random() * len(moves)) is a random position in moves.

In the checks, + is where the move starts, * where it ends and x the
piece it captures.
"""

import random

from games.checkers.model import Board, Move, Player
from learn.checkers.step07_apply_move import apply_move
from learn.checkers.step08_legal_moves import legal_moves
from learn.checkers.step10_count_pieces import count_pieces


def choose_move(board: Board, player: Player, random=random.random) -> Move | None:
    # TODO: choose from the best moves only.
    moves = legal_moves(board, player)
    if not moves:
        return None
    return moves[int(random() * len(moves))]
