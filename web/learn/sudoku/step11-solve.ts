/**
 * Step 11: solve any puzzle
 *
 * This is the biggest step. Take your time!
 *
 * Return `grid` with every empty cell filled in so that nothing clashes, or
 * null if that can't be done. The Give up button shows what this returns.
 *
 * A computer can't think about a puzzle the way you do, but it can guess
 * very fast. Put a digit that fits in the first empty cell, and solve the
 * rest. If the rest can't be solved, the guess was wrong: try the next digit.
 * That's called backtracking. One way to write it:
 *
 *   1. Find the first empty cell: `const cell = grid.indexOf(0)`
 *   2. If there is none (`cell` is -1), the grid is full: return it.
 *   3. For each digit in `candidates(grid, cell)`:
 *        - put it in: `const next = setValue(grid, cell, digit)`
 *        - solve the rest by calling `solve(next)`
 *        - if that gives a grid and not null, return that grid.
 *   4. After the loop, return null: nothing fits in this cell, so a guess
 *      made earlier must be wrong. The call that made it tries its next
 *      digit.
 *
 * A function that calls itself is called recursive. Every call fills one more
 * cell, so it never goes deeper than 81 calls. What would happen without
 * point 2?
 *
 * Right now this returns null, so Give up says the solver found no solution.
 */
import type { Grid } from '../../src/games/sudoku/types.ts'
import { setValue } from './step04-setValue.ts'
import { candidates } from './step08-candidates.ts'

export function solve(grid: Grid): Grid | null {
  // TODO: replace this line.
  return null
}
