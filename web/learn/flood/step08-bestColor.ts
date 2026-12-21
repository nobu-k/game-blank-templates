/**
 * Step 8: find a hint
 *
 * Return the color that makes your region biggest. Try every color from 0 up
 * to, but not including, `COLORS` (that's 6), and keep the one for which
 * `regionSizeAfter` is largest. When two colors tie, keep the lower number.
 *
 * Right now this always says 0, so the Hint button always suggests red.
 *
 * One way to do it:
 *
 *   1. Start with `let best = 0` and `let bestSize = regionSizeAfter(board, 0)`.
 *   2. Loop over the other colors. When one makes the region bigger than
 *      `bestSize`, remember that color and its size.
 *   3. Return `best`.
 *
 * This picks the color that does the most right now. That is often good, but
 * not always: a small step can open the way to a big area. Play by hints
 * alone and see whether you get there within the moves.
 */
import { COLORS } from '../../src/games/flood/types.ts'
import type { Board } from '../../src/games/flood/types.ts'
import { regionSizeAfter } from './step07-regionSizeAfter.ts'

export function bestColor(board: Board): number {
  // TODO: replace this line.
  return 0
}
