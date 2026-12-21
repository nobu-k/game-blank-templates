/**
 * Step 8: count the ships afloat
 *
 * Return how many ships of `fleet` are not sunk yet by `shots`.
 *
 * Right now this counts every ship, sunk or not, so the counters at the top
 * never go down.
 */
import type { Cell, Fleet } from '../../src/games/seabattle/types.ts'
import { isSunk } from './step07-isSunk.ts'

export function shipsLeft(fleet: Fleet, shots: readonly Cell[]): number {
  // TODO: replace this line.
  return fleet.length
}
