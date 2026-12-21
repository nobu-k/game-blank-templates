"""
Step 3: steer

The arrow keys and W A S D ask the snake to turn, and so does dragging the
mouse across the board. It can turn to either side, but it can't turn back
onto itself: going 'right', it can turn 'up' or 'down', but not 'left'.

`current` is the way the snake goes now, and `requested` is the way the
player asks for. Return the way it goes next: `requested`, unless that is
the opposite of `current`. Then it keeps going `current`.

Right now this always returns `current`, so the keys do nothing.
"""

from games.snake.model import Direction


def turn(current: Direction, requested: Direction) -> Direction:
    # TODO: replace this line.
    return current
