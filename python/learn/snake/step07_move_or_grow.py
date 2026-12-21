"""
Step 7: grow

Each time the snake eats, it grows one cell longer. The trick: on the move
that reaches the food, the snake keeps its tail.

    . . * .              . . H .
    o o H .   'up' --->  o o o .

Find the cell the head moves to. If the food is there, return the whole
snake with that cell in front. If not, move the snake as usual, with your
move_snake.

Right now the snake always moves as usual, so it never grows. Return a new
list, and leave `snake` itself as it is.
"""

from games.snake.model import Cell, Direction, Snake
from learn.snake.step01_next_cell import next_cell
from learn.snake.step02_move_snake import move_snake
from learn.snake.step05_same_cell import same_cell


def move_or_grow(snake: Snake, direction: Direction, food: Cell) -> Snake:
    # TODO: keep the tail when the head reaches the food.
    return move_snake(snake, direction)
