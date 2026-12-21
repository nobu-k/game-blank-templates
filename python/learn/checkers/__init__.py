"""Your Checkers functions. In learning mode the game runs on these."""

from learn.checkers.step01_is_dark_square import is_dark_square
from learn.checkers.step02_start_board import start_board
from learn.checkers.step03_piece_at import piece_at
from learn.checkers.step04_forward_directions import forward_directions
from learn.checkers.step05_simple_moves import simple_moves
from learn.checkers.step06_jumps_from import jumps_from
from learn.checkers.step07_apply_move import apply_move
from learn.checkers.step08_legal_moves import legal_moves
from learn.checkers.step09_winner import winner
from learn.checkers.step10_count_pieces import count_pieces
from learn.checkers.step11_choose_move import choose_move

__all__ = [
    "is_dark_square",
    "start_board",
    "piece_at",
    "forward_directions",
    "simple_moves",
    "jumps_from",
    "apply_move",
    "legal_moves",
    "winner",
    "count_pieces",
    "choose_move",
]
