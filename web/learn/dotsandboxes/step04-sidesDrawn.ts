/**
 * Step 4: count the sides of a box
 *
 * A box is an object `{ col, row }`: the column and the row of its top left
 * dot. These are its four sides:
 *
 *     ·───·      top:    { dir: 'across', col, row }
 *     │   │      bottom: { dir: 'across', col, row: row + 1 }
 *     ·───·      left:   { dir: 'down', col, row }
 *                right:  { dir: 'down', col: col + 1, row }
 *
 * Return how many of them are in `lines`, the lines drawn so far: a number
 * from 0 to 4. Your `isDrawn` from step 3 tells you whether a side is drawn.
 *
 * The page lights up every box with three sides drawn: whoever draws the
 * fourth side will take it. Right now this always says 0, so no box lights up.
 */
import type { Box, Line } from '../../src/games/dotsandboxes/types.ts'
import { isDrawn } from './step03-isDrawn.ts'

export function sidesDrawn(lines: readonly Line[], box: Box): number {
  // TODO: replace this line.
  return 0
}
