/**
 * Step 4: spot three in a row
 *
 * A line is a list of three square numbers, such as [0, 1, 2] for the top row
 * or [2, 4, 6] for a diagonal:
 *
 *      0 | 1 | 2
 *     ---+---+---
 *      3 | 4 | 5
 *     ---+---+---
 *      6 | 7 | 8
 *
 * Return true if all three squares of `line` hold the same mark, and false if
 * not. Watch out: three empty squares are the same too (null, null and null),
 * but they aren't three in a row.
 *
 * Right now this is always false, so nothing lights up.
 */
import type { Board, Line } from '../../src/games/tictactoe/types.ts'

export function threeInARow(board: Board, line: Line): boolean {
  // TODO: replace this line.
  return false
}
