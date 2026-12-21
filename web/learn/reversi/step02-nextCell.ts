/**
 * Step 2: take a step
 *
 * A direction says where one step across the board goes: how many columns to
 * the right, and how many rows down. Negative numbers go left and up.
 *
 *     { col: 1, row: 0 }       one square to the right
 *     { col: 0, row: -1 }      one square up
 *     { col: -1, row: 1 }      diagonally, down and to the left
 *
 * Return the cell one step away from `cell` in `direction`, as a new
 * object. For example:
 *
 *     nextCell({ col: 3, row: 4 }, { col: -1, row: 1 })
 *
 * is `{ col: 2, row: 5 }`. Leave `cell` itself unchanged. If the step
 * leads off the board, return that cell anyway: the code that asks will
 * notice.
 *
 * The arrow keys move a cursor over the board with this. Right now it
 * returns `cell` as it is, so the cursor doesn't move.
 */
import type { Cell, Direction } from '../../src/games/reversi/types.ts'

export function nextCell(cell: Cell, direction: Direction): Cell {
  // TODO: replace this line.
  return cell
}
