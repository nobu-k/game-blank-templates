/**
 * Step 2: find the neighbors
 *
 * The eight squares around a square are its neighbors, the ones on the
 * diagonals too. These are the neighbors of `{ col: 4, row: 2 }`:
 *
 *       (3, 1)  (4, 1)  (5, 1)
 *       (3, 2)    **    (5, 2)
 *       (3, 3)  (4, 3)  (5, 3)
 *
 * Return a list of the neighbors that are on the board, in any order. The
 * board has `size` columns and `size` rows, numbered from 0. A square in a
 * corner has only 3 neighbors, and one along an edge has 5.
 *
 * Until step 4, the game uses this function to count the neighbors of every
 * revealed square, and shows that number on it. Right now there are none.
 */
import type { Cell } from '../../src/games/minesweeper/types.ts'

export function neighborsOf({ col, row }: Cell, size: number): Cell[] {
  // TODO: replace this line.
  return []
}
