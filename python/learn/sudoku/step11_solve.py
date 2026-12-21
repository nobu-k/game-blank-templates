"""
Step 11: solve any puzzle

This is the biggest step. Take your time!

Return `grid` with every empty cell filled in so that nothing clashes, or
None if that can't be done. The Give up button shows what this returns.

A computer can't think about a puzzle the way you do, but it can guess
very fast. Put a digit that fits in the first empty cell, and solve the
rest. If the rest can't be solved, the guess was wrong: try the next digit.
That's called backtracking. One way to write it:

  1. If no cell is empty (0 not in grid), the grid is full: return it.
  2. Find the first empty cell: cell = grid.index(0)
  3. For each digit in candidates(grid, cell):
       - put it in: next_grid = set_value(grid, cell, digit)
       - solve the rest by calling solve(next_grid)
       - if that gives a grid and not None, return that grid.
  4. After the loop, return None: nothing fits in this cell, so a guess
     made earlier must be wrong. The call that made it tries its next
     digit.

A function that calls itself is called recursive. Every call fills one more
cell, so it never goes deeper than 81 calls. What would happen without
point 1?

Right now this returns None, so Give up says the solver found no solution.
"""

from games.sudoku.model import Grid
from learn.sudoku.step04_set_value import set_value
from learn.sudoku.step08_candidates import candidates


def solve(grid: Grid) -> Grid | None:
    # TODO: replace this line.
    return None
