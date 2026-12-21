"""Mazes as text, for the checks in learn/maze and the tests. maze_from reads a
drawing such as this one, and draw_maze makes one:

    +---+---+
    |       |
    +   +---+
    |       |
    +---+---+

A wall that only one of its two squares has is drawn as ?.
"""

from __future__ import annotations

from typing import Callable

from games.maze.model import Cell, Maze, Visited


def maze_from(drawing: str) -> Maze:
    lines = [line.strip() for line in drawing.split("\n") if line.strip()]
    rows = (len(lines) - 1) // 2
    cols = (len(lines[0]) - 1) // 4
    maze = []
    for row in range(rows):
        middle = lines[row * 2 + 1]
        maze.append(
            [
                {
                    "up": lines[row * 2][col * 4 + 2] == "-",
                    "right": middle[col * 4 + 4] == "|",
                    "down": lines[row * 2 + 2][col * 4 + 2] == "-",
                    "left": middle[col * 4] == "|",
                }
                for col in range(cols)
            ]
        )
    return maze


def _side(maze, row: int, col: int, direction: str):
    """A side of the square at row and col: True or False, or None if there's
    no such square (or it doesn't say)."""
    if not 0 <= row < len(maze) or not 0 <= col < len(maze[row]):
        return None
    walls = maze[row][col]
    return walls.get(direction) if isinstance(walls, dict) else None


def _wall(a, b, marks: tuple[str, str, str]) -> str:
    """Whether a wall shows between two squares: both have it, neither, or only one."""
    both, none, one = marks
    if a is None or b is None:
        side = a if b is None else b
        return both if side else none
    if a and b:
        return both
    return one if a or b else none


def _in_square(mark: str) -> str:
    """A mark of one or two characters, centered in the three of a square."""
    return mark.rjust(2).ljust(3)[:3]


def draw_maze(maze: Maze, mark: Callable[[Cell], str] | None = None) -> str:
    """The maze as text, with mark(cell) in each square."""
    cols = max([0, *(len(squares) for squares in maze)])
    lines = []
    for row in range(len(maze) + 1):
        between = "+"
        for col in range(cols):
            between += _wall(_side(maze, row - 1, col, "down"), _side(maze, row, col, "up"), ("---", "   ", " ? "))
            between += "+"
        lines.append(between)
        if row == len(maze):
            break
        squares = ""
        for col in range(cols + 1):
            squares += _wall(_side(maze, row, col - 1, "right"), _side(maze, row, col, "left"), ("|", " ", "?"))
            if col < cols:
                squares += _in_square(mark(Cell(col, row)) if mark else "")
        lines.append(squares)
    return "\n".join(lines)


def visited_from(drawing: str) -> Visited:
    """A visited grid from rows of x (visited) and . (not)."""
    return [[mark == "x" for mark in line.split()] for line in drawing.split("\n") if line.strip()]


def draw_visited(visited: Visited, mark: Callable[[Cell], str | None] | None = None) -> str:
    """A visited grid as rows of x and ., with mark(cell) where it gives one."""
    lines = []
    for row, squares in enumerate(visited):
        marks = []
        for col, is_visited in enumerate(squares):
            shown = mark(Cell(col, row)) if mark else None
            marks.append(shown if shown is not None else "x" if is_visited else ".")
        lines.append(" ".join(marks))
    return "\n".join(lines)
