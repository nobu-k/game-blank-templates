"""
Step 5: open whole areas at once

A square with no mines around it shows no number, and all its neighbors are
safe. So the game reveals them for you. If one of them has no mines around
it either, its neighbors open too, and so on:

    . . . . .                     0 0 0 0 0
    . . . . .                     0 0 1 1 1
    . . . * .        --->         0 0 1 * .
    . . . . .                     1 1 1 . .
    * . . . .                     * . . . .

              reveal_area(board, Cell(col=0, row=0))

(. is a covered square, * a covered mine, and a digit a revealed square
with its number. The game shows 0 as an empty square.)

This is the biggest step. Take your time! One way to do it:

  1. Look up the square at cell. If it's revealed already or has a flag,
     return board as it is.
  2. Reveal it with your reveal from step 1. Keep the new board in a
     variable: result = reveal(board, cell)
  3. If the square has a mine, or count_mines_around isn't 0, return result.
  4. Otherwise, for each neighbor: result = reveal_area(result, neighbor)
  5. Return result.

A function that calls itself is called recursive. What would happen without
the first part of 1?

Right now this reveals only the one square.
"""

from games.minesweeper.model import Board, Cell
from learn.minesweeper.step01_reveal import reveal
from learn.minesweeper.step02_neighbors_of import neighbors_of
from learn.minesweeper.step04_count_mines_around import count_mines_around


def reveal_area(board: Board, cell: Cell) -> Board:
    # TODO: replace this line.
    return reveal(board, cell)
