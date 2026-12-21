/**
 * Step 10: play with the keyboard
 *
 * The arrow keys move a cursor from card to card. The cards are numbered from
 * the top left, so on a table of 4 × 4 cards they are:
 *
 *               col 0  col 1  col 2  col 3
 *       row 0      0      1      2      3
 *       row 1      4      5      6      7
 *       row 2      8      9     10     11
 *       row 3     12     13     14     15
 *
 * `move` says which way to go: `{ col: 1, row: 0 }` is one card to the
 * right, and `{ col: 0, row: -1 }` one card up. `size` is the number of
 * cards in a row, 4 here.
 *
 * Return the number of the card you get to: one to the right of 5 is 6, and
 * one down from 5 is 9. At the edge, stay where you are: right of 3 is still
 * 3, not 4.
 *
 *   1. Work out the column and row of `index`. `index % size` is the column:
 *      `%` gives the remainder of a division. `Math.floor(index / size)` is
 *      the row.
 *   2. Add `move.col` to the column and `move.row` to the row.
 *   3. If the new column or row is off the table (below 0, or `size` or
 *      more), return `index`.
 *   4. Otherwise, turn the column and row back into a number:
 *      `row * size + col`.
 *
 * Right now the cursor can't move at all.
 */
import type { Move } from '../../src/games/memory/types.ts'

export function moveCursor(index: number, move: Move, size: number): number {
  // TODO: replace this line.
  return index
}
