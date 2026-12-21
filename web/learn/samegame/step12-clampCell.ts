/**
 * Step 12: play with the keyboard
 *
 * The arrow keys move a cursor over the board. This function keeps the cursor
 * on the tiles: given any cell, it returns the closest cell that has a tile.
 *
 *   1. If `cell.col` is left of the first column or right of the last one, use
 *      the first or the last column instead.
 *   2. If `cell.row` is below the floor or above the top tile of that column,
 *      use the bottom or the top tile instead.
 *
 * Each column has its own height, so find the column first. If the board is
 * empty, return `{ col: 0, row: 0 }`.
 *
 * Right now the cursor is stuck in the bottom left corner.
 */
import type { Board, Cell } from '../../src/games/samegame/types.ts'

export function clampCell(board: Board, cell: Cell): Cell {
  // TODO: replace this line.
  return { col: 0, row: 0 }
}
