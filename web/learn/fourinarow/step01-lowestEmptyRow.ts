/**
 * Step 1: find where a disc lands
 *
 * The board is a list of six rows, from the top row down. Each row is a list
 * of seven spaces, from the left. A space holds 'red', 'yellow', or null
 * while it's empty. So board[row][col] is the space in that row and column:
 *
 *            col
 *            0 1 2 3 4 5 6
 *     row 0  . . . . . . .
 *         1  . . . . . . .
 *         2  . . . . . . .       board[5][3] is 'red'
 *         3  . . . . . . .       board[4][3] is 'yellow'
 *         4  . . . Y . . .       board[3][3] is null
 *         5  . . R R . . .
 *
 * A disc dropped into a column falls to the lowest empty space. Return the
 * row of that space: on this board 3 for column 3, 4 for column 2 and 5 for
 * column 0. If the column is full, return -1.
 *
 * The page shows a faint disc where yours would land. Right now this always
 * says row 0, so that disc floats at the top.
 */
import type { Board } from '../../src/games/fourinarow/types.ts'

export function lowestEmptyRow(board: Board, col: number): number {
  // TODO: replace this line.
  return 0
}
