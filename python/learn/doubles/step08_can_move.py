"""
Step 8: notice the end of the game

The game is over when no arrow can change the board. Return True while
some move still would, and False when none would.

Think about it before you write code:

  - When there is an empty square, some tile can always slide into it.
  - When the board is full, nothing can slide. Only a merge can change it,
    and every merge scores points.

So:

  1. If empty_cells finds any square, return True.
  2. If move_left(board) scores points, two tiles in a row can merge: True.
  3. Turn the board with rotate, and the columns become rows. If move_left
     scores points on that, two tiles in a column can merge: True.
  4. Otherwise, return False.

Right now this always says True, so a full board that is stuck just sits
there.
"""

from games.doubles.model import Board
from learn.doubles.step01_empty_cells import empty_cells
from learn.doubles.step05_move_left import move_left
from learn.doubles.step06_rotate import rotate


def can_move(board: Board) -> bool:
    # TODO: replace this line.
    return True
