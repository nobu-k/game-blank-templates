"""The logic of Sudoku as small functions, in the order in which the
exercises in learn/sudoku/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.sudoku.model import Grid, Marks, Single


def row_of(cell: int) -> int:
    """The row of a cell, from 0 at the top to 8 at the bottom."""
    return cell // 9


def col_of(cell: int) -> int:
    """The column of a cell, from 0 on the left to 8 on the right."""
    return cell % 9


def box_of(cell: int) -> int:
    """The 3 × 3 box of a cell, numbered row by row like the cells: 0 1 2, 3 4 5, 6 7 8."""
    return row_of(cell) // 3 * 3 + col_of(cell) // 3


def set_value(grid: Grid, cell: int, value: int) -> Grid:
    """A new grid with value in cell. A 0 empties the cell."""
    new_grid = list(grid)
    new_grid[cell] = value
    return new_grid


def toggle_mark(marks: Marks, digit: int) -> Marks:
    """The pencil marks with digit added, or taken out if it's there already."""
    if digit in marks:
        return [mark for mark in marks if mark != digit]
    return [*marks, digit]


def peers(cell: int) -> list[int]:
    """The 20 other cells in the same row, column or box."""
    result = []
    for other in range(81):
        if other != cell and (row_of(other) == row_of(cell) or col_of(other) == col_of(cell) or box_of(other) == box_of(cell)):
            result.append(other)
    return result


def conflicts(grid: Grid) -> list[int]:
    """Every cell whose digit is also in one of its peers."""
    result = []
    for cell in range(81):
        digit = grid[cell]
        if digit != 0 and any(grid[peer] == digit for peer in peers(cell)):
            result.append(cell)
    return result


def candidates(grid: Grid, cell: int) -> list[int]:
    """The digits from 1 to 9 that none of the cell's peers holds."""
    taken = [grid[peer] for peer in peers(cell)]
    return [digit for digit in range(1, 10) if digit not in taken]


def single_candidate(grid: Grid) -> Single | None:
    """The first empty cell where only one digit fits, with that digit, or None."""
    for cell in range(81):
        if grid[cell] != 0:
            continue
        digits = candidates(grid, cell)
        if len(digits) == 1:
            return Single(cell, digits[0])
    return None


def is_solved(grid: Grid) -> bool:
    """Whether every cell has a digit and none of them clashes."""
    return 0 not in grid and len(conflicts(grid)) == 0


def solve(grid: Grid) -> Grid | None:
    """The grid with every empty cell filled in so that nothing clashes, or None
    if that can't be done. Tries each digit that fits in the first empty cell,
    and goes back to try the next one when a guess leads to a dead end."""
    if 0 not in grid:
        return grid
    cell = grid.index(0)
    for digit in candidates(grid, cell):
        solved = solve(set_value(grid, cell, digit))
        if solved is not None:
            return solved
    return None
