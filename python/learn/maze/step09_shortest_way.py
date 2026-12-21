"""
Step 9: show the way

The Show way button draws the way from where you are to the exit. Return the
squares along the shortest way from start to end, both included, in order.
If walls shut end off, return an empty list.

Right now this returns only start and end, so the way goes in a straight
line, right through the walls.

A search that tries every way one step long, then every way two steps long,
and so on, finds the shortest one first. It's called breadth-first search.
It keeps the ways still to try in a list, and takes them from the front
while it adds new ones at the end. A list used like that is called a queue.
One way to do it:

  1. Make a grid of the squares you've seen, as in step 8, and mark start as
     seen.
  2. Make the queue. Each way in it is a list of squares, and at first
     there's only the way that has just start: queue = [[start]]
  3. Go through the queue from the front, with a number i that counts up:
         i = 0
         while i < len(queue):
             way = queue[i]
             ...
             i += 1
     It's fine that the queue grows while you go. For each way in it:
       - Its last square is where it got to: way[-1]
       - If that's end, you've found it: return way.
       - Otherwise, for each direction you can step in from there, if the
         square there hasn't been seen yet: mark it as seen, and put a
         longer way at the end of the queue: queue.append(way + [square])
  4. After the loop, nothing got to end: return [].

Marking squares as seen when they go in the queue keeps the search from
going back and forth forever. Every square goes in the queue at most once,
so the loop never needs more than size * size rounds, where size is
len(maze). To be safe, also stop there: while i < len(queue) and
i < size * size. A loop that never ends freezes the window.
"""

from games.maze.model import DIRECTIONS, Cell, Maze
from learn.maze.step01_neighbor import neighbor
from learn.maze.step04_can_step import can_step


def shortest_way(maze: Maze, start: Cell, end: Cell) -> list[Cell]:
    # TODO: replace this line.
    return [start, end]
