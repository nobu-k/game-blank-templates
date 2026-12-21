"""Your Peg Solitaire functions. In learning mode the game runs on these."""

from learn.pegsolitaire.step01_is_on_board import is_on_board
from learn.pegsolitaire.step02_peg_at import peg_at
from learn.pegsolitaire.step03_middle_of import middle_of
from learn.pegsolitaire.step04_can_jump import can_jump
from learn.pegsolitaire.step05_jump import jump
from learn.pegsolitaire.step06_jumps_from import jumps_from
from learn.pegsolitaire.step07_pegs_left import pegs_left
from learn.pegsolitaire.step08_any_jump_left import any_jump_left
from learn.pegsolitaire.step09_rating_for import rating_for
from learn.pegsolitaire.step10_undo import undo

__all__ = [
    "is_on_board",
    "peg_at",
    "middle_of",
    "can_jump",
    "jump",
    "jumps_from",
    "pegs_left",
    "any_jump_left",
    "rating_for",
    "undo",
]
