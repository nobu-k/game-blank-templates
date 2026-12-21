/**
 * Step 6: find the whole group
 *
 * This is the heart of the game, and the biggest step. Take your time!
 *
 * Right now this finds the tile at `start` and its matching neighbors. But
 * those have matching neighbors too, and so do those. Return every tile that
 * can be reached this way, each of them once.
 *
 * One way to do it:
 *
 *   1. Make an empty set: `const group = new Set<Tile>()`
 *   2. Inside this function, write another one, `visit(cell)`:
 *        - Look up the tile at `cell`.
 *        - If there is no tile, or `group` already has it, stop: `return`.
 *        - Add the tile to `group`.
 *        - Call `visit` for each of the cell's matching neighbors.
 *   3. Call `visit(start)`.
 *   4. Return the set as a list: `[...group]`
 *
 * A function that calls itself is called recursive. What would happen if it
 * didn't check whether `group` already has the tile?
 */
import type { Board, Cell, Tile } from '../../src/games/samegame/types.ts'
import { tileAt } from './step02-tileAt.ts'
import { matchingNeighbors } from './step05-matchingNeighbors.ts'

export function groupAt(board: Board, start: Cell): Tile[] {
  // TODO: replace all of this.
  if (!tileAt(board, start)) return []
  return [start, ...matchingNeighbors(board, start)]
    .map((cell) => tileAt(board, cell))
    .filter((tile) => tile !== undefined)
}
