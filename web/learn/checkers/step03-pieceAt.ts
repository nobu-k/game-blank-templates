/**
 * Step 3: look at a square
 *
 * Return what the square at `cell` holds: a piece, or null. The row comes
 * first: the square at `{ col: 3, row: 5 }` is `board[5][3]`.
 *
 * Watch out: later steps ask about cells off the board too, such as
 * `{ col: 8, row: 3 }` or `{ col: 2, row: -1 }`. Return null for those,
 * and don't crash.
 *
 * The board draws its pieces by itself, but the rules of the game ask this
 * function what stands on a square. Right now it says that every square is
 * empty, so you can't pick up a piece.
 */
import type { Board, Cell, Square } from '../../src/games/checkers/types.ts'

export function pieceAt(board: Board, { col, row }: Cell): Square {
  // TODO: replace this line.
  return null
}
