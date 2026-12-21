/**
 * Step 6: find the jumps
 *
 * A piece can jump over a piece of the other player that stands right next
 * to it, in one of its directions, onto the empty square just beyond. The
 * piece it jumps over is captured. Here the yellow piece on + can jump up and
 * to the right, over the b, onto *:
 *
 *              col 0 1 2 3
 *     row 0        . . . *
 *     row 1        . . b .
 *     row 2        . + . .
 *
 * A jump is a move whose `captured` is the cell of the piece it jumps over:
 *
 *     { from: { col: 1, row: 2 }, to: { col: 3, row: 0 },
 *       captured: { col: 2, row: 1 } }
 *
 * Return the jumps of the piece at `cell`. It works much like
 * `simpleMoves`, with two cells in each direction: `over`, one step
 * away, and `to`, two steps away. There is a jump when:
 *
 *   - a piece of the other player stands on `over`, and
 *   - `to` is a dark square, and nothing stands on it.
 *
 * In the checks, + marks where jumps start, * where they end, and x the
 * pieces they capture.
 *
 * Right now this always returns an empty list, so no piece can jump.
 */
import type { Board, Cell, Move } from '../../src/games/checkers/types.ts'
import { isDarkSquare } from './step01-isDarkSquare.ts'
import { pieceAt } from './step03-pieceAt.ts'
import { forwardDirections } from './step04-forwardDirections.ts'

export function jumpsFrom(board: Board, cell: Cell): Move[] {
  // TODO: replace this line.
  return []
}
