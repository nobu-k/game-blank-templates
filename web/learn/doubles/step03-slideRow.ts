/**
 * Step 3: slide a row to the left
 *
 * When you press ←, every tile slides as far left as it can go. One row at a
 * time, that looks like this:
 *
 *     [0, 2, 0, 4]   --->   [2, 4, 0, 0]
 *     [2, 0, 0, 2]   --->   [2, 2, 0, 0]
 *
 * The tiles keep their order, and the empty squares (the 0s) end up on the
 * right. Don't merge the two 2s yet: that's the next step.
 *
 * Return a new row of the same length. Leave `row` as it is.
 *
 * Right now this gives back the row as it is, so the arrows don't move
 * anything. For now, every arrow will slide the tiles to the left: the other
 * directions come later.
 */
import type { Row } from '../../src/games/doubles/types.ts'

export function slideRow(row: Row): Row {
  // TODO: replace this line.
  return row
}
