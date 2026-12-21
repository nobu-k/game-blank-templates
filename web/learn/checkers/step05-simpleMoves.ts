/**
 * Step 5: find the simple moves
 *
 * A move without a jump takes a piece one diagonal step, in one of its
 * directions, onto an empty dark square. A move is an object like this one:
 *
 *     { from: { col: 2, row: 5 }, to: { col: 3, row: 4 }, captured: null }
 *
 * `captured` is for jumps, which come in the next step. Here it's always
 * null.
 *
 * Return the moves of the piece at `cell`, or an empty list if there is no
 * piece. One way to do it:
 *
 *   1. Look up the piece with `pieceAt`. If it's null, return [].
 *   2. Make an empty list for the moves.
 *   3. For each direction in `forwardDirections(piece)`, work out the cell
 *      one step away: `{ col: cell.col + direction.col, row: … }`.
 *   4. If that cell is a dark square and nothing stands on it, add a move
 *      to it to the list. Remember: `isDarkSquare` says false off the
 *      board, but `pieceAt` says null there, just as on an empty square.
 *   5. Return the list.
 *
 * In the checks, + marks where moves start and * where they end.
 *
 * Right now this always returns an empty list, so no piece can move.
 */
import type { Board, Cell, Move } from '../../src/games/checkers/types.ts'
import { isDarkSquare } from './step01-isDarkSquare.ts'
import { pieceAt } from './step03-pieceAt.ts'
import { forwardDirections } from './step04-forwardDirections.ts'

export function simpleMoves(board: Board, cell: Cell): Move[] {
  // TODO: replace this line.
  return []
}
