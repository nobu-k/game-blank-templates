"""The steps of the 15 Puzzle, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.fifteen.model import Cell, Direction, Tiles
from games.fifteen.puzzles import draw, is_complete, is_solvable, puzzle_from
from games.shared.checks import Step, check


def size_of(tiles: Tiles) -> int:
    return round(len(tiles) ** 0.5)


def indexes(size: int) -> str:
    """The places of a puzzle, numbered the way the list counts them."""
    width = len(str(size * size - 1))
    return "\n".join(" ".join(str(row * size + col).rjust(width) for col in range(size)) for row in range(size))


def show_list(tiles: Tiles) -> list[tuple[str, str]]:
    """Context for a check: the list, and the puzzle it makes."""
    return [("tiles", repr(tiles)), ("the puzzle (. is the gap)", draw(tiles, size_of(tiles)))]


def show_places(tiles: Tiles) -> list[tuple[str, str]]:
    """Context for a check: the puzzle, and the indexes of its places."""
    return [("the puzzle (. is the gap)", draw(tiles, size_of(tiles))), ("the indexes", indexes(size_of(tiles)))]


def describe_tiles(size: int):
    return lambda result: draw(list(result), size) if isinstance(result, (list, tuple)) else repr(result)


SOLVED = puzzle_from("""
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 14 15  .
""")

SOLVED_SMALL = puzzle_from("""
1 2 3
4 5 6
7 8 .
""")

#: The gap is at index 5, in row 1 and column 1.
MIXED = puzzle_from("""
 5  1  3  4
 2  .  7  8
 9  6 10 12
13 14 11 15
""")

#: The gap is at index 4, the start of row 1.
GAP_LEFT = puzzle_from("""
 1  2  3  4
 .  5  6  7
 8  9 10 11
12 13 14 15
""")

#: The gap is at index 9, in row 2 and column 1.
LINES = puzzle_from("""
 2  6  3  4
 1  5  7  8
 9  . 10 11
13 14 15 12
""")

GAP_FIRST = puzzle_from("""
 .  1  2  3
 4  5  6  7
 8  9 10 11
12 13 14 15
""")

ALMOST = puzzle_from("""
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 15 14  .
""")


def fixed_random():
    """Always the same series of numbers from 0 up to 1, so checks can repeat."""
    seed = 2024

    def next_number() -> float:
        nonlocal seed
        seed = seed * 16807 % 2147483647
        return (seed - 1) / 2147483646

    return next_number


def describe_shuffle(result) -> str:
    """What one shuffle did to the solved puzzle."""
    if not isinstance(result, (list, tuple)) or len(result) != len(SOLVED):
        return repr(result)
    result = list(result)
    if not is_complete(result):
        return f"tiles went missing or doubled:\n{draw(result, 4)}"
    changed = [index for index, tile in enumerate(result) if tile != SOLVED[index]]
    if not changed:
        return "the same puzzle, unchanged"
    if len(changed) > 2:
        return f"{len(changed) - 1} tiles moved:\n{draw(result, 4)}"
    a, b = changed
    steps = abs(a // 4 - b // 4) + abs(a % 4 - b % 4)
    return "one tile slid into the gap" if steps == 1 else "one tile jumped into the gap from further away"


SHUFFLED_WELL = "a puzzle that can be solved, with most tiles out of place"


def describe_shuffled(result) -> str:
    if not isinstance(result, (list, tuple)) or not is_complete(list(result)):
        return describe_shuffle(result)
    result = list(result)
    if not is_solvable(result, 4):
        return f"a puzzle that can’t be solved:\n{draw(result, 4)}"
    out_of_place = sum(1 for index, tile in enumerate(result) if tile != 0 and tile != SOLVED[index])
    return SHUFFLED_WELL if out_of_place >= 8 else f"only {out_of_place} tiles out of place:\n{draw(result, 4)}"


ARROWS = {
    "left": Direction(row=0, col=-1),
    "right": Direction(row=0, col=1),
    "up": Direction(row=-1, col=0),
    "down": Direction(row=1, col=0),
}


def cell_of_checks(rules):
    def find(index, size, expected):
        return check(
            f"cell_of({index}, {size})",
            lambda: rules.cell_of(index, size),
            repr(expected),
            repr,
            [(f"the indexes of a {size} × {size} puzzle", indexes(size))],
        )

    return [
        find(0, 4, Cell(row=0, col=0)),
        find(6, 4, Cell(row=1, col=2)),
        find(3, 4, Cell(row=0, col=3)),
        find(15, 4, Cell(row=3, col=3)),
        find(5, 3, Cell(row=1, col=2)),
    ]


def find_gap_checks(rules):
    def find(tiles, note, expected):
        return check(f"find_gap(tiles), {note}", lambda: rules.find_gap(tiles), repr(expected), repr, show_list(tiles))

    return [
        find(SOLVED, "the solved 15 Puzzle", 15),
        find(MIXED, "the gap in row 1", 5),
        find(SOLVED_SMALL, "the solved 8 Puzzle", 8),
        find(GAP_FIRST, "the gap first", 0),
    ]


def slide_checks(rules):
    middle = puzzle_from("1 2 3\n4 . 5\n6 7 8")

    def unchanged():
        tiles = list(SOLVED)
        rules.slide(tiles, 14)
        return tiles

    return [
        check("slide(tiles, 14)", lambda: rules.slide(list(SOLVED), 14), draw(puzzle_from("1 2 3 4 5 6 7 8 9 10 11 12 13 14 . 15"), 4), describe_tiles(4), show_list(SOLVED)),
        check("slide(tiles, 11)", lambda: rules.slide(list(SOLVED), 11), draw(puzzle_from("1 2 3 4 5 6 7 8 9 10 11 . 13 14 15 12"), 4), describe_tiles(4), show_list(SOLVED)),
        check("slide(tiles, 1)", lambda: rules.slide(list(middle), 1), draw(puzzle_from("1 . 3 4 2 5 6 7 8"), 3), describe_tiles(3), show_list(middle)),
        check("tiles after slide(tiles, 14)", unchanged, draw(SOLVED, 4), describe_tiles(4)),
    ]


def can_slide_checks(rules):
    def on(tiles, index, note, expected):
        return check(f"can_slide(tiles, {index}, 4), {note}", lambda: rules.can_slide(tiles, index, 4), repr(expected), repr, show_places(tiles))

    return [
        on(MIXED, 1, "above the gap", True),
        on(MIXED, 6, "right of the gap", True),
        on(MIXED, 10, "diagonally below the gap", False),
        on(MIXED, 13, "two below the gap", False),
        on(GAP_LEFT, 3, "at the end of the row above the gap", False),
    ]


def format_time_checks(rules):
    return [
        check(f"format_time({seconds})", lambda seconds=seconds: rules.format_time(seconds), repr(expected))
        for seconds, expected in [(0, "0:00"), (9, "0:09"), (75, "1:15"), (600, "10:00")]
    ]


def is_solved_checks(rules):
    def on(tiles, note, expected):
        return check(f"is_solved(tiles), {note}", lambda: rules.is_solved(tiles), repr(expected), repr, show_list(tiles))

    return [
        on(SOLVED, "the solved 15 Puzzle", True),
        on(SOLVED_SMALL, "the solved 8 Puzzle", True),
        on(GAP_FIRST, "the gap first", False),
        on(ALMOST, "14 and 15 swapped", False),
    ]


def shuffle_checks(rules):
    context = show_list(SOLVED)

    def twice():
        return rules.shuffle(list(SOLVED), 1, 4, lambda: 0), rules.shuffle(list(SOLVED), 1, 4, lambda: 0.99)

    def describe_twice(results) -> str:
        first, second = results
        what = describe_shuffle(second)
        if what != "one tile slid into the gap":
            return what
        same = list(first) == list(second)
        return f"{what}, the same one as with lambda: 0" if same else f"{what}, another one than with lambda: 0"

    def unchanged():
        tiles = list(SOLVED)
        rules.shuffle(tiles, 200, 4, fixed_random())
        return tiles

    return [
        check("shuffle(tiles, 0, 4)", lambda: rules.shuffle(list(SOLVED), 0, 4), draw(SOLVED, 4), describe_tiles(4), context),
        check("shuffle(tiles, 1, 4, lambda: 0)", lambda: rules.shuffle(list(SOLVED), 1, 4, lambda: 0), "one tile slid into the gap", describe_shuffle, context),
        check("shuffle(tiles, 1, 4, lambda: 0.99)", twice, "one tile slid into the gap, another one than with lambda: 0", describe_twice, context),
        check("shuffle(tiles, 200, 4, random)", lambda: rules.shuffle(list(SOLVED), 200, 4, fixed_random()), SHUFFLED_WELL, describe_shuffled, context),
        check("tiles after shuffle(tiles, 200, 4, random)", unchanged, draw(SOLVED, 4), describe_tiles(4)),
    ]


def tile_for_arrow_checks(rules):
    def press(tiles, name, expected):
        direction = ARROWS[name]
        size = size_of(tiles)
        return check(
            f"tile_for_arrow(tiles, {direction!r}, {size}), the {name} arrow",
            lambda: rules.tile_for_arrow(tiles, direction, size),
            repr(expected),
            repr,
            show_places(tiles),
        )

    return [
        press(MIXED, "left", 6),
        press(MIXED, "up", 9),
        press(GAP_LEFT, "right", None),
        press(puzzle_from("1 . 2\n3 4 5\n6 7 8"), "down", None),
        press(puzzle_from("1 2 .\n3 4 5\n6 7 8"), "left", None),
    ]


def slide_line_checks(rules):
    def click(index, note, expected):
        return check(
            f"slide_line(tiles, {index}, 4), {note}",
            lambda: rules.slide_line(list(LINES), index, 4),
            draw(puzzle_from(expected), 4),
            describe_tiles(4),
            show_places(LINES),
        )

    return [
        click(11, "two right of the gap", "2 6 3 4 1 5 7 8 9 10 11 . 13 14 15 12"),
        click(1, "two above the gap", "2 . 3 4 1 6 7 8 9 5 10 11 13 14 15 12"),
        click(8, "next to the gap", "2 6 3 4 1 5 7 8 . 9 10 11 13 14 15 12"),
        click(0, "not in line with the gap", "2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12"),
        click(9, "the gap itself", "2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12"),
    ]


STEPS = [
    Step("cell_of", "step01_cell_of.py", "Work out the row and column of a place in the list.",
         "index // size divides and rounds down: that's the row. The % operator gives what is left over after dividing: 6 % 4 is 2, and that is the column.",
         "The tiles sit in rows of four, and 3 × 3 gives rows of three. Tile 1 is still missing: that’s the next step.",
         cell_of_checks),
    Step("find_gap", "step02_find_gap.py", "Find the index of the gap.",
         "tiles.index(0) gives the index of the first 0 in the list. A for loop over enumerate(tiles) that returns index as soon as tile == 0 works too.",
         "Tile 1 is back, and the gap is in the bottom right corner, where it belongs.",
         find_gap_checks),
    Step("slide", "step03_slide.py", "Swap a tile with the gap.",
         "result = list(tiles) makes a copy. Put the tile at index into the place of the gap, put a 0 where the tile was, and return result.",
         "Click any tile: it jumps into the gap, even from the other side of the board. Moves counts every one.",
         slide_checks),
    Step("can_slide", "step04_can_slide.py", "Let only the tiles right next to the gap slide.",
         "Two places are next to each other when they are in the same row and their columns differ by 1, or in the same column and their rows differ by 1. abs(a - b) is the difference between a and b, whichever is bigger.",
         "Only the tiles next to the gap can move now. Move the mouse over them: they light up.",
         can_slide_checks),
    Step("format_time", "step05_format_time.py", "Show the time in minutes and seconds.",
         "seconds // 60 is the minutes, and seconds % 60 the seconds left over. In an f-string, {n:02} writes n with at least two digits, with a 0 in front if needed.",
         "Make a move and watch Time: it counts 0:58, 0:59, 1:00.",
         format_time_checks),
    Step("is_solved", "step06_is_solved.py", "Find out whether the tiles are in order.",
         "Loop over every index except the last one, for index in range(len(tiles) - 1), and return False as soon as tiles[index] isn’t index + 1. After the loop, return True. Why doesn’t the gap need a check of its own?",
         "Slide a tile out of place and back again: the puzzle notices that it’s solved, and the timer stops.",
         is_solved_checks),
    Step("shuffle", "step07_shuffle.py", "Mix up the puzzle with random slides.",
         "Inside the repeat loop, start with choices = [] and append every index for which can_slide(result, index, size) is True. Then choices[int(random() * len(choices))] is your random pick.",
         "New game shuffles the tiles: now it’s a real puzzle. Try the 8 Puzzle first. Your fewest moves show up as Best.",
         shuffle_checks),
    Step("tile_for_arrow", "step08_tile_for_arrow.py", "Find the tile that an arrow key slides into the gap.",
         "Get the gap’s row and column with cell_of(find_gap(tiles), size), and subtract direction.row and direction.col. If both are from 0 to size - 1, turn them back into an index: row * size + col.",
         "Play with the arrow keys: each one slides a tile that way.",
         tile_for_arrow_checks),
    Step("slide_line", "step09_slide_line.py", "Slide every tile between the clicked one and the gap.",
         "One of gap.row - tile.row and gap.col - tile.col is 0, so abs(gap.row - tile.row) + abs(gap.col - tile.col) is the number of tiles that move. In a for loop, write result = slide(result, tile_for_arrow(result, direction, size)).",
         "Click a tile further along the gap’s row or column: the whole line slides at once.",
         slide_line_checks),
]
