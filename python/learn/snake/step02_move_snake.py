"""
Step 2: move the snake

The snake is a list of cells, head first and tail last:

    . . . . .     [Cell(col=3, row=1),
    . o o H .      Cell(col=2, row=1),
                   Cell(col=1, row=1)]

To move it one cell, put a new head in front, on the next cell, and take the
tail away:

    . . . . .     [Cell(col=4, row=1),
    . . o o H      Cell(col=3, row=1),
                   Cell(col=2, row=1)]

Right now this puts the new head in front but keeps the tail, so the snake
leaves a trail behind it. [head, *snake] makes a new list: head, then every
cell of snake. Make it every cell but the last.

Return a new list, and leave `snake` itself as it is: no append, insert or
pop on it.
"""

from games.snake.model import Direction, Snake
from learn.snake.step01_next_cell import next_cell


def move_snake(snake: Snake, direction: Direction) -> Snake:
    # TODO: take the tail away.
    return [next_cell(snake[0], direction), *snake]
