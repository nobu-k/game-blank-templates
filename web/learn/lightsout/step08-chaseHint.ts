/**
 * Step 8: chase the lights down
 *
 * Lights Out has a trick, called chasing the lights. Go through the rows from
 * the top. For every light that is on, press the light right below it: that
 * switches it off. Row by row, the lights move down, until only the bottom
 * row is lit, or none at all:
 *
 *     # . .        . . .        . . .
 *     . . .  --->  # # .  --->  . . .
 *     . . .        # . .        # . #
 *
 * Here that's a press below the top light, then one below each of the two
 * lights it turned on in the middle row.
 *
 * Return the list of cells that one such pass presses. The Hint button marks
 * them. Right now this returns an empty list, so the hint finds nothing.
 *
 * This is the hardest step. One way to do it:
 *
 *   1. Make an empty list for the presses, and `let next = board`.
 *   2. Loop over the rows from the top, leaving out the bottom row: it has no
 *      row below it.
 *   3. Inside that, loop over the columns. If the light at `{ col, row }` is
 *      on in `next`:
 *        - put the cell below it, `{ col, row: row + 1 }`, in the list,
 *        - press it: `next = press(next, below)`.
 *   4. Return the list.
 *
 * Why look at `next` and not at `board`? Each press also switches lights in
 * the row below, and that's the row you look at next.
 *
 * Once only the bottom row is lit, a pass finds nothing to press. Then the
 * game tries every way to press lights in the top row, chases each with your
 * function, and marks the one that switches every light off.
 */
import type { Board, Cell } from '../../src/games/lightsout/types.ts'
import { isLit } from './step01-isLit.ts'
import { press } from './step04-press.ts'

export function chaseHint(board: Board): Cell[] {
  // TODO: replace this line.
  return []
}
