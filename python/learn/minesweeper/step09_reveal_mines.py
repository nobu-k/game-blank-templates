"""
Step 9: show the mines

When you lose, the game shows you where the mines were. Return a new board
in which every mine is revealed, except the mines under a flag: those were
good guesses, so they keep their flag. All other squares stay as they are.

Right now you see only the mine that went off.
"""

from dataclasses import replace

from games.minesweeper.model import Board


def reveal_mines(board: Board) -> Board:
    # TODO: replace this line.
    return board
