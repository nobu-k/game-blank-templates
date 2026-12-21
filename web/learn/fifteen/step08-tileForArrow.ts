/**
 * Step 8: the arrow keys
 *
 * An arrow key slides the tile next to the gap that way. The left arrow takes
 * the tile right of the gap and slides it left:
 *
 *      5  1  3  4               5  1  3  4
 *      2  .  7  8     left      2  7  .  8
 *      9  6 10 12   ------->    9  6 10 12
 *     13 14 11 15              13 14 11 15
 *
 * `direction` is the way the arrow points, as a step in rows and columns:
 *
 *     left   { row: 0, col: -1 }      up     { row: -1, col: 0 }
 *     right  { row: 0, col: 1 }       down   { row: 1, col: 0 }
 *
 * Return the index of the tile that slides: start at the gap and go one step
 * the other way. If that's off the board there is no such tile, so return -1.
 *
 * Right now this always returns -1, so the arrow keys do nothing.
 */
import type { Direction, Tiles } from '../../src/games/fifteen/types.ts'
import { cellOf } from './step01-cellOf.ts'
import { findGap } from './step02-findGap.ts'

export function tileForArrow(
  tiles: Tiles,
  direction: Direction,
  size: number,
): number {
  // TODO: replace this line.
  return -1
}
