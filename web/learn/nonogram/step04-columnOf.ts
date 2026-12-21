/**
 * Step 4: take one column
 *
 * The numbers above each column work the same way. But the grid is a list of
 * rows, so a column isn't in there as one list. It's one mark from each row:
 *
 *     grid         columnOf(grid, 1)
 *
 *     # . x              .
 *     . # #              #
 *     . . #              .
 *
 * (In drawings like these, # is 'filled', x is 'crossed' and . is 'empty'.)
 *
 * Return the marks of column number `col` as a list, from the top row to the
 * bottom one: here, ['empty', 'filled', 'empty']. Column 0 is on the left.
 *
 * Right now this returns an empty list, so every column's clue says 0.
 */
import type { Grid, Line } from '../../src/games/nonogram/types.ts'

export function columnOf(grid: Grid, col: number): Line {
  // TODO: replace this line.
  return []
}
