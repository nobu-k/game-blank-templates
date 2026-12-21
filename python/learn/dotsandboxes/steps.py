"""The steps of Dots and Boxes, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.dotsandboxes.drawing import (
    boxes_beside,
    count_sides,
    describe_game,
    draw,
    draw_lines,
    draw_owners,
    game_from,
    has_line,
    owners_from,
)
from games.dotsandboxes.geometry import on_board
from games.dotsandboxes.model import Box, Line, Point
from games.shared.checks import Step, check

FRESH = """
·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·
"""

# Boxes with 3, 2 and 4 sides at the top; 1, 1 and 2 in the middle; 2, 0
# and 2 at the bottom.
COUNTING = """
·───·───·───·
│       │ B │
·───·   ·───·
        │
·   ·   ·   ·
│           │
·───·   ·───·
"""

# The middle line down completes both top boxes, the bottom left line the
# bottom left box.
CLOSING = """
·───·───·
│       │
·───·───·
│   │
·   ·   ·
"""

SCATTERED = """
·───·   ·
│
·   ·───·

·   ·   ·
"""

CORNER = """
·───·   ·
│
·   ·   ·

·   ·───·
"""

THREE_SIDES = """
·───·   ·
│
·───·   ·

·   ·   ·
"""

TWO_SIDES = """
·───·
│
·   ·
"""

EMPTY_ONE = """
·   ·

·   ·
"""

ONE_BOX = """
·───·
│   │
·───·
"""

FULL = """
·───·───·
│ B │ R │
·───·───·
│ B │ B │
·───·───·
"""

LAST_LINE = """
·───·───·
│ B │ R │
·───·───·
│ B │   │
·───·   ·
"""

FULL_THREE = """
·───·───·───·
│ R │ R │ B │
·───·───·───·
│ B │ R │ B │
·───·───·───·
│ R │ R │ B │
·───·───·───·
"""

OFFER = """
·───·   ·
│   │
·   ·   ·

·   ·   ·
"""

TWO_OFFERS = """
·───·   ·───·
│   │   │   │
·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·
"""


def across(col: int, row: int) -> Line:
    return Line("across", col, row)


def down(col: int, row: int) -> Line:
    return Line("down", col, row)


def on_board_of(drawing: str, turn: str = "blue", line: Line | None = None, box: Box | None = None, show_turn: bool = False):
    """Shows the board a check is about, with one line or box marked, and whose turn it is."""
    label = "board (the line is drawn double)" if line else "board (the box is marked ?)" if box else "board"
    context = [(label, draw(game_from(drawing, turn), line, box))]
    if show_turn:
        context.append(("whose turn", repr(turn)))
    return context


def describe_boxes(boxes) -> str:
    """Sorted, because their order doesn't matter."""
    if not isinstance(boxes, (list, tuple)):
        return repr(boxes)
    return "[" + ", ".join(sorted(repr(box) for box in boxes)) + "]"


def describe_choice(drawing: str, turn: str):
    """What kind of line the computer picked, since more than one may be right."""
    game = game_from(drawing, turn)

    def describe(line) -> str:
        if not on_board(line, game.size):
            return f"{line!r}, which is not on the board"
        if has_line(game.lines, line):
            return f"{line!r}, which is drawn already"
        sides = [count_sides(game.lines, box) for box in boxes_beside(line, game.size)]
        if 3 in sides:
            return "a line that takes a box"
        if 2 in sides:
            return "a line that draws the third side of a box"
        return "a safe line"

    return describe


def nearest_line_checks(rules):
    def near(x: float, y: float, expected: Line):
        return check(f"nearest_line(Point(x={x}, y={y}))", lambda: rules.nearest_line(Point(x, y)), repr(expected))

    return [
        near(0.5, 0.1, across(0, 0)),
        near(1.5, 1.3, across(1, 1)),
        near(0.9, 1.5, down(1, 1)),
        near(2.95, 2.4, down(3, 2)),
        near(0.2, 0.3, down(0, 0)),
    ]


def all_lines_checks(rules):
    def every(drawing: str):
        size = game_from(drawing).size
        return check(
            f"all_lines({size})",
            lambda: rules.all_lines(size),
            draw_lines(game_from(drawing).lines, size),
            lambda lines: draw_lines(lines, size),
        )

    return [every(drawing) for drawing in (ONE_BOX, FULL, FULL_THREE)]


def is_drawn_checks(rules):
    def is_(line: Line, expected: bool):
        return check(f"is_drawn(lines, {line!r})", lambda: rules.is_drawn(game_from(SCATTERED).lines, line), repr(expected), repr, on_board_of(SCATTERED))

    return [
        is_(across(0, 0), True),
        is_(across(1, 1), True),
        is_(down(1, 1), False),
        is_(across(0, 1), False),
        check(f"is_drawn([], {down(0, 0)!r})", lambda: rules.is_drawn([], down(0, 0)), "False"),
    ]


def sides_drawn_checks(rules):
    def count(box: Box, expected: int):
        return check(f"sides_drawn(lines, {box!r})", lambda: rules.sides_drawn(game_from(COUNTING).lines, box), repr(expected), repr, on_board_of(COUNTING, box=box))

    return [count(Box(0, 0), 3), count(Box(2, 0), 4), count(Box(2, 1), 2), count(Box(0, 1), 1), count(Box(1, 2), 0)]


def boxes_of_checks(rules):
    def find(line: Line, expected: list[Box]):
        return check(f"boxes_of({line!r}, 3)", lambda: rules.boxes_of(line, 3), describe_boxes(expected), describe_boxes, on_board_of(FRESH, line=line))

    return [
        find(across(1, 1), [Box(1, 0), Box(1, 1)]),
        find(down(1, 2), [Box(0, 2), Box(1, 2)]),
        find(across(2, 0), [Box(2, 0)]),
        find(down(3, 1), [Box(2, 1)]),
        find(across(0, 3), [Box(0, 2)]),
    ]


def completed_by_checks(rules):
    def find(line: Line, expected: list[Box]):
        return check(
            f"completed_by(lines, {line!r}, 2)",
            lambda: rules.completed_by(game_from(CLOSING).lines, line, 2),
            describe_boxes(expected),
            describe_boxes,
            on_board_of(CLOSING, line=line),
        )

    return [
        find(down(1, 0), [Box(0, 0), Box(1, 0)]),
        find(across(0, 2), [Box(0, 1)]),
        find(down(2, 1), []),
        find(across(1, 2), []),
    ]


def draw_line_checks(rules):
    def after(drawing: str, turn: str, line: Line, expected: str, expected_turn: str):
        return check(
            f"draw_line(state, {line!r})",
            lambda: rules.draw_line(game_from(drawing, turn), line),
            describe_game(game_from(expected, expected_turn)),
            describe_game,
            on_board_of(drawing, turn, line=line, show_turn=True),
        )

    def unchanged():
        state = game_from(CLOSING)
        rules.draw_line(state, down(1, 0))
        return state

    return [
        after(CLOSING, "blue", down(2, 1), "·───·───·\n│       │\n·───·───·\n│   │   │\n·   ·   ·", "red"),
        after(CLOSING, "blue", down(1, 0), "·───·───·\n│ B │ B │\n·───·───·\n│   │\n·   ·   ·", "blue"),
        after(CLOSING, "red", across(0, 2), "·───·───·\n│       │\n·───·───·\n│ R │\n·───·   ·", "red"),
        after(
            COUNTING,
            "red",
            down(1, 0),
            "·───·───·───·\n│ R │   │ B │\n·───·   ·───·\n        │\n·   ·   ·   ·\n│           │\n·───·   ·───·",
            "red",
        ),
        check(
            f"state after draw_line(state, {down(1, 0)!r})",
            unchanged,
            describe_game(game_from(CLOSING)),
            describe_game,
            on_board_of(CLOSING, line=down(1, 0), show_turn=True),
        ),
    ]


def scores_checks(rules):
    def count(drawing: str, blue: int, red: int):
        return check(
            "scores(owners)",
            lambda: rules.scores(owners_from(drawing)),
            f"Scores(blue={blue}, red={red})",
            repr,
            [("owners (B is blue, R is red)", draw_owners(owners_from(drawing)))],
        )

    return [
        count("B R . / B . . / . . R", 2, 2),
        count("B B / R B", 3, 1),
        count("R R R R / B R . B / R B B . / . R B R", 5, 8),
        count(". . . / . . . / . . .", 0, 0),
    ]


def is_over_checks(rules):
    cases = [(FULL, True), (LAST_LINE, False), (FULL_THREE, True), (FRESH, False)]
    return [
        check("is_over(state)", lambda drawing=drawing: rules.is_over(game_from(drawing)), repr(expected), repr, on_board_of(drawing))
        for drawing, expected in cases
    ]


def safe_lines_checks(rules):
    def find(drawing: str, expected: str):
        size = game_from(drawing).size
        return check(
            f"safe_lines(lines, {size})",
            lambda: rules.safe_lines(game_from(drawing).lines, size),
            draw_lines(game_from(expected).lines, size),
            lambda lines: draw_lines(lines, size),
            on_board_of(drawing),
        )

    return [
        find(CORNER, "·   ·───·\n        │\n·   ·───·\n│   │   │\n·───·   ·"),
        find(THREE_SIDES, "·   ·───·\n        │\n·   ·───·\n│   │   │\n·───·───·"),
        find(EMPTY_ONE, ONE_BOX),
        find(TWO_SIDES, EMPTY_ONE),
    ]


def choose_line_checks(rules):
    def choose(drawing: str, turn: str, random: float, expected: str, describe=None):
        return check(
            f"choose_line(state, lambda: {random})",
            lambda: rules.choose_line(game_from(drawing, turn), lambda: random),
            expected,
            describe or describe_choice(drawing, turn),
            on_board_of(drawing),
        )

    take = repr(across(0, 1))
    return [
        choose(OFFER, "red", 0, take, repr),
        choose(OFFER, "red", 0.99, take, repr),
        choose(TWO_OFFERS, "red", 0.5, "a line that takes a box"),
        choose(CORNER, "blue", 0.5, "a safe line"),
        choose(TWO_SIDES, "blue", 0.5, "a line that draws the third side of a box"),
        choose(FULL, "blue", 0, "None"),
    ]


STEPS = [
    Step(
        "nearest_line",
        "step01_nearest_line.py",
        "Find the line closest to the pointer.",
        "math.floor(1.7) is 1, round(1.7) is 2, and abs(-0.3) is 0.3. Make both lines first, then compare how far away they are with <=.",
        "Point at the board: the line closest to the pointer lights up, and a click draws it. The computer can’t find a line to answer with yet, so choose 2 players and draw for both.",
        nearest_line_checks,
    ),
    Step(
        "all_lines",
        "step02_all_lines.py",
        "List every line of a board.",
        "One pair of loops for the lines across: for row in range(size + 1): goes over every row of dots, and a loop inside it over the columns. Then another pair for the lines down. Mind size and size + 1.",
        "Faint guides show where each line can go, and with 1 player the computer answers each of your lines. Sometimes it seems to skip its turn: it drew a line that was there already. You can do that too.",
        all_lines_checks,
    ),
    Step(
        "is_drawn",
        "step03_is_drawn.py",
        "Find out whether a line is drawn already.",
        "line in lines is True as soon as one of the lines equals line. Or loop over the lines with for drawn in lines: and compare each with ==.",
        "A line can only be drawn once now. Lines that are there don’t light up when you point at them, and the computer always draws a new one.",
        is_drawn_checks,
    ),
    Step(
        "sides_drawn",
        "step04_sides_drawn.py",
        "Count how many sides of a box are drawn.",
        "col, row = box gives the box's parts names. Put the four sides in a list, then count the ones for which is_drawn(lines, side) is True: with a counter in a loop, or len([side for side in sides if ...]).",
        "Draw three sides of a box: it lights up, because whoever draws the fourth side gets it. Nobody can take boxes yet, though.",
        sides_drawn_checks,
    ),
    Step(
        "boxes_of",
        "step05_boxes_of.py",
        "Find the one or two boxes next to a line.",
        "Make a list of the two boxes, with an if on line.dir == 'across'. Then keep a box if 0 <= box.col < size and 0 <= box.row < size: a list comprehension with an if does that.",
        "Point at a line: the boxes on both sides of it show your mark faintly, as if the line would take them. That isn’t right for most lines yet. The next step fixes it.",
        boxes_of_checks,
    ),
    Step(
        "completed_by",
        "step06_completed_by.py",
        "Find the boxes that a line completes.",
        "[box for box in boxes_of(line, size) if ...] keeps the boxes for which your test is true. The test is whether sides_drawn(lines, box) is 3.",
        "Now your faint mark only shows when the line you point at completes a box. Draw that line: the box stays empty for now.",
        completed_by_checks,
    ),
    Step(
        "draw_line",
        "step07_draw_line.py",
        "Draw a line, give its player the boxes it completes, and pass the turn on if there are none.",
        "completed_by gives you a list of boxes, and for box in boxes: runs your code for each of them. An empty list counts as false, so if boxes: tells you whether the player draws again.",
        "Complete a box: it gets your color and mark, and you draw again. The computer takes boxes too, when it happens to complete one.",
        draw_line_checks,
    ),
    Step(
        "scores",
        "step08_scores.py",
        "Count the boxes of each player.",
        "row.count('blue') counts the 'blue' in one row. Add that up over the rows, with a loop or with sum(row.count('blue') for row in owners). The same for 'red'.",
        "The numbers at the top count everyone’s boxes as you play.",
        scores_checks,
    ),
    Step(
        "is_over",
        "step09_is_over.py",
        "Tell whether every line is drawn.",
        "Compare how many lines are drawn, len(state.lines), with how many lines the board has: len(all_lines(state.size)).",
        "Draw the last line: the game ends and says who won. Then play again!",
        is_over_checks,
    ),
    Step(
        "safe_lines",
        "step10_safe_lines.py",
        "List the free lines that don’t draw the third side of a box.",
        "Start from all_lines(size) and keep the lines that pass both tests. For the boxes, all(sides_drawn(lines, box) < 2 for box in boxes_of(line, size)) is True when the test is true for every box next to the line.",
        "On Medium, the computer stops drawing third sides, so it no longer hands you boxes. But it ignores the boxes you leave open, too.",
        safe_lines_checks,
    ),
    Step(
        "choose_line",
        "step11_choose_line.py",
        "Make the computer take every box it can.",
        "[line for line in free if completed_by(lines, line, size)] gives the lines that take a box, because an empty list counts as false. Then pick from that list if it isn’t empty, else from safe, else from free.",
        "Medium takes every box you leave open now, and plays safe otherwise. Can you still beat it? Near the end, when every line gives something away, give away as few boxes as you can.",
        choose_line_checks,
    ),
]
