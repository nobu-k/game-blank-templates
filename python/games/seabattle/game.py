"""The logic of Sea Battle as small functions, in the order in which the
exercises in learn/seabattle/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.seabattle.model import DIRECTIONS, FLEET, SIZE, Cell, Ship


def ship_cells(ship: Ship) -> list[Cell]:
    """The squares a ship covers, from its start onwards."""
    start, length, direction = ship
    cells = []
    for i in range(length):
        if direction == "across":
            cells.append(Cell(start.col + i, start.row))
        else:
            cells.append(Cell(start.col, start.row + i))
    return cells


def fits_on_grid(cells: list[Cell]) -> bool:
    """Whether every one of the cells is on the grid."""
    return all(0 <= col < SIZE and 0 <= row < SIZE for col, row in cells)


def touches_fleet(cells: list[Cell], fleet: list[Ship]) -> bool:
    """Whether any of the cells is on a ship of the fleet, or right next to one."""
    for ship in fleet:
        for taken in ship_cells(ship):
            for cell in cells:
                if abs(cell.col - taken.col) <= 1 and abs(cell.row - taken.row) <= 1:
                    return True
    return False


def random_fleet(random: Callable[[], float] = random.random) -> list[Ship]:
    """A ship of every length in FLEET, in that order, each at a random place
    where it fits on the grid and doesn't touch the ships before it."""
    fleet: list[Ship] = []
    for length in FLEET:
        options = []
        for row in range(SIZE):
            for col in range(SIZE):
                for direction in DIRECTIONS:
                    ship = Ship(Cell(col, row), length, direction)
                    cells = ship_cells(ship)
                    if fits_on_grid(cells) and not touches_fleet(cells, fleet):
                        options.append(ship)
        fleet.append(options[int(random() * len(options))])
    return fleet


def has_cell(cells: list[Cell], cell: Cell) -> bool:
    """Whether the list has a cell with the same column and row as cell."""
    return cell in cells


def ship_at(fleet: list[Ship], cell: Cell) -> Ship | None:
    """The ship of the fleet that covers cell, or None if none does."""
    for ship in fleet:
        if has_cell(ship_cells(ship), cell):
            return ship
    return None


def is_sunk(ship: Ship, shots: list[Cell]) -> bool:
    """Whether every square of the ship has been fired at."""
    return all(has_cell(shots, cell) for cell in ship_cells(ship))


def ships_left(fleet: list[Ship], shots: list[Cell]) -> int:
    """How many ships of the fleet are still afloat."""
    return len([ship for ship in fleet if not is_sunk(ship, shots)])


def fleet_sunk(fleet: list[Ship], shots: list[Cell]) -> bool:
    """Whether every ship of the fleet is sunk."""
    return all(is_sunk(ship, shots) for ship in fleet)


def computer_shot(shots: list[Cell], random: Callable[[], float] = random.random) -> Cell | None:
    """A random square that hasn't been fired at yet, or None if there is
    none left."""
    free = []
    for row in range(SIZE):
        for col in range(SIZE):
            if not has_cell(shots, Cell(col, row)):
                free.append(Cell(col, row))
    if not free:
        return None
    return free[int(random() * len(free))]


def cells_around(cell: Cell) -> list[Cell]:
    """The squares left, right, above and below cell that are on the grid."""
    col, row = cell
    around = [Cell(col - 1, row), Cell(col + 1, row), Cell(col, row - 1), Cell(col, row + 1)]
    return [each for each in around if fits_on_grid([each])]
