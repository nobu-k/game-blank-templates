/**
 * Step 1: reveal a square
 *
 * The board is a list of rows from top to bottom, and each row is a list of
 * squares from left to right:
 *
 *              col 0  1  2
 *       row 0      A  B  C        board = [ [A, B, C],
 *       row 1      D  E  F                  [D, E, F] ]
 *
 * So the square at `{ col: 2, row: 1 }` is `board[1][2]`, which is F. Every
 * square is an object like this one:
 *
 *     { isMine: false, isRevealed: false, isFlagged: false }
 *
 * Return a new board in which the square at `cell` is revealed, and every
 * other square is the same as before. A square with a flag stays covered:
 * that's what the flag is for.
 *
 * Don't change `board` or its squares. Make a new board with `map`, and a new
 * square for the one that changes.
 *
 * Right now this returns the board as it is, so clicking does nothing.
 */
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'

export function reveal(board: Board, cell: Cell): Board {
  // TODO: replace this line.
  return board
}
