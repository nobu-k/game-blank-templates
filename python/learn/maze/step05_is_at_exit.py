"""
Step 5: find the way out

You start in the top-left square, and the exit is the bottom-right one, with
the flag. Return True if cell is the exit of a maze size squares wide and
high, and False if it's any other square.

What are the column and row of the bottom-right square? Look at step 3 again
if you're not sure.

Right now this always says no, so reaching the exit does nothing, and the
clock keeps running.
"""

from games.maze.model import Cell


def is_at_exit(cell: Cell, size: int) -> bool:
    # TODO: replace this line.
    return False
