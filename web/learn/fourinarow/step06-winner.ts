/**
 * Step 6: find the winner
 *
 * Look for four in a row anywhere on the board. Every line of four starts at
 * some cell and runs in one of four directions. They're in the list
 * `DIRECTIONS`, which is already imported below:
 *
 *     { col: 1, row: 0 }      across, to the right
 *     { col: 0, row: 1 }      down
 *     { col: 1, row: 1 }      diagonally down to the right
 *     { col: 1, row: -1 }     diagonally up to the right
 *
 * The other four directions find the same lines, from their other end.
 *
 * Go through every cell, row by row. An empty cell starts no line, so skip
 * it. For a cell with a disc, try every direction. As soon as `lineOfFour`
 * finds four cells, return who has them and where, in an object like this:
 *
 *     { disc: 'red', cells: [the four cells] }
 *
 * If nobody has four in a row, return null. `ROWS` is 6 and `COLS` is 7.
 *
 * Right now there's never a winner, so the game goes on after four in a row.
 */
import { COLS, DIRECTIONS, ROWS } from '../../src/games/fourinarow/types.ts'
import type { Board, Win } from '../../src/games/fourinarow/types.ts'
import { lineOfFour } from './step05-lineOfFour.ts'

export function winner(board: Board): Win | null {
  // TODO: replace this line.
  return null
}
