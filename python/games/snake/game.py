"""The logic of Snake as small functions, in the order in which the exercises
in learn/snake/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.snake.model import COLS, ROWS, Cell, Direction, Snake


def next_cell(cell: Cell, direction: Direction) -> Cell:
    """The cell next to cell in direction, on the board or not."""
    col, row = cell
    if direction == "up":
        return Cell(col, row - 1)
    if direction == "down":
        return Cell(col, row + 1)
    if direction == "left":
        return Cell(col - 1, row)
    return Cell(col + 1, row)


def move_snake(snake: Snake, direction: Direction) -> Snake:
    """The snake one cell further on: a new head in front, and no tail."""
    return [next_cell(snake[0], direction), *snake[:-1]]


def turn(current: Direction, requested: Direction) -> Direction:
    """The way to go after asking for requested. The snake can't turn back."""
    opposite = {"up": "down", "down": "up", "left": "right", "right": "left"}
    return current if requested == opposite[current] else requested


def hits_wall(cell: Cell) -> bool:
    """Whether cell is off the board, so a head there has hit a wall."""
    return cell.col < 0 or cell.col >= COLS or cell.row < 0 or cell.row >= ROWS


def same_cell(a: Cell, b: Cell) -> bool:
    """Whether a and b are the same cell, even if they are two objects."""
    return a.col == b.col and a.row == b.row


def random_free_cell(snake: Snake, random: Callable[[], float] = random.random) -> Cell | None:
    """A random cell the snake isn't on, or None if it fills the board."""
    free = []
    for row in range(ROWS):
        for col in range(COLS):
            cell = Cell(col, row)
            if not any(same_cell(part, cell) for part in snake):
                free.append(cell)
    if not free:
        return None
    return free[int(random() * len(free))]


def move_or_grow(snake: Snake, direction: Direction, food: Cell) -> Snake:
    """The snake after one move. On the food it keeps its tail, so it grows."""
    head = next_cell(snake[0], direction)
    if same_cell(head, food):
        return [head, *snake]
    return move_snake(snake, direction)


def hits_itself(snake: Snake) -> bool:
    """Whether the head is on the same cell as another part of the snake."""
    head, *body = snake
    return any(same_cell(part, head) for part in body)


def speed_for(length: int) -> float:
    """How many cells a second a snake of length cells moves."""
    return min(4 + length / 3, 12.0)
