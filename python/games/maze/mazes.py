"""Mazes that don't come from the steps: one with every wall up, the winding
one that learning mode starts out with, and the walk that shows a maze being
carved. Also a maze that stops a search that reads it far too often. Nothing
here imports game.py, so step files and checks in learning mode can use it too.
"""

from __future__ import annotations

from typing import Callable

from games.maze.model import DIRECTIONS, START, Cell, Maze

STEPS = {"up": (0, -1), "right": (1, 0), "down": (0, 1), "left": (-1, 0)}


def closed_maze(size: int) -> Maze:
    """A maze size squares wide and high in which every square is closed in."""
    return [[{"up": True, "right": True, "down": True, "left": True} for _ in range(size)] for _ in range(size)]


def winding_maze(size: int) -> Maze:
    """One corridor that winds from the start to the bottom: right along the top
    row, down at its end, left along the next row, down again, and so on."""
    maze = []
    for row in range(size):
        # Even rows run to the right and turn down at their right end.
        end = size - 1 if row % 2 == 0 else 0
        start = 0 if row % 2 == 0 else size - 1
        maze.append(
            [
                {
                    "up": row == 0 or col != start,
                    "right": col == size - 1,
                    "down": row == size - 1 or col != end,
                    "left": col == 0,
                }
                for col in range(size)
            ]
        )
    return maze


def is_on_maze(maze, cell) -> bool:
    """Whether cell is one of the squares of maze. The screen checks this
    itself, so that a step that isn't finished yet can't make it read outside
    the maze (in Python, maze[-1] would be the last row)."""
    col, row = cell
    return 0 <= row < len(maze) and 0 <= col < len(maze[row])


def is_open(walls, direction: str) -> bool:
    """Whether a square's walls leave the side direction open."""
    return isinstance(walls, dict) and not walls.get(direction, True)


def carve_walk(maze: Maze, random: Callable[[], float]) -> list[Cell]:
    """The squares a digger would go to, one by one, to carve maze depth-first
    from the start: on through an opening to a square it hasn't been to,
    picked at random, and back one square where there is none. It ends at the
    last new square, without the way back from there. Only squares the start
    leads to are in it."""
    if not is_on_maze(maze, START):
        return []
    seen = [[False] * len(squares) for squares in maze]
    seen[START.row][START.col] = True
    stack = [START]
    walk = [START]
    last_new = 0
    while stack:
        cell = stack[-1]
        walls = maze[cell.row][cell.col]
        ways = [Cell(cell.col + STEPS[direction][0], cell.row + STEPS[direction][1]) for direction in DIRECTIONS if is_open(walls, direction)]
        ways = [way for way in ways if is_on_maze(maze, way) and not seen[way.row][way.col]]
        if not ways:
            stack.pop()
            if stack:
                walk.append(stack[-1])
        else:
            last_new = len(walk)
            chosen = ways[min(len(ways) - 1, int(random() * len(ways)))]
            seen[chosen.row][chosen.col] = True
            stack.append(chosen)
            walk.append(chosen)
    return walk[: last_new + 1]


class _Reads:
    def __init__(self, limit: int) -> None:
        self.limit = limit
        self.count = 0

    def read(self) -> None:
        self.count += 1
        if self.count > self.limit:
            raise RuntimeError(
                f"Stopped: shortest_way looked at the maze more than {self.limit} times. "
                "Does it mark each square as seen when it puts it in the queue?"
            )


class _Watched(list):
    """A list that counts how often its items are read."""

    def __init__(self, items, reads: _Reads) -> None:
        super().__init__(items)
        self._reads = reads

    def __getitem__(self, index):
        self._reads.read()
        return super().__getitem__(index)


def watched(maze: Maze) -> Maze:
    """A copy of maze that counts how often its rows and squares are read. A
    search that goes back and forth forever stops with an error then, instead
    of freezing the window."""
    reads = _Reads(40 * len(maze) * len(maze))
    return _Watched([_Watched(squares, reads) for squares in maze], reads)
