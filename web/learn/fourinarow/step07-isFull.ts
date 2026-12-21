/**
 * Step 7: notice a draw
 *
 * When all 42 spaces have a disc and nobody has four in a row, the game is a
 * draw. The page already knows about winners. Now it needs to know when the
 * board is full.
 *
 * Return true if no column has room any more, and false if one has.
 *
 * Right now the board is never full, so a game without a winner never ends.
 */
import type { Board } from '../../src/games/fourinarow/types.ts'
import { validColumns } from './step04-validColumns.ts'

export function isFull(board: Board): boolean {
  // TODO: replace this line.
  return false
}
