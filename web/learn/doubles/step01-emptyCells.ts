/**
 * Step 1: find the empty squares
 *
 * The board is a list of four rows, from top to bottom. Each row is a list of
 * four numbers, from left to right. A 0 is an empty square:
 *
 *     board = [                 . 2 . .
 *       [0, 2, 0, 0],           . . . .
 *       [0, 0, 0, 0],           4 . . 2
 *       [4, 0, 0, 2],           . . . .
 *       [0, 0, 0, 0],
 *     ]
 *
 * Rows and columns count from 0, so `board[2][0]` is the 4: row 2, column 0.
 *
 * Return a list of every empty square as `{ row, col }` objects. Go row by
 * row from the top, and from left to right in each row, the way you read a
 * page. For the board above, the list starts like this:
 *
 *     [{ row: 0, col: 0 }, { row: 0, col: 2 }, { row: 0, col: 3 }, { row: 1, col: 0 }, …]
 *
 * New tiles only go on empty squares. Right now this finds none, so the board
 * stays empty.
 */
import type { Board, Cell } from '../../src/games/doubles/types.ts'

export function emptyCells(board: Board): Cell[] {
  const cells: Cell[] = []
  // TODO: add every empty square to cells.
  return cells
}
