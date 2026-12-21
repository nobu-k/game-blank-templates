"""
Step 7: capture pieces and crown kings

This function makes a move: it returns a new board, with the piece taken
from move.from_ and put on move.to. That part is already done below. Two
rules are missing:

  1. A jump captures the piece it jumps over. When captured isn't None,
     empty that square too.
  2. A piece that reaches the far row becomes a king: row 0 for yellow,
     row 7 (SIZE - 1) for blue. Put a crowned piece on `to` instead:
     Piece(player=piece.player, is_king=True). A king stays a king,
     wherever it goes.

piece is None if no piece stands on from_, so check that it isn't before
you look at piece.player.

The code first copies every row of the board, with
[list(squares) for squares in board], and then only changes the copy.
Keep it that way: board itself must stay as it was, because the computer
tries out moves on boards it needs again afterwards.

Right now pieces that are jumped stay on the board, and nobody is ever
crowned.
"""

from games.checkers.model import SIZE, Board, Move, Piece


def apply_move(board: Board, move: Move) -> Board:
    # TODO: take the captured piece off, and crown a piece on the far row.
    from_, to, captured = move
    after = [list(squares) for squares in board]
    piece = after[from_.row][from_.col]
    after[from_.row][from_.col] = None
    after[to.row][to.col] = piece
    return after
