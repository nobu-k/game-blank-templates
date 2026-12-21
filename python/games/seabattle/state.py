"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable, Literal

from games.seabattle.model import FLEET, SIZE, Cell, GameState, Level, Ship, ShotResult, Side, Tally

#: Every square of the grid, row by row.
ALL_CELLS: tuple[Cell, ...] = tuple(Cell(index % SIZE, index // SIZE) for index in range(SIZE * SIZE))

Problem = Literal["off the grid", "touching"]


def is_number(value) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


def as_cell(value) -> Cell | None:
    """value as a Cell, if it's a pair of whole numbers: a learner's function
    may give a plain tuple, or something else altogether."""
    try:
        col, row = value
    except (TypeError, ValueError):
        return None
    return Cell(col, row) if is_number(col) and is_number(row) else None


def is_on_grid(cell) -> bool:
    cell = as_cell(cell)
    return cell is not None and 0 <= cell.col < SIZE and 0 <= cell.row < SIZE


def on_grid(cells) -> list[Cell]:
    """The cells that are on the grid. Learners' code may make others."""
    return [Cell(*cell) for cell in cells if is_on_grid(cell)]


def start_game(rules: ModuleType, level: Level, tally: Tally, random: Callable[[], float] = randomness.random) -> GameState:
    return GameState(level, tally, "placing", "across", (), tuple(rules.random_fleet(random)), (), ())


def next_ship(state: GameState, cell: Cell) -> Ship | None:
    """The next ship to place, starting at cell, or None if none is left."""
    placed = len(state.player_fleet)
    if state.phase != "placing" or placed >= len(FLEET):
        return None
    return Ship(cell, FLEET[placed], state.direction)


def placement_problem(rules: ModuleType, ship: Ship, fleet) -> Problem | None:
    """Why a ship can't go where it is, or None if it can."""
    cells = rules.ship_cells(ship)
    if not rules.fits_on_grid(cells):
        return "off the grid"
    if rules.touches_fleet(cells, list(fleet)):
        return "touching"
    return None


def is_fleet_complete(fleet) -> bool:
    return len(fleet) >= len(FLEET)


def shot_result(rules: ModuleType, fleet, shots, cell: Cell) -> ShotResult:
    """What a shot at cell found, once shots (which include it) were fired."""
    ship = rules.ship_at(list(fleet), cell)
    if ship is None:
        return "miss"
    return "sunk" if rules.is_sunk(ship, list(shots)) else "hit"


def winner_of(rules: ModuleType, state: GameState) -> Side | None:
    """Who sank the other's whole fleet, if anyone has yet."""
    if state.phase != "battle":
        return None
    if rules.fleet_sunk(list(state.computer_fleet), list(state.player_shots)):
        return "player"
    if rules.fleet_sunk(list(state.player_fleet), list(state.computer_shots)):
        return "computer"
    return None


def whose_turn(rules: ModuleType, state: GameState) -> Side | None:
    """You fire first, then the two of you take turns."""
    if state.phase != "battle" or winner_of(rules, state) is not None:
        return None
    return "player" if len(state.player_shots) <= len(state.computer_shots) else "computer"


def add_result(rules: ModuleType, state: GameState) -> GameState:
    """The tally with this game's result added, once it has a winner."""
    winner = winner_of(rules, state)
    if winner is None:
        return state
    score = state.tally[state.level]
    score = replace(score, wins=score.wins + 1) if winner == "player" else replace(score, losses=score.losses + 1)
    return replace(state, tally={**state.tally, state.level: score})


# What you and the computer can do. Each returns the state as it is when the
# move isn't allowed.


def place(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    ship = next_ship(state, cell)
    if ship is None or placement_problem(rules, ship, state.player_fleet) is not None:
        return state
    return replace(state, player_fleet=(*state.player_fleet, ship))


def turn(state: GameState) -> GameState:
    if state.phase != "placing":
        return state
    return replace(state, direction="down" if state.direction == "across" else "across")


def undo(state: GameState) -> GameState:
    if state.phase != "placing" or not state.player_fleet:
        return state
    return replace(state, player_fleet=state.player_fleet[:-1])


def random_placement(rules: ModuleType, state: GameState, random: Callable[[], float] = randomness.random) -> GameState:
    if state.phase != "placing":
        return state
    return replace(state, player_fleet=tuple(rules.random_fleet(random)))


def start_battle(state: GameState) -> GameState:
    if state.phase != "placing" or not is_fleet_complete(state.player_fleet):
        return state
    return replace(state, phase="battle")


def fire(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """You fire at cell on the computer's grid."""
    if whose_turn(rules, state) != "player" or not is_on_grid(cell):
        return state
    if rules.has_cell(list(state.player_shots), cell):
        return state
    return add_result(rules, replace(state, player_shots=(*state.player_shots, Cell(*cell))))


def computer_fire(rules: ModuleType, state: GameState, cell) -> GameState:
    """The computer fires at cell on your grid."""
    if whose_turn(rules, state) != "computer" or not is_on_grid(cell):
        return state
    return add_result(rules, replace(state, computer_shots=(*state.computer_shots, Cell(*cell))))


def new_game(rules: ModuleType, state: GameState, random: Callable[[], float] = randomness.random) -> GameState:
    return start_game(rules, state.level, state.tally, random)


def choose_level(rules: ModuleType, state: GameState, level: Level) -> GameState:
    if whose_turn(rules, state) is not None:
        return state
    return replace(state, level=level)


def beyond(cell: Cell, middle: Cell) -> Cell:
    """The square on the other side of middle from cell."""
    return Cell(2 * middle.col - cell.col, 2 * middle.row - cell.row)


def computer_target(
    rules: ModuleType,
    fleet,
    shots,
    level: Level,
    random: Callable[[], float] = randomness.random,
) -> Cell | None:
    """Where the computer fires next at fleet, your fleet, after shots. It
    only uses what you'd tell it across the table: miss, hit or sunk.

    - Easy: any square it hasn't fired at.
    - Hard: next to a hit on a ship that isn't sunk yet, in line with two hits
      if it has them. Otherwise only every other square, like the black
      squares of a chessboard: even the shortest ship covers one of those.

    None if it finds no square.
    """
    fleet, shots = list(fleet), list(shots)
    if level == "easy":
        return rules.computer_shot(shots, random)

    def pick(options):
        return options[int(random() * len(options))]

    sunk = [ship for ship in fleet if rules.is_sunk(ship, shots)]
    open_hits = []
    for cell in shots:
        ship = rules.ship_at(fleet, cell)
        if ship is not None and not rules.is_sunk(ship, shots):
            open_hits.append(cell)

    def is_open(cell) -> bool:
        # Ships never touch, so nothing can be next to a sunk ship.
        return is_on_grid(cell) and not rules.has_cell(shots, Cell(*cell)) and not rules.touches_fleet([Cell(*cell)], sunk)

    targets = [(Cell(*cell), hit) for hit in open_hits for cell in rules.cells_around(hit) if is_open(cell)]
    # Two hits side by side are on the same ship, and ships are straight.
    in_line = [(cell, hit) for cell, hit in targets if rules.has_cell(open_hits, beyond(cell, hit))]
    if in_line:
        return pick(in_line)[0]
    if targets:
        return pick(targets)[0]

    ruled_out = [cell for cell in ALL_CELLS if not is_open(cell)]
    odd_squares = [cell for cell in ALL_CELLS if (cell.col + cell.row) % 2 == 1]
    for taken in (ruled_out + odd_squares, ruled_out, shots):
        cell = rules.computer_shot(taken, random)
        if cell is not None:
            return cell
    return None
