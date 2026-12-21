/**
 * Step 2: look up a tile
 *
 * The board is a list of columns from left to right, and a column is a list of
 * tiles from bottom to top:
 *
 *     row 1    D  .  F      board = [ [A, D],  [B],  [C, F] ]
 *     row 0    A  B  C
 *             col 0  1  2
 *
 * So `{ col: 2, row: 1 }` is F.
 *
 * Return the tile at the given column and row, or `undefined` if there is none.
 * Watch out: `col` and `row` can be anything, even -1 or 99, and that must not
 * crash.
 */
import type { Board, Cell, Tile } from '../../src/games/samegame/types.ts'

export function tileAt(board: Board, { col, row }: Cell): Tile | undefined {
  // TODO: replace this line.
  return undefined
}
