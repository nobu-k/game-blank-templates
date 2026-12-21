/**
 * Step 3: hide the mines
 *
 * The mines go down when you reveal your first square, so the game can keep
 * that one safe. Return a list of `count` different cells for the mines, on a
 * board of `size` × `size` squares, picked at random. None of them may be on
 * `safeCell` or next to it, so the first square always opens an area to start
 * from.
 *
 * Think of drawing names from a hat:
 *
 *   1. Make a list, `free`, of every cell that may get a mine: go through
 *      every row and column, and leave out the cells on or next to `safeCell`.
 *      A cell is next to it when its column and its row are both at most 1
 *      away, as in
 *      `Math.abs(col - safeCell.col) <= 1`.
 *   2. Make an empty list, `mines`.
 *   3. While `mines` has fewer than `count` cells: pick a random cell from
 *      `free`, add it to `mines` and take it out of `free`, so it can't be
 *      picked again.
 *   4. Return `mines`.
 *
 * Get random numbers from `random()`. It works like `Math.random()`: each call
 * gives a number from 0 up to, but not including, 1. Use `random()` and not
 * `Math.random()`, so the checks can give it the numbers they want.
 *
 * Right now there are no mines at all.
 */
import type { Cell } from '../../src/games/minesweeper/types.ts'

export function placeMines(
  size: number,
  count: number,
  safeCell: Cell,
  random: () => number = Math.random,
): Cell[] {
  // TODO: replace this line.
  return []
}
