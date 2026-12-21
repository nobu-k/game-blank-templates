"""
Step 7: knock down a wall

Every new maze starts with every wall up, and is carved out by knocking
walls down. A wall between two squares belongs to both of them: it's the
right side of the one on the left, and the left side of the one on the
right. So knocking it down changes two squares:

    +---+---+          +---+---+
    | a | b |   --->   | a   b |      remove_wall(maze, a, b)
    +---+---+          +---+---+

Return a new maze without the wall between a and b. They can be next to
each other in any direction. If they aren't next to each other, return maze
as it is.

Don't change maze or its squares: make copies. These help:

  - direction_to(a, b) from step 2 is the side of a with the wall, and
    OPPOSITE[direction] the side of b: OPPOSITE["right"] is "left".
  - [list(row) for row in maze] is a copy of the maze with rows you can
    change.
  - {**walls, direction: False} is a copy of the dictionary walls with no
    wall on the side direction names.

Right now this returns the maze unchanged. Watch a new maze being carved:
the digger goes all over it, but the walls stay up until the very end.
"""

from games.maze.model import OPPOSITE, Cell, Maze
from learn.maze.step02_direction_to import direction_to


def remove_wall(maze: Maze, a: Cell, b: Cell) -> Maze:
    # TODO: replace this line.
    return maze
