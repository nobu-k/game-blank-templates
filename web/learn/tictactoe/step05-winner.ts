/**
 * Step 5: find the winner
 *
 * There are eight ways to get three in a row. They're all in the list
 * `LINES`, which is already imported below:
 *
 *     [0, 1, 2], [3, 4, 5], [6, 7, 8],     the rows
 *     [0, 3, 6], [1, 4, 7], [2, 5, 8],     the columns
 *     [0, 4, 8], [2, 4, 6],                the diagonals
 *
 * Return the mark that has three in a row on any of them: 'X' or 'O'. If
 * nobody has, return null.
 *
 * Right now there's never a winner, so the game goes on after three in a row.
 */
import { LINES } from '../../src/games/tictactoe/types.ts'
import type { Board, Mark } from '../../src/games/tictactoe/types.ts'
import { threeInARow } from './step04-threeInARow.ts'

export function winner(board: Board): Mark | null {
  // TODO: replace this line.
  return null
}
