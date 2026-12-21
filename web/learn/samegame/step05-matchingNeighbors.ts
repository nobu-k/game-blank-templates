/**
 * Step 5: keep only the neighbors of the same color
 *
 * Return the neighbors of `cell` whose tile has the same color as the tile at
 * `cell`. Right now this returns every neighbor, whatever its color.
 *
 * You have already written the two functions you need: `neighborsOf` and
 * `tileAt`. Remember that `tileAt` can return `undefined`.
 */
import type { Board, Cell } from '../../src/games/samegame/types.ts'
import { tileAt } from './step02-tileAt.ts'
import { neighborsOf } from './step04-neighborsOf.ts'

export function matchingNeighbors(board: Board, cell: Cell): Cell[] {
  // TODO: keep only the neighbors with a matching tile.
  return neighborsOf(cell)
}
