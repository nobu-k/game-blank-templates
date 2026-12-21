/**
 * Step 1: look at a square
 *
 * The board is a list of 8 rows, from the top down. Each row is a list of 8
 * squares, from left to right. A square holds 'yellow', 'purple', or null
 * while it's empty. Here is the board a game starts with, with Y for
 * 'yellow' and P for 'purple':
 *
 *              col 0 1 2 3 4 5 6 7
 *     row 0        . . . . . . . .
 *     row 1        . . . . . . . .
 *     row 2        . . . . . . . .
 *     row 3        . . . P Y . . .
 *     row 4        . . . Y P . . .
 *     row 5        . . . . . . . .
 *     row 6        . . . . . . . .
 *     row 7        . . . . . . . .
 *
 * So `board[3]` is row 3, and `board[3][4]` is the square in column 4 of
 * that row. It holds 'yellow'. The row comes first!
 *
 * Return what the square at `cell` holds: 'yellow', 'purple' or null.
 * Watch out: later steps ask about cells off the board too, such as
 * `{ col: 8, row: 3 }` or `{ col: 2, row: -1 }`. Return null for those,
 * and don't crash.
 *
 * The board on the page asks this function about each square. Right now it
 * always returns null, so the board looks empty.
 */
import type { Board, Cell, Square } from '../../src/games/reversi/types.ts'

export function pieceAt(board: Board, { col, row }: Cell): Square {
  // TODO: replace this line.
  return null
}
