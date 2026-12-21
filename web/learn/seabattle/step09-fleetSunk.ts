/**
 * Step 9: win the battle
 *
 * Return true if every ship of `fleet` is sunk by `shots`, and false if any
 * ship is still afloat.
 *
 * Right now this always says false, so the battle never ends. Even with the
 * whole enemy fleet at the bottom of the sea, you can keep on firing.
 */
import type { Cell, Fleet } from '../../src/games/seabattle/types.ts'
import { isSunk } from './step07-isSunk.ts'
import { shipsLeft } from './step08-shipsLeft.ts'

export function fleetSunk(fleet: Fleet, shots: readonly Cell[]): boolean {
  // TODO: replace this line.
  return false
}
