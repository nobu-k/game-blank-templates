"""
Step 6: where haven't you been?

The faint trail shows the squares you've been to. The game keeps it as a
grid of True and False, one for each square: visited[row][col] is True if
you've been there.

    visited                       the squares around (1, 1)
    [True,  True,  False],        up     (1, 0)   visited
    [False, True,  False],        right  (2, 1)
    [False, False, False],        down   (1, 2)
                                  left   (0, 1)

Return a list of the squares next to cell that are in the maze and not
visited. Here that's (2, 1), (1, 2) and (0, 1). Walls don't matter.

List them in the order of DIRECTIONS: up, right, down, left. In step 8
you'll pick one from this list at random, and the checks there count on
that order.

Careful at the edges: in Python, visited[-1] is the last row, not an error,
and visited[size] crashes. So check is_inside first.

Don't change visited: the game still needs it as it is.

Right now this returns an empty list. Once it works, little arrows next to
you point the ways to squares you haven't been to yet.
"""

from games.maze.model import DIRECTIONS, Cell, Visited
from learn.maze.step01_neighbor import neighbor
from learn.maze.step03_is_inside import is_inside


def unvisited_neighbors(cell: Cell, visited: Visited, size: int) -> list[Cell]:
    # TODO: replace this line.
    return []
