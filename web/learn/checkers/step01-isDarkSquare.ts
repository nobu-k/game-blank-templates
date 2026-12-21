/**
 * Step 1: find the dark squares
 *
 * Checkers is played on the dark squares of a board with 8 rows and 8
 * columns. A cell names a square by its column and its row, both counted
 * from 0: `{ col: 0, row: 0 }` is the top left corner, and that square is
 * light. From there, light and dark take turns along every row and down
 * every column (# is dark):
 *
 *              col 0 1 2 3 4 5 6 7
 *     row 0        . # . # . # . #
 *     row 1        # . # . # . # .
 *     row 2        . # . # . # . #
 *     row 3        # . # . # . # .
 *
 * Add up the column and the row of a few dark squares. What do you notice?
 *
 * Return true if `cell` is a dark square, and false if it's light. Later
 * steps also ask about cells off the board, such as `{ col: 8, row: 1 }` or
 * `{ col: -1, row: 2 }`. There is no square there at all, so return false
 * for those too. `SIZE` is 8, the number of rows and columns.
 *
 * The page asks this function about every square to color it. Right now it
 * always says false, so the board has no dark squares.
 */
import { SIZE } from '../../src/games/checkers/types.ts'
import type { Cell } from '../../src/games/checkers/types.ts'

export function isDarkSquare({ col, row }: Cell): boolean {
  // TODO: replace this line.
  return false
}
