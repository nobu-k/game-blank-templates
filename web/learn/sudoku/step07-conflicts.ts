/**
 * Step 7: spot the digits that clash
 *
 * Return the numbers of all the cells whose digit is also in one of their
 * peers, in any order. The game shows those digits in red, with a red corner.
 *
 *     . 5 . | . . 2 | . 5 .
 *     . . . | . . . | . . .      The two 5s in the top row clash,
 *     . . 9 | . . . | . . .      so here the list is [1, 7].
 *     ...
 *
 * Empty cells (0) never clash, even though their peers have plenty of 0s.
 *
 * Right now this returns an empty list, so nothing turns red.
 */
import type { Grid } from '../../src/games/sudoku/types.ts'
import { peers } from './step06-peers.ts'

export function conflicts(grid: Grid): number[] {
  // TODO: replace this line.
  return []
}
