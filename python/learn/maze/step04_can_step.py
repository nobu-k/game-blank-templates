"""
Step 4: walls stop you

Each square of the maze knows which of its four sides have a wall. The
square in column col of row row is maze[row][col] (the row first!), a
dictionary such as

    {"up": True, "right": False, "down": True, "left": True}

where True means a wall. This square is open only to the right:

    +---+
    |
    +---+

Return True if you can step out of cell in direction, because there's no
wall on that side of it, and False if there is one.

The edge of the maze has walls all around, so you don't need is_inside here.

Right now this always says yes, so you walk straight through walls.
"""

from games.maze.model import Cell, Maze


def can_step(maze: Maze, cell: Cell, direction: str) -> bool:
    # TODO: replace this line.
    return True
