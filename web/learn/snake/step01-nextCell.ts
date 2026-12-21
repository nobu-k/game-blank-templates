/**
 * Step 1: find the next cell
 *
 * The board has 20 columns and 15 rows. Column 0 is on the left, and row 0 is
 * at the top, so rows count down the screen like lines of text. These are the
 * cells around `{ col: 5, row: 7 }`, as (col, row):
 *
 *                  (5, 6)
 *                    up
 *     (4, 7) left    *    right (6, 7)
 *                   down
 *                  (5, 8)
 *
 * Return the cell next to `cell` in `direction`, which is 'up', 'down',
 * 'left' or 'right'. Don't worry about the walls: a cell off the board is fine
 * for now.
 *
 * Right now this returns the cell it gets, so the snake stays where it is.
 * Return a new cell, and leave `cell` itself as it is: the snake still
 * needs it.
 */
import type { Cell, Direction } from '../../src/games/snake/types.ts'

export function nextCell(cell: Cell, direction: Direction): Cell {
  // TODO: replace this line.
  return cell
}
