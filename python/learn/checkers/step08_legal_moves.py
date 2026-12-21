"""
Step 8: jumping is a must

In checkers you can't skip a jump. If any of your pieces can jump, you
have to jump, with one of them. Only when none can jump may you make a
simple move.

The loops below go over every square, and collect the simple moves and
the jumps of all of `player`'s pieces in one list. Change them so that
the function returns only the jumps when there are any, and the simple
moves when there are none.

The game asks this function which moves are allowed: it rings the pieces
that can move, and the computer picks its moves from this list. Right now
you may skip a jump, and so may the computer.
"""

from games.checkers.model import SIZE, Board, Cell, Move, Player
from learn.checkers.step03_piece_at import piece_at
from learn.checkers.step05_simple_moves import simple_moves
from learn.checkers.step06_jumps_from import jumps_from


def legal_moves(board: Board, player: Player) -> list[Move]:
    # TODO: return only the jumps when there are any.
    moves = []
    for row in range(SIZE):
        for col in range(SIZE):
            cell = Cell(col, row)
            piece = piece_at(board, cell)
            if piece is not None and piece.player == player:
                moves.extend(simple_moves(board, cell))
                moves.extend(jumps_from(board, cell))
    return moves
