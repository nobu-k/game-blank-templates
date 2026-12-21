"""Your SameGame functions. In learning mode the game runs on these."""

from learn.samegame.step01_random_color import random_color
from learn.samegame.step02_tile_at import tile_at
from learn.samegame.step03_remove_from_column import remove_from_column
from learn.samegame.step04_neighbors_of import neighbors_of
from learn.samegame.step05_matching_neighbors import matching_neighbors
from learn.samegame.step06_group_at import group_at
from learn.samegame.step07_is_removable import is_removable
from learn.samegame.step08_close_gaps import close_gaps
from learn.samegame.step09_count_tiles import count_tiles
from learn.samegame.step10_group_score import group_score
from learn.samegame.step11_has_moves import has_moves
from learn.samegame.step12_clamp_cell import clamp_cell
from learn.samegame.step13_undo import undo

__all__ = [
    "random_color",
    "tile_at",
    "remove_from_column",
    "neighbors_of",
    "matching_neighbors",
    "group_at",
    "is_removable",
    "close_gaps",
    "count_tiles",
    "group_score",
    "has_moves",
    "clamp_cell",
    "undo",
]
