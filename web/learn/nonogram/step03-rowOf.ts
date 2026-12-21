/**
 * Step 3: take one row
 *
 * The numbers beside each row are its clue. The game works them out from the
 * hidden picture, one row at a time, so it needs each row on its own.
 *
 * Return the marks of row number `row` of `grid`, from left to right. Row 0
 * is the top one. Remember how the grid is built, from step 1.
 *
 * Right now this returns an empty list, so the game thinks every row of the
 * picture is empty, and every row's clue says 0.
 */
import type { Grid, Line } from '../../src/games/nonogram/types.ts'

export function rowOf(grid: Grid, row: number): Line {
  // TODO: replace this line.
  return []
}
