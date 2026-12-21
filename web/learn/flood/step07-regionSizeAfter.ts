/**
 * Step 7: look ahead
 *
 * Before you pick a color, it helps to know what it would do. Return how
 * many squares your region would have after picking `color`:
 *
 *     board        after picking 1
 *     0 1 1 2      1 1 1 2
 *     0 2 1 2      1 2 1 2         The region has 7 squares now,
 *     3 3 1 0      3 3 1 0         so regionSizeAfter(board, 1) is 7.
 *     0 0 1 0      0 0 1 0
 *
 * Your own functions do the work: paint the region in `color` with
 * `recolor`, then find the region on the board that makes, and count its
 * squares. `recolor` makes a new board, so `board` itself stays as it is.
 *
 * Right now this gives back the size the region has now, as if no color
 * would ever add a square. The page uses this when you point at a color.
 */
import type { Board } from '../../src/games/flood/types.ts'
import { recolor } from './step03-recolor.ts'
import { region } from './step04-region.ts'

export function regionSizeAfter(board: Board, color: number): number {
  // TODO: replace this line.
  return region(board).length
}
