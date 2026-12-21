"""
Step 5: eat

The snake eats the food when its head is on the same cell as the food. To
find out, the game asks this function.

Return True if `a` and `b` are in the same column and the same row.

Careful: `a is b` doesn't work here. `is` asks whether they are the very
same object, not whether they look the same, and the head and the food are
two different objects. Compare their columns and rows with == instead.

Right now this always says no, so the snake slides right over the food.
"""

from games.snake.model import Cell


def same_cell(a: Cell, b: Cell) -> bool:
    # TODO: replace this line.
    return False
