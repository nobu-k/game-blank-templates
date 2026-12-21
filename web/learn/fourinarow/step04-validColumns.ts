/**
 * Step 4: find the columns with room
 *
 * Return a list of the columns that aren't full yet, from left to right. A
 * column is full when its top space, in row 0, has a disc. For this board:
 *
 *     0 1 2 3 4 5 6
 *     R . . Y . . .
 *     Y . . R . . .
 *     R . . Y . . .        validColumns(board) is [1, 2, 4, 5, 6]
 *     Y . . R . . .
 *     R . . Y . . .
 *     Y . R R . . .
 *
 * When you play against the computer, it picks one of these columns. Right
 * now the list is always empty, so the computer can't find a column.
 */
import type { Board } from '../../src/games/fourinarow/types.ts'

export function validColumns(board: Board): number[] {
  // TODO: replace this line.
  return []
}
