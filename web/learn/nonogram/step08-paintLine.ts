/**
 * Step 8: paint a line
 *
 * Clicking squares one at a time takes long. Dragging is quicker: press on a
 * square, move along its row or its column, and every square on the way gets
 * the same mark. Whenever the pointer reaches a new square, the game asks
 * this function which cells to mark: the ones from `from`, where you
 * pressed, to `to`, where the pointer is now.
 *
 * The line stays straight. It goes along the row of `from` if `to` is more
 * columns away than rows, and along the column of `from` if not:
 *
 *     . . . . .                  . . . . .
 *     . F . . .                  . # # # .
 *     . . . T .      --->        . . . . .
 *     . . . . .                  . . . . .
 *
 *     T is 2 columns and 1 row away from F, so the line goes along the row
 *     of F, as far as the column of T.
 *
 * Return the cells of the line, `from` and the last one included, such as
 * { col: 1, row: 1 }, { col: 2, row: 1 } and { col: 3, row: 1 } here. Their
 * order doesn't matter. Watch out: `to` can be on the left of `from`, or
 * above it.
 *
 * Math.abs(x) is x without its minus sign, if it has one. Math.min(a, b) is
 * the smaller of two numbers, and Math.max(a, b) the bigger one.
 *
 * Right now this returns only `from`, so a click marks a square, but a drag
 * doesn't mark any more of them.
 */
import type { Cell } from '../../src/games/nonogram/types.ts'

export function paintLine(from: Cell, to: Cell): Cell[] {
  // TODO: replace this line.
  return [from]
}
