"""The steps of Falling Blocks, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.blocks.drawing import (
    cells_in,
    describe_bag,
    describe_cell,
    describe_cells,
    describe_draw,
    describe_piece,
    describe_rows,
    draw_well,
    well_from,
)
from games.blocks.model import BLOCKS, COLS, ROWS, Cell, Draw, Piece
from games.shared.checks import Step, check


def piece_at(shape, col, row, blocks=None):
    """A piece of shape with its box at col and row."""
    return Piece(shape, BLOCKS[shape] if blocks is None else blocks, col, row)


#: Turned blocks, written out so the checks don't depend on rotate.
T_RIGHT = (Cell(1, 0), Cell(1, 1), Cell(2, 1), Cell(1, 2))
T_DOWN = (Cell(0, 1), Cell(1, 1), Cell(2, 1), Cell(1, 2))
I_UP = tuple(Cell(2, row) for row in range(4))
L_LEFT = (Cell(0, 0), Cell(1, 0), Cell(1, 1), Cell(1, 2))

EMPTY = well_from(". . . . . . . . . .")

PILE = well_from("""
    . . . . O O . . . .
    J J J . O O . L L L
""")

#: Two full rows, 17 and 19.
TWO_FULL = well_from("""
    . . . . . . . . . .
    L L L I I I I T T T
    L Z Z . O O J J J T
    S S T T T O O J Z Z
""")

#: A shaft one column wide, with no room to turn.
SHAFT = well_from("\n".join(["J J J J . J J J J J"] * 6))


def copy(well):
    """A copy for one check, so a learner's changes can't reach the next one."""
    return [list(row) for row in well]


def about(piece, well=None):
    """What a check about a piece shows: the piece, and the well with it in."""
    context = [("piece", describe_piece(piece))]
    if well is not None:
        context.append(("well (# is the piece)", draw_well(well, cells_in(piece))))
    return context


def show_well(well, label="well"):
    return [(label, draw_well(well))]


def move_piece_checks(rules):
    t = piece_at("T", 3, 0)

    def move(dx, dy, expected):
        return check(f"move_piece(piece, {dx}, {dy})", lambda: rules.move_piece(t, dx, dy), describe_piece(expected), describe_piece, about(t))

    def unchanged():
        piece = piece_at("T", 3, 0)
        rules.move_piece(piece, 1, 1)
        return piece

    return [
        move(0, 1, piece_at("T", 3, 1)),
        move(-1, 0, piece_at("T", 2, 0)),
        move(2, 5, piece_at("T", 5, 5)),
        check("piece after move_piece(piece, 1, 1)", unchanged, describe_piece(t), describe_piece, about(t)),
    ]


def cells_of_checks(rules):
    def cells(piece, expected, where):
        return check(f"cells_of(piece), where piece is {where}", lambda: rules.cells_of(piece), describe_cells(expected), describe_cells, about(piece))

    return [
        cells(piece_at("T", 0, 0), [Cell(1, 0), Cell(0, 1), Cell(1, 1), Cell(2, 1)], "a T in the top left corner"),
        cells(piece_at("T", 3, 5), [Cell(4, 5), Cell(3, 6), Cell(4, 6), Cell(5, 6)], "a T with its box at col=3, row=5"),
        cells(piece_at("I", 3, 0), [Cell(3, 1), Cell(4, 1), Cell(5, 1), Cell(6, 1)], "an I at the top"),
        cells(piece_at("L", 6, 10, L_LEFT), [Cell(6, 10), Cell(7, 10), Cell(7, 11), Cell(7, 12)], "an L that has been turned"),
    ]


def fits_checks(rules):
    middle = cells_in(piece_at("T", 3, 5))
    corners = [Cell(0, 0), Cell(COLS - 1, 0), Cell(0, ROWS - 1), Cell(COLS - 1, ROWS - 1)]
    outside = [Cell(-1, 5), Cell(COLS, 5), Cell(5, ROWS), Cell(5, -1)]
    on_block = cells_in(piece_at("T", 3, 17))
    on_top = cells_in(piece_at("T", 3, 16))

    def show(well, cells):
        """The cells, and the well with them marked."""
        return [("cells", describe_cells(cells)), ("well (# marks the cells)", draw_well(well, cells))]

    def each(results):
        return ", ".join(map(repr, results))

    return [
        check(
            "fits(well, cells), where the well is empty and the cells are in the middle",
            lambda: rules.fits(copy(EMPTY), middle),
            "True",
            repr,
            show(EMPTY, middle),
        ),
        check(
            "fits(well, [cell]) for each corner of the empty well: " + ", ".join(map(describe_cell, corners)),
            lambda: [rules.fits(copy(EMPTY), [cell]) for cell in corners],
            "True, True, True, True",
            each,
        ),
        check(
            "fits(well, [cell]) for a cell just outside each side of the empty well: " + ", ".join(map(describe_cell, outside)),
            lambda: [rules.fits(copy(EMPTY), [cell]) for cell in outside],
            "False, False, False, False",
            each,
        ),
        check("fits(well, cells), where one of the cells has a block on it", lambda: rules.fits(copy(PILE), on_block), "False", repr, show(PILE, on_block)),
        check("fits(well, cells), where the cells are right on top of the blocks", lambda: rules.fits(copy(PILE), on_top), "True", repr, show(PILE, on_top)),
    ]


def lock_piece_checks(rules):
    bottom = piece_at("T", 3, 18)
    on_pile = piece_at("T", 3, 16)

    def unchanged():
        well = copy(PILE)
        rules.lock_piece(well, on_pile)
        return well

    return [
        check(
            "lock_piece(well, piece), where the well is empty",
            lambda: rules.lock_piece(copy(EMPTY), bottom),
            draw_well(well_from("""
                . . . . T . . . . .
                . . . T T T . . . .
            """)),
            draw_well,
            about(bottom, EMPTY),
        ),
        check(
            "lock_piece(well, piece), where the piece lies on other blocks",
            lambda: rules.lock_piece(copy(PILE), on_pile),
            draw_well(well_from("""
                . . . . T . . . . .
                . . . T T T . . . .
                . . . . O O . . . .
                J J J . O O . L L L
            """)),
            draw_well,
            about(on_pile, PILE),
        ),
        check("well after lock_piece(well, piece)", unchanged, draw_well(PILE), draw_well, about(on_pile, PILE)),
    ]


def drop_distance_checks(rules):
    def drop(piece, well, expected, where):
        return check(f"drop_distance(well, piece), where {where}", lambda: rules.drop_distance(copy(well), piece), repr(expected), repr, about(piece, well))

    return [
        drop(piece_at("T", 3, 0), EMPTY, 18, "the well is empty"),
        drop(piece_at("T", 3, 0), PILE, 16, "the piece is above an O"),
        drop(piece_at("O", 0, 0), PILE, 17, "the piece is above a J"),
        drop(piece_at("T", 3, 16), PILE, 0, "the piece has landed already"),
    ]


def rotate_checks(rules):
    t = piece_at("T", 3, 5)
    i = piece_at("I", 3, 0)

    def unchanged():
        # Blocks in a list, which a function could change by mistake.
        piece = piece_at("T", 3, 5, list(BLOCKS["T"]))
        rules.rotate(piece)
        return piece

    return [
        check("rotate(piece), where piece is a T", lambda: rules.rotate(t), describe_piece(piece_at("T", 3, 5, T_RIGHT)), describe_piece, about(t)),
        check("rotate(rotate(piece)), where piece is a T", lambda: rules.rotate(rules.rotate(t)), describe_piece(piece_at("T", 3, 5, T_DOWN)), describe_piece, about(t)),
        check("rotate(piece), where piece is an I", lambda: rules.rotate(i), describe_piece(piece_at("I", 3, 0, I_UP)), describe_piece, about(i)),
        check("piece after rotate(piece)", unchanged, describe_piece(t), describe_piece, about(t)),
    ]


def wall_kick_checks(rules):
    def kick(piece, well, expected, where):
        return check(f"wall_kick(well, piece), where {where}", lambda: rules.wall_kick(copy(well), piece), describe_piece(expected), describe_piece, about(piece, well))

    return [
        kick(piece_at("T", 3, 5, T_RIGHT), EMPTY, piece_at("T", 3, 5, T_RIGHT), "the piece fits where it is"),
        kick(piece_at("T", -1, 10, T_DOWN), EMPTY, piece_at("T", 0, 10, T_DOWN), "the piece pokes out on the left"),
        kick(piece_at("T", 8, 10, T_DOWN), EMPTY, piece_at("T", 7, 10, T_DOWN), "the piece pokes out on the right"),
        kick(piece_at("I", -2, 10), EMPTY, piece_at("I", 0, 10), "an I pokes out 2 columns on the left"),
        kick(piece_at("I", 2, 15), SHAFT, None, "an I in a narrow shaft can't lie down"),
    ]


def full_rows_checks(rules):
    top_full = [["I"] * COLS, *copy(EMPTY)[1:]]

    def rows(well, expected, where):
        return check(f"full_rows(well), where {where}", lambda: rules.full_rows(copy(well)), describe_rows(expected), describe_rows, show_well(well))

    return [
        rows(EMPTY, [], "the well is empty"),
        rows(
            well_from("""
                . . . . . . . . . .
                Z Z L L L O O I I I
            """),
            [19],
            "the bottom row is full",
        ),
        rows(TWO_FULL, [17, 19], "two rows are full"),
        rows(top_full, [0], "the top row is full"),
    ]


def clear_rows_checks(rules):
    bottom_full = well_from("""
        . . . . . . . . . .
        . . . J . . . . . .
        Z Z L L L O O I I I
    """)

    def unchanged():
        well = copy(TWO_FULL)
        rules.clear_rows(well, [17, 19])
        return well

    return [
        check("clear_rows(well, [19])", lambda: rules.clear_rows(copy(bottom_full), [19]), draw_well(well_from(". . . J . . . . . .")), draw_well, show_well(bottom_full)),
        check("clear_rows(well, [17, 19])", lambda: rules.clear_rows(copy(TWO_FULL), [17, 19]), draw_well(well_from("L Z Z . O O J J J T")), draw_well, show_well(TWO_FULL)),
        check("clear_rows(well, [])", lambda: rules.clear_rows(copy(PILE), []), draw_well(PILE), draw_well, show_well(PILE)),
        check("well after clear_rows(well, [17, 19])", unchanged, draw_well(TWO_FULL), draw_well, show_well(TWO_FULL)),
    ]


def score_for_checks(rules):
    return [
        check(f"score_for({lines}, {level})", lambda lines=lines, level=level: rules.score_for(lines, level), repr(points))
        for lines, level, points in [(1, 1, 100), (2, 1, 400), (4, 1, 1600), (3, 5, 4500), (0, 3, 0)]
    ]


def describe_speed(speed) -> str:
    """Speeds as Python writes a float, so 3 and 3.0 look the same."""
    if isinstance(speed, (int, float)) and not isinstance(speed, bool):
        return repr(float(speed))
    return repr(speed)


def speed_for_checks(rules):
    return [
        check(f"speed_for({level})", lambda level=level: rules.speed_for(level), repr(speed), describe_speed)
        for level, speed in [(1, 1.0), (2, 1.5), (5, 3.0), (19, 10.0), (30, 10.0)]
    ]


def next_from_bag_checks(rules):
    def draw(bag, random, expected):
        return check(
            f"next_from_bag({describe_bag(bag)}, lambda: {random})",
            lambda: rules.next_from_bag(list(bag), lambda: random),
            describe_draw(expected),
            describe_draw,
        )

    def unchanged():
        bag = ["T", "S", "Z"]
        rules.next_from_bag(bag, lambda: 0.5)
        return bag

    return [
        draw(["T", "S", "Z"], 0, Draw("T", ["S", "Z"])),
        draw(["T", "S", "Z"], 0.5, Draw("S", ["T", "Z"])),
        draw(["T", "S", "Z"], 0.99, Draw("Z", ["T", "S"])),
        draw([], 0.5, Draw("S", ["I", "O", "T", "Z", "J", "L"])),
        check("bag after next_from_bag(bag, lambda: 0.5), where bag is ['T', 'S', 'Z']", unchanged, describe_bag(["T", "S", "Z"]), describe_bag),
    ]


STEPS = [
    Step("move_piece", "step01_move_piece.py", "Move a piece some columns to the side and some rows down.",
         "replace(piece, col=piece.col + dx, row=...) makes a copy of the piece with a new col and row, and leaves the shape and the blocks as they are.",
         "Press an arrow key: a square falls down the well, and Left and Right move it. It slides out through the walls, and it vanishes when it lands. Those come next.",
         move_piece_checks),
    Step("cells_of", "step02_cells_of.py", "Find the four cells of the well that a piece is on.",
         "A list comprehension makes one cell for each block: [Cell(piece.col + block.col, ...) for block in piece.blocks].",
         "Play a few pieces: they have their shapes now, and the Next box shows the one that comes after. They still slide through the walls.",
         cells_of_checks),
    Step("fits", "step03_fits.py", "Find out whether every cell is inside the well and empty.",
         "A for loop over cells can return False as soon as one cell is off the well or taken, and return True after the loop. Check the walls first: 0 <= cell.col < COLS is True if the column is inside the well, and only then is well[cell.row][cell.col] safe to read.",
         "Move a piece against a wall: it stops there. Pieces still vanish when they land.",
         fits_checks),
    Step("lock_piece", "step04_lock_piece.py", "Put a piece's blocks into the well, marked with its shape.",
         "rows = [list(row) for row in well] is a copy you can change. for cell in cells_of(piece): goes through the cells: set rows[cell.row][cell.col] to piece.shape, and return rows after the loop.",
         "Pieces land and pile up. Let the pile grow to the top: when a new piece doesn't fit, the game is over. Full rows stay for now.",
         lock_piece_checks),
    Step("drop_distance", "step05_drop_distance.py", "Count how many rows a piece can fall before it lands.",
         "distance = 0, then while distance < ROWS and fits(well, cells_of(move_piece(piece, 0, distance + 1))): add 1 to distance. Each time round, it tries one row further.",
         "An outline under the piece shows where it will land, and Space drops it there at once.",
         drop_distance_checks),
    Step("rotate", "step06_rotate.py", "Turn a piece a quarter turn clockwise in its box.",
         "size = BOX_SIZES[piece.shape]. Then return replace(piece, blocks=[Cell(..., ...) for block in piece.blocks]), with the formula from the comment.",
         "Press Up or X: the piece turns. Right next to a wall it may not turn yet, if it would poke out.",
         rotate_checks),
    Step("wall_kick", "step07_wall_kick.py", "Find a place for a turned piece: where it is, or 1 or 2 columns to the side.",
         "for dx in [0, -1, 1, -2, 2]: moved = move_piece(piece, dx, 0) ... Inside the loop, return moved if fits(well, cells_of(moved)) is True.",
         "Move a piece against a wall and turn it: it slides over to make room. Even a long I standing against the wall can lie down.",
         wall_kick_checks),
    Step("full_rows", "step08_full_rows.py", "Find the rows that have no empty square.",
         "for index, row in enumerate(well): goes through the rows with their numbers. None in row is True if the row has an empty square. Append the index of each full row to a list.",
         "Fill a whole row: it flashes, and Lines goes up by one. It doesn't go away yet.",
         full_rows_checks),
    Step("clear_rows", "step09_clear_rows.py", "Take rows out of the well, and add as many empty rows on top.",
         "[row for index, row in enumerate(well) if index not in rows] keeps the rows that stay. Then a for loop can append [None] * COLS to a list of empty rows, once for every row that went.",
         "Fill a row: it flashes and goes, and everything above it moves down. Try clearing two or more at once!",
         clear_rows_checks),
    Step("score_for", "step10_score_for.py", "Score points for rows cleared at once, at a level.",
         "lines * lines is the number of rows times itself. Multiply that by 100 and by level.",
         "Clear rows and watch the Score. Two rows at once are worth four times as much as one!",
         score_for_checks),
    Step("speed_for", "step11_speed_for.py", "Make pieces fall faster at higher levels.",
         "(level - 1) / 2 is how much faster than at level 1. min(a, b) gives the smaller of two numbers, so min(speed, 10) is never more than 10.",
         "Clear ten rows: you reach Level 2, and the pieces fall faster. How far can you get?",
         speed_for_checks),
    Step("next_from_bag", "step12_next_from_bag.py", "Pick a random shape from the bag, and take it out.",
         "index = int(random() * len(shapes)) is a random position. [shape for each, shape in enumerate(shapes) if each != index] is a new list without the shape at that position.",
         "The pieces come in a new order every time, and every seven pieces bring each shape once. Have a good game!",
         next_from_bag_checks),
]
