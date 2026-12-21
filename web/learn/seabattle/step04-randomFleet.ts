/**
 * Step 4: hide a fleet at random
 *
 * Right now every fleet is the same: five ships stacked in the top left
 * corner. The computer hides its fleet there in every game, and the Random
 * button gives you that one too.
 *
 * Return a new fleet with a ship for each length in FLEET (5, 4, 3, 3 and 2),
 * in that order. Put each ship at a random place where it fits on the grid
 * and doesn't touch the ships before it.
 *
 * One way to do it:
 *
 *   1. Make an empty list for the fleet: `const fleet: Ship[] = []`
 *   2. For each `length` of FLEET:
 *        a. Make an empty list for the places it could go:
 *           `const options: Ship[] = []`
 *        b. Loop over every row and every column, both from 0 to SIZE - 1,
 *           and over both DIRECTIONS, 'across' and 'down'. For each, make
 *           the ship `{ start: { col, row }, length, direction }` and get its
 *           squares. If they fit on the grid and don't touch `fleet`, push
 *           the ship onto `options`.
 *        c. Pick one of the options at random, and push it onto `fleet`.
 *   3. Return `fleet`.
 *
 * Why not put a ship anywhere and try again when it doesn't fit? That could
 * take many tries. A ship picked from the options always fits.
 */
import { DIRECTIONS, FLEET, SIZE } from '../../src/games/seabattle/types.ts'
import type { Ship } from '../../src/games/seabattle/types.ts'
import { shipCells } from './step01-shipCells.ts'
import { fitsOnGrid } from './step02-fitsOnGrid.ts'
import { touchesFleet } from './step03-touchesFleet.ts'

export function randomFleet(random: () => number = Math.random): Ship[] {
  // TODO: replace all of this.
  return FLEET.map((length, index) => ({
    start: { col: 0, row: index * 2 },
    length,
    direction: 'across',
  }))
}
