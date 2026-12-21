/**
 * Step 6: find the peers of a cell
 *
 * A digit may be only once in each row, each column and each box. So the
 * cells that matter to a cell are the others in its row, its column and its
 * box. Sudoku players call them its peers. Every cell has 20 of them:
 *
 *     . . . | . . . | # . .
 *     . . . | . . . | # . .
 *     . . . | . . . | # . .      The peers of cell 33 (O):
 *     ------+-------+------
 *     # # # | # # # | O # #      8 in its row,
 *     . . . | . . . | # # #      8 in its column,
 *     . . . | . . . | # # #      and the 4 others in its box.
 *     ------+-------+------
 *     . . . | . . . | # . .
 *     . . . | . . . | # . .
 *     . . . | . . . | # . .
 *
 * Return the numbers of the peers of `cell`, in any order, each of them
 * once. Leave out `cell` itself.
 *
 * Right now this returns an empty list. The game uses peers to keep your
 * pencil marks tidy: once it works, writing a digit in a cell rubs out the
 * pencil marks of that digit in its row, column and box.
 */
import { rowOf } from './step01-rowOf.ts'
import { colOf } from './step02-colOf.ts'
import { boxOf } from './step03-boxOf.ts'

export function peers(cell: number): number[] {
  // TODO: replace this line.
  return []
}
