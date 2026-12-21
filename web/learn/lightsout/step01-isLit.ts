/**
 * Step 1: is this light on?
 *
 * The board is a list of rows from top to bottom, and each row is a list of
 * lights from left to right. A light is `true` when it is on:
 *
 *            col 0  1  2
 *     row 0      #  .  .        board = [ [true,  false, false],
 *     row 1      #  .  #                  [true,  false, true ],
 *     row 2      .  .  .                  [false, false, false] ]
 *
 * So `board[1]` is the middle row, and `board[1][2]` is the last light in
 * that row: `{ col: 2, row: 1 }`.
 *
 * Return whether the light at the given column and row is on. The page reads
 * every light through this function. Right now it says that every light is
 * off, so the whole board stays dark.
 */
import type { Board, Cell } from '../../src/games/lightsout/types.ts'

export function isLit(board: Board, { col, row }: Cell): boolean {
  // TODO: replace this line.
  return false
}
