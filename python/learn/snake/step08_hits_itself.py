"""
Step 8: don't bite yourself

Return True if the head, snake[0], is on the same cell as any other part of
the snake. That happens when the head moves onto its own body, and it ends
the game.

Don't compare the head with itself: it's always on its own cell!

Right now the snake slides right through itself.
"""

from games.snake.model import Snake
from learn.snake.step05_same_cell import same_cell


def hits_itself(snake: Snake) -> bool:
    # TODO: replace this line.
    return False
