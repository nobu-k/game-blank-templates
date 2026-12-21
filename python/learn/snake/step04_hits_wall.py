"""
Step 4: hit the walls

The game calls this with the cell the snake's head moves to. Return True if
that cell is off the board, which means the snake hits a wall and the game is
over. Return False if the cell is on the board.

The columns go from 0 to COLS - 1, which is 19, and the rows from 0 to
ROWS - 1, which is 14. Write COLS and ROWS rather than 20 and 15: then your
code still works if the board changes size.

Right now the snake glides through the walls and off the board.
"""

from games.snake.model import COLS, ROWS, Cell


def hits_wall(cell: Cell) -> bool:
    # TODO: replace this line.
    return False
