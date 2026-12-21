"""
Step 3: stay in the maze

Walk to the edge of the maze and keep going: you walk right off it! Before
every step, the game asks this function whether the square you'd step to is
in the maze at all.

The maze is size squares wide and size squares high. Its columns are
numbered from 0 up to size - 1, and so are its rows. For size 4:

           col 0  1  2  3
    row 0      .  .  .  .
    row 1      .  .  .  .
    row 2      .  .  .  .
    row 3      .  .  .  .

Return True if cell is one of those squares, and False if it isn't.

Right now this always says yes.
"""

from games.maze.model import Cell


def is_inside(cell: Cell, size: int) -> bool:
    # TODO: replace this line.
    return True
