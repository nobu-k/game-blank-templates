/**
 * Step 3: slide a tile into the gap
 *
 * Return a new list in which the tile at `index` and the gap have swapped
 * places. Here is the solved puzzle, and the result for index 14:
 *
 *      1  2  3  4                    1  2  3  4
 *      5  6  7  8                    5  6  7  8
 *      9 10 11 12    slide(tiles,    9 10 11 12
 *     13 14 15  .       14)   --->  13 14  . 15
 *
 * Your `findGap` knows where the gap is. Leave `tiles` itself as it is:
 * `[...tiles]` makes a copy, which you can change.
 *
 * Right now this returns `tiles` as they are, so clicking does nothing. Don't
 * check whether the tile is next to the gap: that's step 4.
 */
import type { Tiles } from '../../src/games/fifteen/types.ts'
import { findGap } from './step02-findGap.ts'

export function slide(tiles: Tiles, index: number): Tiles {
  // TODO: replace this line.
  return tiles
}
