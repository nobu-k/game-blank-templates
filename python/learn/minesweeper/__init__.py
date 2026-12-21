"""Your Minesweeper functions. In learning mode the game runs on these."""

from learn.minesweeper.step01_reveal import reveal
from learn.minesweeper.step02_neighbors_of import neighbors_of
from learn.minesweeper.step03_place_mines import place_mines
from learn.minesweeper.step04_count_mines_around import count_mines_around
from learn.minesweeper.step05_reveal_area import reveal_area
from learn.minesweeper.step06_toggle_flag import toggle_flag
from learn.minesweeper.step07_mines_left import mines_left
from learn.minesweeper.step08_is_won import is_won
from learn.minesweeper.step09_reveal_mines import reveal_mines
from learn.minesweeper.step10_chord import chord

__all__ = [
    "reveal",
    "neighbors_of",
    "place_mines",
    "count_mines_around",
    "reveal_area",
    "toggle_flag",
    "mines_left",
    "is_won",
    "reveal_mines",
    "chord",
]
