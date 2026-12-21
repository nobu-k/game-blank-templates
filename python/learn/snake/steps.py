"""The steps of Snake, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.snake.drawing import describe_cell, describe_snake, draw
from games.snake.model import COLS, ROWS, Cell


def about(snake, food=None):
    """What a check about a snake shows: the snake as a list, and on the board."""
    context = [("snake", describe_snake(snake))]
    if food is not None:
        context.append(("food", repr(food)))
    label = "on the board (H is the head, o the body, * the food)" if food else "on the board (H is the head, o the body)"
    context.append((label, draw(snake, food)))
    return context


def describe_speed(speed) -> str:
    """Speeds as Python writes a float, so 5 and 5.0 look the same."""
    if isinstance(speed, (int, float)) and not isinstance(speed, bool):
        return repr(float(speed))
    return repr(speed)


STRAIGHT = [Cell(5, 7), Cell(4, 7), Cell(3, 7)]

#: Going up, about to turn.
BENT = [Cell(2, 1), Cell(2, 2), Cell(1, 2), Cell(0, 2)]

#: Every cell of the board, row by row, every other row backwards.
FULL_BOARD = [Cell(COLS - 1 - i if row % 2 else i, row) for row in range(ROWS) for i in range(COLS)][::-1]


def next_cell_checks(rules):
    def next_one(cell, direction, expected):
        return check(f"next_cell({cell!r}, {direction!r})", lambda: rules.next_cell(cell, direction), repr(expected), describe_cell)

    return [
        next_one(Cell(5, 7), "right", Cell(6, 7)),
        next_one(Cell(5, 7), "up", Cell(5, 6)),
        next_one(Cell(5, 7), "down", Cell(5, 8)),
        next_one(Cell(0, 3), "left", Cell(-1, 3)),
    ]


def move_snake_checks(rules):
    def move(snake, direction, expected, where=""):
        return check(
            f"move_snake(snake, {direction!r}){where}",
            lambda: rules.move_snake(list(snake), direction),
            describe_snake(expected),
            describe_snake,
            about(snake),
        )

    def unchanged():
        snake = list(STRAIGHT)
        rules.move_snake(snake, "right")
        return snake

    return [
        move(STRAIGHT, "right", [Cell(6, 7), Cell(5, 7), Cell(4, 7)]),
        move(STRAIGHT, "up", [Cell(5, 6), Cell(5, 7), Cell(4, 7)]),
        move(BENT, "right", [Cell(3, 1), Cell(2, 1), Cell(2, 2), Cell(1, 2)], ", where the snake has a bend"),
        move([Cell(0, 0)], "down", [Cell(0, 1)], ", where the snake is one cell long"),
        check("snake after move_snake(snake, 'right')", unchanged, describe_snake(STRAIGHT), describe_snake, about(STRAIGHT)),
    ]


def turn_checks(rules):
    cases = [
        ("right", "up", "up"),
        ("right", "down", "down"),
        ("right", "left", "right"),
        ("up", "down", "up"),
        ("left", "left", "left"),
    ]
    return [
        check(f"turn({current!r}, {requested!r})", lambda current=current, requested=requested: rules.turn(current, requested), repr(expected))
        for current, requested, expected in cases
    ]


def hits_wall_checks(rules):
    corners = [Cell(0, 0), Cell(COLS - 1, 0), Cell(0, ROWS - 1), Cell(COLS - 1, ROWS - 1)]

    def hits(cell, where):
        return check(f"hits_wall({cell!r}), {where}", lambda: rules.hits_wall(cell), "True")

    return [
        check(
            "hits_wall for each corner of the board: " + ", ".join(map(repr, corners)),
            lambda: [rules.hits_wall(cell) for cell in corners],
            "False, False, False, False",
            lambda results: ", ".join(map(repr, results)),
        ),
        hits(Cell(COLS, 7), "right of the board"),
        hits(Cell(7, ROWS), "below the board"),
        hits(Cell(-1, 7), "left of the board"),
        hits(Cell(7, -1), "above the board"),
    ]


def same_cell_checks(rules):
    cases = [
        (Cell(3, 4), Cell(3, 4), "True"),
        (Cell(3, 4), Cell(4, 3), "False"),
        (Cell(3, 4), Cell(3, 5), "False"),
        (Cell(3, 4), Cell(2, 4), "False"),
    ]
    # Each call gets two new cells, so a and b are never the very same object.
    return [
        check(f"same_cell({a!r}, {b!r})", lambda a=a, b=b: rules.same_cell(Cell(*a), Cell(*b)), expected)
        for a, b, expected in cases
    ]


def random_free_cell_checks(rules):
    def pick(snake, random, expected, where):
        return check(
            f"random_free_cell(snake, lambda: {random}), where the snake is {where}",
            lambda: rules.random_free_cell(list(snake), lambda: random),
            repr(expected),
            describe_cell,
            about(snake),
        )

    top_left = [Cell(0, 0), Cell(1, 0), Cell(2, 0)]
    bottom_right = [Cell(COLS - 1, ROWS - 1), Cell(COLS - 2, ROWS - 1)]
    return [
        pick(top_left, 0, Cell(3, 0), "in the top left corner"),
        pick(top_left, 0.5, Cell(11, 7), "in the top left corner"),
        pick(bottom_right, 0.999, Cell(COLS - 3, ROWS - 1), "in the bottom right corner"),
        check(
            "random_free_cell(snake, lambda: 0.5), where the snake fills the board",
            lambda: rules.random_free_cell(list(FULL_BOARD), lambda: 0.5),
            "None",
            describe_cell,
        ),
    ]


def move_or_grow_checks(rules):
    def move(direction, food, expected):
        return check(
            f"move_or_grow(snake, {direction!r}, {food!r})",
            lambda: rules.move_or_grow(list(STRAIGHT), direction, food),
            describe_snake(expected),
            describe_snake,
            about(STRAIGHT, food),
        )

    def unchanged():
        snake = list(STRAIGHT)
        rules.move_or_grow(snake, "right", Cell(6, 7))
        return snake

    return [
        move("right", Cell(6, 7), [Cell(6, 7), *STRAIGHT]),
        move("up", Cell(6, 7), [Cell(5, 6), Cell(5, 7), Cell(4, 7)]),
        move("up", Cell(5, 6), [Cell(5, 6), *STRAIGHT]),
        check(
            "snake after move_or_grow(snake, 'right', Cell(col=6, row=7))",
            unchanged,
            describe_snake(STRAIGHT),
            describe_snake,
            about(STRAIGHT, Cell(6, 7)),
        ),
    ]


def hits_itself_checks(rules):
    def bites(snake, expected, where):
        return check(
            f"hits_itself(snake), where {where}",
            lambda: rules.hits_itself(list(snake)),
            repr(expected),
            repr,
            [
                ("snake", describe_snake(snake)),
                ("on the board (H is the head, o the body, X the head on its body)", draw(snake)),
            ],
        )

    return [
        bites(STRAIGHT, False, "the snake is straight"),
        bites([Cell(4, 6), Cell(4, 5), Cell(5, 5), Cell(5, 6)], False, "the head is beside its tail"),
        bites([Cell(5, 6), Cell(5, 5), Cell(4, 5), Cell(4, 6), Cell(5, 6), Cell(6, 6)], True, "the head is on its body"),
        bites([Cell(4, 6), Cell(4, 5), Cell(5, 5), Cell(5, 6), Cell(4, 6)], True, "the head is on its tail"),
        bites([Cell(2, 2)], False, "the snake is one cell long"),
    ]


def speed_for_checks(rules):
    return [
        check(f"speed_for({length})", lambda length=length: rules.speed_for(length), repr(speed), describe_speed)
        for length, speed in [(3, 5.0), (12, 8.0), (24, 12.0), (50, 12.0)]
    ]


STEPS = [
    Step("next_cell", "step01_next_cell.py", "Find the cell next to a cell, in one of four directions.",
         "Write one if for each direction, such as if direction == 'up':, and return a new Cell from each: Cell(col, row - 1) is the cell above.",
         "Press an arrow key: the snake sets off to the right! But it leaves a trail behind, and it runs off the board. Press New game to watch it again.",
         next_cell_checks),
    Step("move_snake", "step02_move_snake.py", "Move the snake one cell: a new head in front, and no tail.",
         "snake[:-1] is a new list with every cell but the last. Put it after the new head, with a * in front, instead of *snake.",
         "Press an arrow key: the snake slithers along, without a trail. It still leaves the board, though, and it won't turn yet.",
         move_snake_checks),
    Step("turn", "step03_turn.py", "Turn the way the player asks, but never back onto the snake itself.",
         "A dict can look up the opposite of a direction: opposite = {'up': 'down', 'down': 'up', 'left': 'right', 'right': 'left'}. Then opposite[current] is the way back.",
         "Steer with the arrow keys or W A S D. Going right, press left: nothing happens. Nothing stops you at the walls yet.",
         turn_checks),
    Step("hits_wall", "step04_hits_wall.py", "Find out whether a cell is off the board.",
         "or means “or”. A cell is off the board if its col is less than 0, or its col is COLS or more, or the same for its row and ROWS.",
         "Steer into a wall: the game is over. Press Enter or New game to play again.",
         hits_wall_checks),
    Step("same_cell", "step05_same_cell.py", "Find out whether two cells are the same.",
         "and means “and”. Compare a.col with b.col, and a.row with b.row, using ==.",
         "Steer onto the apple: you score a point. The apple always comes back in the same place, though.",
         same_cell_checks),
    Step("random_free_cell", "step06_random_free_cell.py", "Pick a random cell that the snake isn't on.",
         "Two for loops, one inside the other: for row in range(ROWS):, and indented under it, for col in range(COLS):. any(same_cell(part, cell) for part in snake) is True if any part of the snake is on cell. Check if not free: before you pick.",
         "Eat an apple: the next one pops up somewhere else, never under the snake.",
         random_free_cell_checks),
    Step("move_or_grow", "step07_move_or_grow.py", "Move the snake, but keep its tail when it reaches the food.",
         "head = next_cell(snake[0], direction) is where the head goes, and same_cell(head, food) tells you whether the food is there. [head, *snake] is the snake with a new head and its tail still on.",
         "Eat a few apples: the snake grows longer with each one. It can still slide right through itself.",
         move_or_grow_checks),
    Step("hits_itself", "step08_hits_itself.py", "Find out whether the head is on another part of the snake.",
         "snake[1:] is every part but the head. Go through it with a for loop, or use any(...), and compare each part with snake[0] using same_cell.",
         "Grow the snake to five or more, then run into your own body: the game is over.",
         hits_itself_checks),
    Step("speed_for", "step09_speed_for.py", "Make a longer snake go faster.",
         "length / 3 + 4 is the speed. min(a, b) gives the smaller of two numbers, so min(speed, 12) is never more than 12.",
         "Eat apples: the snake gets faster as it grows. How long can you make it?",
         speed_for_checks),
]
