"""Your Reversi functions. In learning mode the game runs on these."""

from learn.reversi.step01_piece_at import piece_at
from learn.reversi.step02_next_cell import next_cell
from learn.reversi.step03_place_discs import place_discs
from learn.reversi.step04_flips_in_direction import flips_in_direction
from learn.reversi.step05_flips_for import flips_for
from learn.reversi.step06_legal_moves import legal_moves
from learn.reversi.step07_count_discs import count_discs
from learn.reversi.step08_next_player import next_player
from learn.reversi.step09_most_flips import most_flips
from learn.reversi.step10_square_value import square_value

__all__ = [
    "piece_at",
    "next_cell",
    "place_discs",
    "flips_in_direction",
    "flips_for",
    "legal_moves",
    "count_discs",
    "next_player",
    "most_flips",
    "square_value",
]
