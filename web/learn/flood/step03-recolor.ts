/**
 * Step 3: paint the region
 *
 * Picking a color paints every square of your region in that color. Return a
 * new board on which each cell in `cells` has the color `color`. Every other
 * square keeps its color:
 *
 *     board      cells                        result
 *     0 0 1      { col: 0, row: 0 }           3 3 1
 *     2 0 1      { col: 1, row: 0 }   --->    2 3 1
 *     2 2 1      { col: 1, row: 1 }           2 2 1
 *                color: 3
 *
 * Make a new board, and leave `board` itself unchanged: Restart goes back to
 * the board the game started with.
 *
 * Right now this returns the board as it is, so picking a color does nothing.
 *
 * One way to do it: copy every row with `board.map((squares) => [...squares])`.
 * Then go through the cells with `for (const { col, row } of cells)` and
 * change the copy.
 */
import type { Board, Cell } from '../../src/games/flood/types.ts'

export function recolor(
  board: Board,
  cells: readonly Cell[],
  color: number,
): Board {
  // TODO: replace this line.
  return board
}
