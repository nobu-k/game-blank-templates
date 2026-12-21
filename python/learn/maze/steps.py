"""The steps of Maze, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.maze.drawing import draw_maze, draw_visited, maze_from, visited_from
from games.maze.mazes import watched
from games.maze.model import START, Cell
from games.shared.checks import Step, check


def describe_cells(cells) -> str:
    """One square per line, in the order they come in."""
    return "\n".join(repr(Cell(*cell)) for cell in cells) or "an empty list"


def marking(marks: list[tuple[Cell, str]]):
    """Marks some squares of a drawing with a letter."""
    return lambda cell: next((mark for each, mark in marks if each == cell), "")


def tidy(drawing: str) -> str:
    """The same drawing as draw_maze makes, with its indentation taken off."""
    return draw_maze(maze_from(drawing))


def maze_context(drawing: str, marks: list[tuple[Cell, str]] | None = None, notes: str = "") -> list[tuple[str, str]]:
    """A maze as the guide shows it, with notes for the marks in it."""
    return [(f"maze ({notes})" if notes else "maze", draw_maze(maze_from(drawing), marking(marks or [])))]


def describe_maze(maze) -> str:
    """How a maze comes out, with a word about the walls only one side has."""
    drawing = draw_maze(maze)
    return f"{drawing}\n(? is a wall that only one of its two squares has)" if "?" in drawing else drawing


def maze_check(call: str, drawing: str, run, expected: str, describe=str, context=None):
    """A check of a call on a maze. Each call gets its own copy of the maze,
    so a function that changes its maze can't spoil the checks after it."""
    return check(call, lambda: run(maze_from(drawing)), expected, describe, context if context is not None else maze_context(drawing))


def numbers(*values: float):
    """A random that gives these numbers, one after the other, again and again."""
    state = {"next": 0}

    def random() -> float:
        value = values[state["next"] % len(values)]
        state["next"] += 1
        return value

    return random


def limited(random, size: int):
    """random, but a carving that calls it far too often stops with an error,
    where one without a limit would freeze the window."""
    limit = 4 * size * size
    state = {"calls": 0}

    def limited_random() -> float:
        state["calls"] += 1
        if state["calls"] > limit:
            raise RuntimeError(f"Stopped: random() was called more than {limit} times. Does carve_maze mark every square it carves to as visited?")
        return random()

    return limited_random


def describe_shape(maze) -> str:
    """How many openings a maze has between its squares, and how many squares
    can be reached from the start. A maze with exactly one way between any two
    squares has one opening fewer than it has squares, and reaches them all."""
    size = len(maze)

    def side(col: int, row: int, direction: str):
        if not 0 <= row < len(maze) or not 0 <= col < len(maze[row]) or not isinstance(maze[row][col], dict):
            return None
        return maze[row][col].get(direction)

    openings = one_sided = 0
    for row, squares in enumerate(maze):
        for col in range(len(squares)):
            for direction, back, other in [("right", "left", (col + 1, row)), ("down", "up", (col, row + 1))]:
                if side(*other, back) is None:
                    continue
                if side(col, row, direction) != side(*other, back):
                    one_sided += 1
                elif side(col, row, direction) is False:
                    openings += 1
    seen = {START}
    queue = [START]
    for cell in queue:
        steps = [
            (Cell(cell.col, cell.row - 1), "up", "down"),
            (Cell(cell.col + 1, cell.row), "right", "left"),
            (Cell(cell.col, cell.row + 1), "down", "up"),
            (Cell(cell.col - 1, cell.row), "left", "right"),
        ]
        for following, way, back in steps:
            if following not in seen and side(cell.col, cell.row, way) is False and side(following.col, following.row, back) is False:
                seen.add(following)
                queue.append(following)
    lines = [f"{openings} openings between squares", f"{len(seen)} of {size * size} squares reached from the start"]
    if one_sided:
        lines.append(f"{one_sided} walls on one side only")
    return "\n".join(lines)


def describe_way_on(drawing: str):
    """A way as numbers on the maze, from 0 where it starts."""
    maze = maze_from(drawing)

    def describe(way) -> str:
        cells = [Cell(*cell) for cell in way]

        # A square that comes up twice shows the number it got last.
        def number_at(cell: Cell) -> str:
            found = [index for index, each in enumerate(cells) if each == cell]
            return str(found[-1] % 100) if found else ""

        outside = [cell for cell in cells if not (0 <= cell.row < len(maze) and 0 <= cell.col < len(maze[cell.row]))]
        lines = [draw_maze(maze, number_at), f"({len(cells)} {'square' if len(cells) == 1 else 'squares'})"]
        if outside:
            lines.append("outside the maze: " + ", ".join(repr(cell) for cell in outside))
        return "\n".join(lines)

    return describe


def visited_context(visited, cell: Cell) -> list[tuple[str, str]]:
    """The visited grid of a check, with the square it's about."""
    return [("visited (x is visited, @ is the square)", draw_visited(visited, lambda each: "@" if each == cell else None))]


OPEN = """
  +---+---+---+
  |       |   |
  +---+   +   +
  |       |   |
  +   +---+   +
  |           |
  +---+---+---+
"""

HALF_CARVED = """
  +---+---+---+
  |       |   |
  +---+---+   +
  |   |   |   |
  +---+---+---+
  |   |   |   |
  +---+---+---+
"""

#: A way round a closed square in the middle.
RING = """
  +---+---+---+
  |           |
  +   +---+   +
  |   |   |   |
  +   +---+   +
  |           |
  +---+---+---+
"""

WINDING = """
  +---+---+---+---+
  |               |
  +---+---+---+   +
  |               |
  +   +---+---+---+
  |               |
  +---+---+---+   +
  |               |
  +---+---+---+---+
"""


def neighbor_checks(rules):
    def following(cell: Cell, direction: str, expected: Cell):
        return check(f"neighbor({cell!r}, {direction!r})", lambda: rules.neighbor(cell, direction), repr(expected))

    return [
        following(Cell(3, 2), "up", Cell(3, 1)),
        following(Cell(3, 2), "right", Cell(4, 2)),
        following(Cell(3, 2), "down", Cell(3, 3)),
        following(Cell(0, 0), "left", Cell(-1, 0)),
    ]


def direction_to_checks(rules):
    start = Cell(2, 2)
    around = [Cell(2, 1), Cell(3, 2), Cell(2, 3), Cell(1, 2)]

    def away(end: Cell, where: str):
        return check(f"direction_to({start!r}, {end!r}), {where}", lambda: rules.direction_to(start, end), "None")

    return [
        check(
            f"direction_to({start!r}, end) for each square around it: {', '.join(repr(cell) for cell in around)}",
            lambda: [rules.direction_to(start, end) for end in around],
            "'up', 'right', 'down', 'left'",
            lambda results: ", ".join(repr(result) for result in results),
        ),
        away(Cell(3, 3), "which is diagonal"),
        away(Cell(2, 4), "which is two squares away"),
        away(Cell(2, 2), "which is the same square"),
    ]


def is_inside_checks(rules):
    corners = [Cell(0, 0), Cell(4, 0), Cell(0, 4), Cell(4, 4)]

    def outside(cell: Cell, where: str):
        return check(f"is_inside({cell!r}, 5), {where}", lambda: rules.is_inside(cell, 5), "False")

    return [
        check(
            f"is_inside(cell, 5) for each corner: {', '.join(repr(cell) for cell in corners)}",
            lambda: [rules.is_inside(cell, 5) for cell in corners],
            "True, True, True, True",
            lambda results: ", ".join(repr(result) for result in results),
        ),
        outside(Cell(5, 2), "right of the maze"),
        outside(Cell(2, 5), "below the maze"),
        outside(Cell(-1, 4), "left of the maze"),
        outside(Cell(2, -1), "above the maze"),
    ]


def can_step_checks(rules):
    def step(cell: Cell, direction: str, expected: bool):
        return maze_check(
            f"can_step(maze, {cell!r}, {direction!r})",
            OPEN,
            lambda maze: rules.can_step(maze, cell, direction),
            repr(expected),
            repr,
            maze_context(OPEN, [(cell, "@")], "@ is the square"),
        )

    return [
        step(Cell(0, 0), "right", True),
        step(Cell(0, 0), "down", False),
        step(Cell(2, 0), "down", True),
        step(Cell(1, 1), "right", False),
        step(Cell(0, 0), "up", False),
    ]


def is_at_exit_checks(rules):
    return [
        check(f"is_at_exit({cell!r}, {size})", lambda cell=cell, size=size: rules.is_at_exit(cell, size), repr(expected))
        for cell, size, expected in [
            (Cell(7, 7), 8, True),
            (Cell(0, 0), 8, False),
            (Cell(7, 0), 8, False),
            (Cell(0, 7), 8, False),
            (Cell(13, 13), 14, True),
        ]
    ]


def unvisited_neighbors_checks(rules):
    some = """
        x x .
        . x .
        . . .
    """
    none = """
        . . .
        . . .
        . . .
    """
    every = """
        x x x
        x x x
        x x x
    """

    def find(cell: Cell, drawing: str, expected: list[Cell], where: str):
        return check(
            f"unvisited_neighbors({cell!r}, visited, 3), where {where}",
            lambda: rules.unvisited_neighbors(cell, visited_from(drawing), 3),
            describe_cells(expected),
            describe_cells,
            visited_context(visited_from(drawing), cell),
        )

    def unchanged():
        visited = visited_from(some)
        rules.unvisited_neighbors(Cell(1, 1), visited, 3)
        return visited

    return [
        find(Cell(1, 1), some, [Cell(2, 1), Cell(1, 2), Cell(0, 1)], "the square above is visited"),
        find(Cell(0, 0), none, [Cell(1, 0), Cell(0, 1)], "it’s the top-left corner"),
        find(Cell(2, 2), none, [Cell(2, 1), Cell(1, 2)], "it’s the bottom-right corner"),
        find(Cell(1, 1), every, [], "every square is visited"),
        check(
            "visited after unvisited_neighbors(Cell(col=1, row=1), visited, 3)",
            unchanged,
            draw_visited(visited_from(some)),
            draw_visited,
        ),
    ]


def remove_wall_checks(rules):
    def knock(a: Cell, b: Cell, expected: str, where: str = ""):
        return maze_check(
            f"remove_wall(maze, {a!r}, {b!r}){where}",
            HALF_CARVED,
            lambda maze: rules.remove_wall(maze, a, b),
            tidy(expected),
            describe_maze,
            maze_context(HALF_CARVED, [(a, "a"), (b, "b")], "a and b are the squares"),
        )

    def unchanged(maze):
        rules.remove_wall(maze, Cell(0, 1), Cell(1, 1))
        return maze

    return [
        knock(
            Cell(0, 1),
            Cell(1, 1),
            """
            +---+---+---+
            |       |   |
            +---+---+   +
            |       |   |
            +---+---+---+
            |   |   |   |
            +---+---+---+
            """,
        ),
        knock(
            Cell(1, 2),
            Cell(1, 1),
            """
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+   +---+
            |   |   |   |
            +---+---+---+
            """,
            ", where b is above a",
        ),
        knock(
            Cell(2, 2),
            Cell(1, 2),
            """
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+---+---+
            |   |       |
            +---+---+---+
            """,
            ", where b is left of a",
        ),
        knock(Cell(0, 1), Cell(1, 2), HALF_CARVED, ", where they are diagonal"),
        maze_check(
            "maze after remove_wall(maze, Cell(col=0, row=1), Cell(col=1, row=1))",
            HALF_CARVED,
            unchanged,
            tidy(HALF_CARVED),
            describe_maze,
        ),
    ]


def carve_maze_checks(rules):
    def carve(size: int, random, about: str, expected: str):
        return check(f"carve_maze({size}, {about}", lambda: rules.carve_maze(size, limited(random, size)), tidy(expected), describe_maze)

    return [
        carve(
            3,
            lambda: 0,
            "lambda: 0), which always picks the first neighbor in the list",
            """
            +---+---+---+
            |           |
            +---+---+   +
            |       |   |
            +   +   +   +
            |   |       |
            +---+---+---+
            """,
        ),
        carve(
            3,
            lambda: 0.99,
            "lambda: 0.99), which always picks the last neighbor",
            """
            +---+---+---+
            |   |       |
            +   +   +---+
            |   |       |
            +   +---+   +
            |           |
            +---+---+---+
            """,
        ),
        carve(
            4,
            numbers(0.5, 0.1, 0.9, 0.3, 0.7),
            "random), where random() gives 0.5, 0.1, 0.9, 0.3, 0.7 in turn",
            """
            +---+---+---+---+
            |   |           |
            +   +---+   +   +
            |       |   |   |
            +---+   +---+   +
            |   |       |   |
            +   +---+   +   +
            |               |
            +---+---+---+---+
            """,
        ),
        check(
            "carve_maze(8, random), where random() gives 0.12, 0.81, 0.47, 0.33, 0.95, 0.6 in turn",
            lambda: rules.carve_maze(8, limited(numbers(0.12, 0.81, 0.47, 0.33, 0.95, 0.6), 8)),
            "63 openings between squares\n64 of 64 squares reached from the start",
            describe_shape,
        ),
    ]


def shortest_way_checks(rules):
    def find(drawing: str, start: Cell, end: Cell, expected: list[Cell], where: str = ""):
        marks = [(start, "A")] if start == end else [(start, "A"), (end, "B")]
        return maze_check(
            f"shortest_way(maze, {start!r}, {end!r}){where}",
            drawing,
            lambda maze: rules.shortest_way(watched(maze), start, end),
            describe_way_on(drawing)(expected),
            describe_way_on(drawing),
            maze_context(drawing, marks, "A is start and end" if start == end else "A is start, B is end"),
        )

    return [
        find(
            WINDING,
            Cell(0, 0),
            Cell(3, 3),
            [Cell(0, 0), Cell(1, 0), Cell(2, 0), Cell(3, 0), Cell(3, 1), Cell(2, 1), Cell(1, 1), Cell(0, 1), Cell(0, 2), Cell(1, 2), Cell(2, 2), Cell(3, 2), Cell(3, 3)],
        ),
        find(RING, Cell(1, 0), Cell(2, 2), [Cell(1, 0), Cell(2, 0), Cell(2, 1), Cell(2, 2)], ", where there are two ways round"),
        find(RING, Cell(1, 0), Cell(0, 2), [Cell(1, 0), Cell(0, 0), Cell(0, 1), Cell(0, 2)], ", where there are two ways round"),
        find(RING, Cell(2, 1), Cell(2, 1), [Cell(2, 1)], ", the same square"),
        find(RING, Cell(1, 1), Cell(2, 2), [], ", where walls shut A in"),
    ]


#: The steps in the order to take them. Each needs only the ones before it.
STEPS = [
    Step(
        "neighbor",
        "step01_neighbor.py",
        "Find the square next to a square, in one of four directions.",
        "Write one if for each direction, such as if direction == 'up':, and return a new Cell from each: Cell(cell.col, cell.row - 1) is the square above.",
        "Press an arrow key or W A S D: you move! Right through the walls, though, and even off the maze. Press New maze to get back in.",
        neighbor_checks,
    ),
    Step(
        "direction_to",
        "step02_direction_to.py",
        "Find which way a square right next to another one is.",
        "Loop over DIRECTIONS with for direction in DIRECTIONS:. Two Cells are equal, with ==, when both their col and their row are.",
        "Click a square right next to you: you step there. The square under the mouse lights up when you can step to it.",
        direction_to_checks,
    ),
    Step(
        "is_inside",
        "step03_is_inside.py",
        "Find out whether a square is in the maze.",
        "and means both have to be true. Python can also chain comparisons: 0 <= cell.col < size is true when col is 0 or more and less than size. Do the same for the row.",
        "Walk to the edge of the maze: you stop there now, and the marker bumps into it. You still walk through the walls inside, though.",
        is_inside_checks,
    ),
    Step(
        "can_step",
        "step04_can_step.py",
        "Find out whether a wall is in the way.",
        "maze[cell.row][cell.col] is the square. walls[direction] reads the side that direction names: it's walls['up'] when direction is 'up'. Then not turns True into False and False into True.",
        "Walls stop you now. Follow the winding corridor down to the flag. It’s quickest if you hold the arrow keys.",
        can_step_checks,
    ),
    Step(
        "is_at_exit",
        "step05_is_at_exit.py",
        "Find out whether a square is the exit, in the bottom-right corner.",
        "The last column is size - 1, and so is the last row. Compare both, with and in between.",
        "Reach the flag: you made it! The clock stops, and Best keeps your fastest time for each size.",
        is_at_exit_checks,
    ),
    Step(
        "unvisited_neighbors",
        "step06_unvisited_neighbors.py",
        "List the squares next to a square that are in the maze and not visited yet.",
        "Make an empty list, then for direction in DIRECTIONS: square = neighbor(cell, direction), and append the square if is_inside(square, size) and not visited[square.row][square.col]. With and, the second part is only read when the first is True.",
        "Walk around: little arrows next to you point into the squares you haven’t been to yet. Handy at a fork!",
        unvisited_neighbors_checks,
    ),
    Step(
        "remove_wall",
        "step07_remove_wall.py",
        "Knock down the wall between two squares, on both sides.",
        "First direction = direction_to(a, b), and return maze if that's None. Then copy the maze, set changed[a.row][a.col] to a copy of that square without the wall on its direction side, and do the same for b with OPPOSITE[direction].",
        "Press New maze and watch the digger: the walls come down behind it now, one by one. It still digs the same maze every time.",
        remove_wall_checks,
    ),
    Step(
        "carve_maze",
        "step08_carve_maze.py",
        "Carve a new random maze, depth-first, with a stack.",
        "Inside the loop: cell = stack[-1] and neighbors = unvisited_neighbors(cell, visited, size). If neighbors is empty, stack.pop(). Otherwise pick chosen, then maze = remove_wall(maze, cell, chosen), visited[chosen.row][chosen.col] = True and stack.append(chosen).",
        "Every round has a new maze now! Watch the digger go deep, back up at dead ends, and dig on. Try the bigger sizes too.",
        carve_maze_checks,
    ),
    Step(
        "shortest_way",
        "step09_shortest_way.py",
        "Find the shortest way between two squares, breadth-first, with a queue.",
        "Inside the loop over the queue: for direction in DIRECTIONS:. The square there is neighbor(cell, direction), and you may go there if can_step(maze, cell, direction) and not seen[square.row][square.col].",
        "Press Show way: dots lead from you to the flag, and follow you as you walk. A round with Show way doesn’t count for Best, though.",
        shortest_way_checks,
    ),
]
