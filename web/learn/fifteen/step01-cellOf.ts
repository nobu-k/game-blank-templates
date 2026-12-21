/**
 * Step 1: from a place in the list to a row and a column
 *
 * The puzzle keeps its tiles in one long list, row by row from the top. These
 * are the places in the list of a 4 × 4 puzzle, called indexes:
 *
 *      0  1  2  3      row 0
 *      4  5  6  7      row 1
 *      8  9 10 11      row 2
 *     12 13 14 15      row 3
 *
 * So index 6 is in row 1, column 2. Columns count from 0 on the left.
 *
 * Return the row and the column of `index` in a puzzle `size` tiles wide.
 * The page uses it to put every tile in its place. Right now it puts all of
 * them in row 0, one after the other, so only four fit on the board. (Tile 1
 * is missing too, but that's for step 2.)
 *
 * The 8 Puzzle is 3 tiles wide, so use `size`, not 4.
 */
import type { Cell } from '../../src/games/fifteen/types.ts'

export function cellOf(index: number, size: number): Cell {
  // TODO: replace this line.
  return { row: 0, col: index }
}
