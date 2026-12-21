/**
 * Step 2: is there a peg?
 *
 * The board is a list of rows from top to bottom, and each row is a list of
 * holes from left to right, `true` where a hole has a peg in it:
 *
 *     board = [
 *       [false, false, true, true,  true, false, false],    row 0
 *       ...
 *       [true,  true,  true, false, true, true,  true ],    row 3
 *       ...
 *     ]
 *
 * So `board[3][2]` is the peg left of the center: `{ col: 2, row: 3 }`. The
 * corners have no holes, and are always `false`.
 *
 * Return whether there is a peg at `cell`. The page draws every peg through
 * this function. Right now it says there is none, so the board looks empty.
 *
 * Watch out: `col` and `row` can be anything, even -1 or 99, and asking
 * about them must not crash. There's no peg out there.
 */
import type { Board, Cell } from '../../src/games/pegsolitaire/types.ts'

export function pegAt(board: Board, { col, row }: Cell): boolean {
  // TODO: replace this line.
  return false
}
