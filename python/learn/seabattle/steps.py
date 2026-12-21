"""The steps of Sea Battle, in order, with the checks that tell when each one works."""

from __future__ import annotations

from random import Random

from games.seabattle.drawing import KEY, cells_of, draw_grid, draw_sea, fleet_problems, has, ship
from games.seabattle.model import SIZE, Cell, Ship
from games.shared.checks import Step, check


def sea_context(fleet, shots=()):
    """The context for a check about a fleet and the shots at it."""
    return [("grid (row 0 is the top row)", draw_sea(fleet, shots)), ("key", KEY)]


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    try:
        cells = sorted((Cell(*cell) for cell in cells), key=lambda cell: (cell.row, cell.col))
    except (TypeError, ValueError):
        return repr(cells)
    return "\n".join(repr(cell) for cell in cells) or "an empty list"


def write_cells(cells) -> str:
    """A list of cells as it would be written in code."""
    return "[" + ", ".join(repr(cell) for cell in cells) + "]"


ALL = [Cell(index % SIZE, index // SIZE) for index in range(SIZE * SIZE)]


def describe_ship_in(fleet):
    """The letter of a ship in its fleet, the way draw_sea shows it."""

    def describe(found) -> str:
        if not isinstance(found, tuple):
            return repr(found)
        if found not in fleet:
            return "a ship that isn’t in the fleet"
        return f"ship {'abcdefghij'[fleet.index(found)]}"

    return describe


def as_ship(value) -> Ship | None:
    try:
        start, length, direction = value
        return Ship(Cell(*start), length, direction)
    except (TypeError, ValueError):
        return None


def describe_fleet(fleet) -> str:
    """What is right and wrong about a fleet."""
    try:
        fleet = list(fleet)
    except TypeError:
        return repr(fleet)
    ships = [as_ship(each) for each in fleet]
    for index, (each, made) in enumerate(zip(fleet, ships)):
        if made is None:
            return f"ship {index + 1} is {each!r}"
    problems = fleet_problems(ships)
    lengths = " ".join(str(each.length) for each in ships)
    return f"{len(ships)} ships, lengths {lengths}\n" + ("\n".join(problems) if problems else "none off the grid or touching")


FINE = "5 ships, lengths 5 4 3 3 2\nnone off the grid or touching"

#: Two ships a little apart.
PAIR = [ship(2, 2, 3), ship(7, 5, 4, "down")]

#: Three ships: across, down and a short one in the top row.
TRIO = [ship(1, 1, 4, "down"), ship(4, 6, 3), ship(8, 0, 2, "down")]

#: Three ships to sink.
TARGETS = [ship(0, 0, 3), ship(5, 2, 2, "down"), ship(2, 6, 4)]
A, B, C = (cells_of(each) for each in TARGETS)


def ship_cells_checks(rules):
    def cells(each):
        return check(f"ship_cells({each!r})", lambda: rules.ship_cells(each), describe_cells(cells_of(each)), describe_cells)

    return [cells(each) for each in [ship(2, 3, 3), ship(7, 5, 4, "down"), ship(0, 0, 2), ship(9, 8, 5, "down")]]


def fits_on_grid_checks(rules):
    def fits(cells, expected):
        return check(f"fits_on_grid({write_cells(cells)})", lambda: rules.fits_on_grid(cells), repr(expected))

    return [
        fits([Cell(0, 0), Cell(1, 0)], True),
        fits([Cell(9, 7), Cell(9, 8), Cell(9, 9)], True),
        fits([Cell(8, 4), Cell(9, 4), Cell(10, 4)], False),
        fits([Cell(3, 9), Cell(3, 10)], False),
        fits([Cell(-1, 5), Cell(0, 5)], False),
    ]


def touches_fleet_checks(rules):
    def touches(cells, expected):
        context = [("fleet (a, b) and cells (*)", draw_sea(PAIR, [], cells))]
        return check(f"touches_fleet({write_cells(cells)}, fleet)", lambda: rules.touches_fleet(cells, PAIR), repr(expected), repr, context)

    return [
        touches([Cell(3, 2)], True),
        touches([Cell(0, 3), Cell(1, 3)], True),
        touches([Cell(6, 0), Cell(6, 1), Cell(6, 2)], False),
        touches([Cell(8, 9), Cell(9, 9)], True),
        check("touches_fleet([Cell(col=0, row=0)], [])", lambda: rules.touches_fleet([Cell(0, 0)], []), "False"),
    ]


def random_fleet_checks(rules):
    def twice(first, second):
        return [rules.random_fleet(Random(first).random), rules.random_fleet(Random(second).random)]

    def same(pair) -> str:
        return "the same fleet" if repr(pair[0]) == repr(pair[1]) else "different fleets"

    def directions(fleets) -> str:
        found = {getattr(each, "direction", None) for fleet in fleets for each in fleet}
        if "across" in found and "down" in found:
            return "ships across and ships down"
        return "only ships across" if "across" in found else "only ships down" if "down" in found else "no ships"

    return [
        check("random_fleet(random)", lambda: rules.random_fleet(Random(1).random), FINE, describe_fleet),
        check("random_fleet(lambda: 0.9999)", lambda: rules.random_fleet(lambda: 0.9999), FINE, describe_fleet),
        check("random_fleet(random) twice, with the same random numbers", lambda: twice(2, 2), "the same fleet", same),
        check("random_fleet(random) twice, with other random numbers", lambda: twice(3, 4), "different fleets", same),
        check(
            "random_fleet(random) for 10 different random numbers",
            lambda: [rules.random_fleet(Random(seed + 10).random) for seed in range(10)],
            "ships across and ships down",
            directions,
        ),
    ]


def has_cell_checks(rules):
    two = [Cell(2, 3), Cell(4, 5)]

    def find(cells, cell, expected):
        return check(f"has_cell({write_cells(cells)}, {cell!r})", lambda: rules.has_cell(cells, cell), repr(expected))

    return [
        find(two, Cell(4, 5), True),
        find(two, Cell(2, 3), True),
        find(two, Cell(5, 4), False),
        find(two, Cell(2, 5), False),
        find([], Cell(0, 0), False),
    ]


def ship_at_checks(rules):
    def at(cell, expected):
        return check(f"ship_at(fleet, {cell!r})", lambda: rules.ship_at(TRIO, cell), expected, describe_ship_in(TRIO), sea_context(TRIO))

    return [
        at(Cell(1, 3), "ship a"),
        at(Cell(6, 6), "ship b"),
        at(Cell(8, 0), "ship c"),
        at(Cell(2, 3), "None"),
        at(Cell(7, 6), "None"),
    ]


def is_sunk_checks(rules):
    across = ship(3, 4, 3)
    down = ship(6, 1, 2, "down")

    def sunk(each, shots, expected):
        return check(f"is_sunk(ship a, shots), with shots {write_cells(shots)}", lambda: rules.is_sunk(each, shots), repr(expected), repr, sea_context([each], shots))

    return [
        sunk(across, [Cell(4, 4), Cell(9, 9), Cell(5, 4), Cell(3, 4)], True),
        sunk(across, [Cell(3, 4), Cell(4, 4)], False),
        sunk(across, [], False),
        sunk(down, [Cell(6, 2), Cell(6, 1)], True),
        sunk(down, [Cell(6, 1), Cell(7, 1)], False),
    ]


def ships_left_checks(rules):
    def left(shots, expected):
        return check("ships_left(fleet, shots)", lambda: rules.ships_left(TARGETS, shots), repr(expected), repr, sea_context(TARGETS, shots))

    return [
        left([], 3),
        left([*A, Cell(9, 9)], 2),
        left([*C, B[0], *A], 1),
        left([*B, *C, *A], 0),
        check("ships_left([], [])", lambda: rules.ships_left([], []), "0"),
    ]


def fleet_sunk_checks(rules):
    def sunk(shots, expected):
        return check("fleet_sunk(fleet, shots)", lambda: rules.fleet_sunk(TARGETS, shots), repr(expected), repr, sea_context(TARGETS, shots))

    return [
        sunk([*C, *A, *B], True),
        sunk([*C, *A, B[1], Cell(9, 0)], False),
        sunk([], False),
    ]


def computer_shot_checks(rules):
    randoms = [0, 0.2, 0.4, 0.6, 0.99]

    def different_squares(cells) -> str:
        count = len({repr(cell) for cell in cells})
        return "the same square every time" if count == 1 else f"{count} different squares"

    def in_bottom_rows(cells) -> str:
        bottom = all(getattr(cell, "row", None) in (8, 9) for cell in cells)
        return f"{different_squares(cells)}\n{'all' if bottom else 'not all'} in rows 8 and 9"

    def describe_both(cells) -> str:
        if all(cell is not None for cell in cells):
            return describe_cells(cells)
        return "\n".join(repr(cell) for cell in cells)

    top_rows = [cell for cell in ALL if cell.row < 8]
    two_left = [cell for cell in ALL if not has([Cell(3, 4), Cell(9, 9)], cell)]
    shots_context = [("shots (o)", draw_grid(lambda cell: "o" if has(two_left, cell) else "."))]
    return [
        check(
            "computer_shot([], random), with 5 different random numbers",
            lambda: [rules.computer_shot([], lambda number=number: number) for number in randoms],
            "5 different squares",
            different_squares,
        ),
        check(
            "computer_shot(shots, random), with 5 different random numbers, where shots has every square of rows 0 to 7",
            lambda: [rules.computer_shot(top_rows, lambda number=number: number) for number in randoms],
            "5 different squares\nall in rows 8 and 9",
            in_bottom_rows,
        ),
        check(
            "computer_shot(shots, lambda: 0) and computer_shot(shots, lambda: 0.99), with 2 squares left",
            lambda: [rules.computer_shot(two_left, lambda: 0), rules.computer_shot(two_left, lambda: 0.99)],
            describe_cells([Cell(3, 4), Cell(9, 9)]),
            describe_both,
            shots_context,
        ),
        check("computer_shot(shots, random), where shots has every square", lambda: rules.computer_shot(ALL, Random(5).random), "None"),
    ]


def cells_around_checks(rules):
    cases = [
        (Cell(4, 5), [Cell(3, 5), Cell(5, 5), Cell(4, 4), Cell(4, 6)]),
        (Cell(0, 0), [Cell(1, 0), Cell(0, 1)]),
        (Cell(9, 4), [Cell(8, 4), Cell(9, 3), Cell(9, 5)]),
        (Cell(6, 9), [Cell(5, 9), Cell(7, 9), Cell(6, 8)]),
    ]
    return [check(f"cells_around({cell!r})", lambda cell=cell: rules.cells_around(cell), describe_cells(expected), describe_cells) for cell, expected in cases]


STEPS = [
    Step("ship_cells", "step01_ship_cells.py", "List the squares a ship covers.",
         "Make an empty list, and a for loop over range(ship.length): i counts from 0 up to, but not including, the length. For a ship across, append Cell(ship.start.col + i, ship.start.row). For a ship down, add i to the row instead.",
         "Place your fleet: every ship is as long as it should be. Press Turn, or the R key, to place one down instead of across.",
         ship_cells_checks),
    Step("fits_on_grid", "step02_fits_on_grid.py", "Check that a ship stays on the grid.",
         "Loop over cells and return False as soon as one is off the grid; after the loop, return True. 0 <= cell.col < SIZE checks a column in one go. Or all(...) does it in one line: it is True when every item is.",
         "Point at the right or bottom edge of your grid: a ship that would stick out turns red and dashed, and won’t go there.",
         fits_on_grid_checks),
    Step("touches_fleet", "step03_touches_fleet.py", "Keep a new ship away from the others.",
         "Three loops, one inside the other: over the ships of fleet, over the squares of each ship (from ship_cells), and over cells. Return True as soon as abs(cell.col - taken.col) and abs(cell.row - taken.row) are both 1 or less. After the loops, return False.",
         "Try to place a ship on another one, or right next to it: it turns red and won’t go there. Ships need water between them, even at the corners.",
         touches_fleet_checks),
    Step("random_fleet", "step04_random_fleet.py", "Put a whole fleet at random places.",
         "int(random() * len(options)) is a random position in the list options, and options[position] is the ship at that position. Stuck? Follow the numbered plan in the file, one line of it at a time.",
         "Press Random a few times: your fleet lands somewhere new every time. The computer hides its fleet at random too now.",
         random_fleet_checks),
    Step("has_cell", "step05_has_cell.py", "Find out whether a list has a certain square.",
         "One line does it: return cell in cells. Or loop over cells, and return True as soon as one has the same col and row as cell.",
         "Start a battle and click a square you fired at before: nothing happens. And the computer moves on from A1 now, along the top row.",
         has_cell_checks),
    Step("ship_at", "step06_ship_at.py", "Find the ship on a square.",
         "Loop over the ships of fleet, and return the first one for which has_cell(ship_cells(ship), cell) is True. After the loop, return None.",
         "Fire at the enemy waters until you hit something: a hit gets a red marker with a cross. The computer’s hits on your ships show too.",
         ship_at_checks),
    Step("is_sunk", "step07_is_sunk.py", "Find out whether a ship is sunk.",
         "all(has_cell(shots, cell) for cell in ship_cells(ship)) is True when every square of the ship is in shots.",
         "Hit every square of an enemy ship: it sinks and shows on their grid, dark red. Its picture beside Enemy waters is crossed out.",
         is_sunk_checks),
    Step("ships_left", "step08_ships_left.py", "Count the ships that are still afloat.",
         "Start a count at 0, and add 1 for each ship of fleet where not is_sunk(ship, shots). Or take len() of a list comprehension with an if at its end.",
         "Sink a ship: the Their ships counter at the top goes down. Your ships goes down when the computer sinks one of yours.",
         ships_left_checks),
    Step("fleet_sunk", "step09_fleet_sunk.py", "Find out whether a whole fleet is sunk.",
         "all(is_sunk(ship, shots) for ship in fleet) is True when every ship is sunk. Or use your ships_left from the step before.",
         "Sink all five enemy ships to win! The game counts your wins and losses, for each level.",
         fleet_sunk_checks),
    Step("computer_shot", "step10_computer_shot.py", "Let the computer fire at a random free square.",
         "Append every free Cell(col, row) to a list, say free. If free is empty, return None. Otherwise free[int(random() * len(free))] is a random square from it.",
         "Play on Easy: the computer’s shots land all over your grid now. On Hard it fires at every other square, all over the grid too.",
         computer_shot_checks),
    Step("cells_around", "step11_cells_around.py", "List the squares next to a square.",
         "Make the four cells, such as Cell(col - 1, row) on the left, then keep the ones on the grid. Your fits_on_grid can tell you: fits_on_grid([each]).",
         "Play on Hard: once the computer hits one of your ships, it fires around the hit and follows the ship until it sinks. Can you still beat it?",
         cells_around_checks),
]
