/**
 * Step 4: the rules of a jump
 *
 * The peg at `from` can jump to `to` when:
 *
 *   - there is a peg at `from`,
 *   - `to` is a hole on the board, and it's empty,
 *   - `to` is exactly two holes away: straight up, down, left or right,
 *     never diagonally,
 *   - there is a peg in the hole in between.
 *
 * Seen from the left, with the peg at `from` first:
 *
 *     o o .      yes: over a peg into an empty hole
 *     o . .      no: there's no peg to jump over
 *     o o o      no: the hole it would land in has a peg
 *     o o o .    no: the empty hole is three holes away
 *
 * Right now only the first two rules are checked, so a peg can move to any
 * empty hole. Add the other two:
 *
 *   1. Work out how many columns apart `from` and `to` are, without a minus
 *      sign: `Math.abs(to.col - from.col)`. Do the same for the rows.
 *   2. Unless that's 2 columns and 0 rows, or 0 columns and 2 rows, return
 *      false.
 *   3. Return the test that's there now, and (`&&`) whether there is a peg
 *      at `middleOf(from, to)`.
 *
 * Why check the distance first? Halfway between two cells three apart is no
 * cell at all, such as `{ col: 3, row: 1.5 }`.
 */
import type { Board, Cell } from '../../src/games/pegsolitaire/types.ts'
import { isOnBoard } from './step01-isOnBoard.ts'
import { pegAt } from './step02-pegAt.ts'
import { middleOf } from './step03-middleOf.ts'

export function canJump(board: Board, from: Cell, to: Cell): boolean {
  // TODO: allow only real jumps.
  return pegAt(board, from) && isOnBoard(to) && !pegAt(board, to)
}
