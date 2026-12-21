/**
 * Step 1: find the square next door
 *
 * The maze is a grid of squares. Column 0 is on the left, and row 0 is at the
 * top, so rows count down the screen like lines of text. These are the
 * squares around `{ col: 3, row: 2 }`, as (col, row):
 *
 *                  (3, 1)
 *                    up
 *     (2, 2) left    *    right (4, 2)
 *                   down
 *                  (3, 3)
 *
 * Return the square next to `cell` in `direction`, which is 'up', 'right',
 * 'down' or 'left'. Don't worry about walls or the edges yet: a square
 * outside the maze is fine for now.
 *
 * Right now this returns the square it gets, so the arrow keys don't move you
 * at all. Return a new object, and leave `cell` itself as it is: the game
 * still needs it.
 */
import type { Cell, Direction } from '../../src/games/maze/types.ts'

export function neighbor(cell: Cell, direction: Direction): Cell {
  // TODO: replace this line.
  return cell
}
