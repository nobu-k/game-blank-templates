/**
 * Step 7: capture pieces and crown kings
 *
 * This function makes a move: it returns a new board, with the piece taken
 * from `move.from` and put on `move.to`. That part is already done below.
 * Two rules are missing:
 *
 *   1. A jump captures the piece it jumps over. When `captured` isn't null,
 *      empty that square too.
 *   2. A piece that reaches the far row becomes a king: row 0 for yellow,
 *      row 7 (SIZE - 1) for blue. Put a crowned copy of the piece on `to`
 *      instead: `{ ...piece, isKing: true }` copies `piece`, but with
 *      `isKing` set to true. A king stays a king, wherever it goes.
 *
 * As far as TypeScript knows, `piece` could be null, so check that it
 * isn't before you copy it.
 *
 * The code first copies every row of the board, with `board.map(…)`, and
 * then only changes the copy. Keep it that way: `board` itself must stay as
 * it was, because the computer tries out moves on boards it needs again
 * afterwards.
 *
 * Right now pieces that are jumped stay on the board, and nobody is ever
 * crowned.
 */
import { SIZE } from '../../src/games/checkers/types.ts'
import type { Board, Move } from '../../src/games/checkers/types.ts'

export function applyMove(board: Board, move: Move): Board {
  // TODO: take the captured piece off, and crown a piece on the far row.
  const { from, to, captured } = move
  const next = board.map((squares) => [...squares])
  const piece = next[from.row][from.col]
  next[from.row][from.col] = null
  next[to.row][to.col] = piece
  return next
}
