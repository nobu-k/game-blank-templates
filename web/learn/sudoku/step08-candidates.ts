/**
 * Step 8: list the digits that fit
 *
 * Return the digits from 1 to 9 that could go in `cell`: the ones that none
 * of its peers holds. Sudoku players call them its candidates. For the top
 * left cell of this grid, they're [2, 3, 6, 8]:
 *
 *     . 4 . | 7 . 9 | 1 5 .
 *     . . . | . 8 . | 7 4 .
 *     . . . | 5 . 4 | 2 . .
 *     ------+-------+------
 *     . . . | . 7 2 | 4 . .
 *     5 8 1 | . 4 . | 9 2 7
 *     . . 4 | 9 5 . | . . .
 *     ------+-------+------
 *     . . 2 | 6 . 3 | . . .
 *     . 7 8 | . 9 . | . . .
 *     . 9 3 | 8 . 7 | . 6 .
 *
 * Its row has 4, 7, 9, 1 and 5, its column a 5, and its box the 4 again.
 * That leaves 2, 3, 6 and 8.
 *
 * Right now this returns all nine digits, so the Fill marks button pencils
 * 1 to 9 into every empty cell.
 */
import type { Grid } from '../../src/games/sudoku/types.ts'
import { peers } from './step06-peers.ts'

export function candidates(grid: Grid, cell: number): number[] {
  // TODO: replace this line.
  return [1, 2, 3, 4, 5, 6, 7, 8, 9]
}
