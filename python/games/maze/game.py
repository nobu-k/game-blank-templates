"""The logic of Maze as small functions, in the order in which the exercises
in learn/maze/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.maze.mazes import closed_maze
from games.maze.model import DIRECTIONS, OPPOSITE, START, Cell, Maze, Visited


def neighbor(cell: Cell, direction: str) -> Cell:
    """The square next to cell in direction, in the maze or not."""
    col, row = cell
    if direction == "up":
        return Cell(col, row - 1)
    if direction == "right":
        return Cell(col + 1, row)
    if direction == "down":
        return Cell(col, row + 1)
    return Cell(col - 1, row)


def direction_to(start: Cell, end: Cell) -> str | None:
    """The direction from start to end, or None if end isn't right next to it."""
    for direction in DIRECTIONS:
        if neighbor(start, direction) == end:
            return direction
    return None


def is_inside(cell: Cell, size: int) -> bool:
    """Whether cell is a square of a maze size squares wide and high."""
    col, row = cell
    return 0 <= col < size and 0 <= row < size


def can_step(maze: Maze, cell: Cell, direction: str) -> bool:
    """Whether you can step out of cell in direction: no wall is in the way."""
    return not maze[cell.row][cell.col][direction]


def is_at_exit(cell: Cell, size: int) -> bool:
    """Whether cell is the exit: the bottom-right square."""
    return cell.col == size - 1 and cell.row == size - 1


def unvisited_neighbors(cell: Cell, visited: Visited, size: int) -> list[Cell]:
    """The squares next to cell that are in the maze and not visited, in the order of DIRECTIONS."""
    found = []
    for direction in DIRECTIONS:
        square = neighbor(cell, direction)
        if is_inside(square, size) and not visited[square.row][square.col]:
            found.append(square)
    return found


def remove_wall(maze: Maze, a: Cell, b: Cell) -> Maze:
    """The maze without the wall between a and b, on both sides. The same maze if they aren't neighbors."""
    direction = direction_to(a, b)
    if direction is None:
        return maze
    changed = [list(row) for row in maze]
    changed[a.row][a.col] = {**maze[a.row][a.col], direction: False}
    changed[b.row][b.col] = {**maze[b.row][b.col], OPPOSITE[direction]: False}
    return changed


def carve_maze(size: int, random: Callable[[], float] = random.random) -> Maze:
    """A new maze size squares wide and high, carved depth-first from the
    start, so there is exactly one way between any two squares."""
    maze = closed_maze(size)
    visited = [[False] * size for _ in range(size)]
    visited[START.row][START.col] = True
    stack = [START]
    for _ in range(2 * size * size):
        if not stack:
            break
        cell = stack[-1]
        neighbors = unvisited_neighbors(cell, visited, size)
        if not neighbors:
            stack.pop()
        else:
            chosen = neighbors[int(random() * len(neighbors))]
            maze = remove_wall(maze, cell, chosen)
            visited[chosen.row][chosen.col] = True
            stack.append(chosen)
    return maze


def shortest_way(maze: Maze, start: Cell, end: Cell) -> list[Cell]:
    """The shortest way from start to end: the squares along it, both ends
    included. Empty if walls shut end off. It searches breadth-first: every
    way one step long, then every way two steps long, and so on."""
    size = len(maze)
    seen = [[False] * size for _ in range(size)]
    seen[start.row][start.col] = True
    queue = [[start]]
    i = 0
    while i < len(queue) and i < size * size:
        way = queue[i]
        cell = way[-1]
        if cell == end:
            return way
        for direction in DIRECTIONS:
            square = neighbor(cell, direction)
            if can_step(maze, cell, direction) and not seen[square.row][square.col]:
                seen[square.row][square.col] = True
                queue.append(way + [square])
        i += 1
    return []
