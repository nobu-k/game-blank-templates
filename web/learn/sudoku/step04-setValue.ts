/**
 * Step 4: write a digit into a cell
 *
 * Return a new grid with `value` in `cell`, and every other cell the same as
 * in `grid`. A `value` of 0 empties the cell.
 *
 * Don't change `grid` itself: make a copy, change the copy and return that.
 * The solver in step 11 tries out digits on copies, and goes back to the grid
 * it had before when a guess doesn't work out. That only works if nobody
 * changes it.
 *
 * You don't have to protect the digits the puzzle came with: the game makes
 * sure that nobody types over those.
 *
 * Right now this returns the grid as it was, so typing a digit does nothing.
 */
import type { Grid } from '../../src/games/sudoku/types.ts'

export function setValue(grid: Grid, cell: number, value: number): Grid {
  // TODO: replace this line.
  return grid
}
