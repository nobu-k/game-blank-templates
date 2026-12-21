/**
 * Step 11: hunt around a hit
 *
 * Return the squares left of, right of, above and below `cell` that are on
 * the grid: four in the middle, three along an edge and two in a corner.
 * For the square marked x, they are the ones marked ?:
 *
 *        . ? .
 *        ? x ?
 *        . ? .
 *
 * On Hard, once the computer hits one of your ships, it fires at the squares
 * around the hit until the ship sinks. Right now there are no squares around
 * anything, so it carries on at random.
 */
import type { Cell } from '../../src/games/seabattle/types.ts'
import { fitsOnGrid } from './step02-fitsOnGrid.ts'

export function cellsAround({ col, row }: Cell): Cell[] {
  // TODO: replace this line.
  return []
}
