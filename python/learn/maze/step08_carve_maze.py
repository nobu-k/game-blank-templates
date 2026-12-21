"""
Step 8: carve a new maze

This is the biggest step. Take your time!

Right now every round has the same maze, one long winding corridor. Carve a
new one at random instead, like a digger in a block of stone. It starts in
the top-left square and keeps going to a neighbor it hasn't been to,
knocking down the wall in between. At a dead end it goes back the way it
came, until it finds a square with a neighbor it hasn't been to, and digs on
from there. When it's back at the start, every square has been reached, and
there's exactly one way between any two of them.

To go back, the digger keeps a list of the squares that lead from the start
to where it is. New squares go on the end, and going back takes the last one
off. A list used like that is called a stack. One way to do it:

  1. Start with every wall up: maze = closed_maze(size)
  2. Make a grid like the one in step 6, with every square not visited yet:
     visited = [[False] * size for _ in range(size)]
     Then mark the start as visited: visited[0][0] = True
  3. Make the stack, with only the start on it: stack = [START]
  4. Repeat as long as the stack isn't empty:
       - The digger is at the last square on the stack: cell = stack[-1]
       - Find that square's unvisited neighbors.
       - If there are none, go back: stack.pop() takes it off.
       - Otherwise pick one at random, with
         neighbors[int(random() * len(neighbors))].
         Knock down the wall to it, keeping the new maze in maze, mark it as
         visited, and put it on the stack with stack.append(...).
  5. Return the maze.

A loop that never ends freezes the window. Every square goes on the stack
once and comes off once, so the loop never needs more than 2 * size * size
rounds. To be safe, stop there anyway:

    for _ in range(2 * size * size):
        if not stack:
            break
        ...

Call random() only to pick a neighbor, as in step 4 of the list, and nowhere
else: the checks count on it.
"""

import random

from games.maze.mazes import closed_maze, winding_maze
from games.maze.model import START, Cell, Maze
from learn.maze.step06_unvisited_neighbors import unvisited_neighbors
from learn.maze.step07_remove_wall import remove_wall


def carve_maze(size: int, random=random.random) -> Maze:
    # TODO: replace this line.
    return winding_maze(size)
