/**
 * Step 3: find the box of a cell
 *
 * The thick lines cut the grid into nine boxes of 3 × 3 cells. They're
 * numbered like the cells, row by row. This is the number of the box that
 * each cell is in:
 *
 *     0 0 0 | 1 1 1 | 2 2 2
 *     0 0 0 | 1 1 1 | 2 2 2
 *     0 0 0 | 1 1 1 | 2 2 2
 *     ------+-------+------
 *     3 3 3 | 4 4 4 | 5 5 5
 *     3 3 3 | 4 4 4 | 5 5 5
 *     3 3 3 | 4 4 4 | 5 5 5
 *     ------+-------+------
 *     6 6 6 | 7 7 7 | 8 8 8
 *     6 6 6 | 7 7 7 | 8 8 8
 *     6 6 6 | 7 7 7 | 8 8 8
 *
 * Return the number of the box that `cell` is in. One way to do it:
 *
 *   1. Get the cell's row and column with your `rowOf` and `colOf`.
 *   2. Divide the row by 3 and round down. That gives 0 for the top three
 *      rows, 1 for the middle three and 2 for the bottom three: the band of
 *      boxes that the cell is in.
 *   3. Do the same with the column, to find out which box of the band it is.
 *   4. Each band has 3 boxes, so the box number is the band times 3, plus
 *      the box of the band.
 *
 * Right now this returns -1, so a cell's box doesn't light up yet.
 */
import { rowOf } from './step01-rowOf.ts'
import { colOf } from './step02-colOf.ts'

export function boxOf(cell: number): number {
  // TODO: replace this line.
  return -1
}
