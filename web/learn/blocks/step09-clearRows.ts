/**
 * Step 9: clear full rows
 *
 * This is the biggest step. Take your time!
 *
 * Return the well without the rows whose numbers are in `rows`, with
 * everything above them moved down. The well has to keep its 20 rows, so put
 * as many new empty rows on top as you took out. Here `rows` is [17, 19]:
 *
 *     row 16   . . . . . . . . . .               . . . . . . . . . .
 *     row 17   L L L I I I I T T T    clearRows   . . . . . . . . . .
 *     row 18   L Z Z . O O J J J T      --->      . . . . . . . . . .
 *     row 19   S S T T T O O J Z Z               L Z Z . O O J J J T
 *
 * One way to do it:
 *
 *   1. Keep the rows that don't have to go:
 *      `const kept = well.filter((row, index) => ...)`.
 *      `rows.includes(index)` tells you whether a row has to go.
 *   2. Make a list of empty rows, with a loop that runs once for every row
 *      that went: `well.length - kept.length` times. One empty row is
 *      `Array(COLS).fill(null)`.
 *   3. Return the empty rows, then the kept ones: `[...empty, ...kept]`.
 *
 * Right now this returns the well as it was, so full rows flash but stay.
 */
import { COLS } from '../../src/games/blocks/types.ts'
import type { Well } from '../../src/games/blocks/types.ts'

export function clearRows(well: Well, rows: readonly number[]): Well {
  // TODO: take out the rows, and add empty ones on top.
  return well
}
