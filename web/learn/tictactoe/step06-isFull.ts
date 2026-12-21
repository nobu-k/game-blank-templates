/**
 * Step 6: notice a draw
 *
 * When every square has a mark and nobody has three in a row, the game is a
 * draw. The page already knows about winners. Now it needs to know when the
 * board is full.
 *
 * Return true if no square is empty any more, and false if one is.
 *
 * Right now the board is never full, so a game without a winner never ends.
 */
import type { Board } from '../../src/games/tictactoe/types.ts'
import { emptySquares } from './step03-emptySquares.ts'

export function isFull(board: Board): boolean {
  // TODO: replace this line.
  return false
}
