/**
 * Step 3: keep the ships apart
 *
 * Ships may not overlap, and they may not even touch: not side by side, and
 * not at a corner either. So there is water all around every ship. Next to
 * a ship of three squares (#), none of the squares marked + can take
 * another ship:
 *
 *   + + + + +
 *   + # # # +
 *   + + + + +
 *
 * `cells` are the squares of a new ship, and `fleet` holds the ships placed
 * so far. Return true if any of the cells is on a ship of the fleet, or
 * right next to one. Return false if not.
 *
 * Two squares touch, or are the same square, when their columns differ by 1
 * at most, and so do their rows. `Math.abs(a - b)` is the difference between
 * two numbers without its minus sign, so `Math.abs(2 - 5)` is 3.
 *
 * Right now this always says false, so your ships can pile up on each other.
 */
import type { Cell, Fleet } from '../../src/games/seabattle/types.ts'
import { shipCells } from './step01-shipCells.ts'

export function touchesFleet(cells: readonly Cell[], fleet: Fleet): boolean {
  // TODO: replace this line.
  return false
}
