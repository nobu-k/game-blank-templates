/**
 * Step 9: slide a whole line
 *
 * A click on a tile in the gap's row or column slides that tile and every
 * tile between it and the gap, all at once:
 *
 *      5  1  3  4               5  1  3  4
 *      2  .  7  8    click 8    2  7  8  .
 *      9  6 10 12   -------->   9  6 10 12
 *     13 14 11 15              13 14 11 15
 *
 * Right now only a tile next to the gap moves. A line is like pressing an
 * arrow key a few times, and you know how to do that:
 *
 *   1. Get the cells of the gap and of the tile at `index` with `cellOf`.
 *   2. If they're in neither the same row nor the same column, nothing moves:
 *      return `tiles`.
 *   3. The tiles move towards the gap. This is the direction:
 *        { row: Math.sign(gap.row - tile.row), col: Math.sign(gap.col - tile.col) }
 *      `Math.sign(x)` is -1 if x is negative, 1 if it's positive and 0 if
 *      it's 0.
 *   4. Count how many tiles move: the number of steps from the gap to the
 *      tile.
 *   5. That many times, slide the tile that `tileForArrow` picks for that
 *      direction.
 *   6. Return the result.
 */
import type { Tiles } from '../../src/games/fifteen/types.ts'
import { cellOf } from './step01-cellOf.ts'
import { findGap } from './step02-findGap.ts'
import { slide } from './step03-slide.ts'
import { canSlide } from './step04-canSlide.ts'
import { tileForArrow } from './step08-tileForArrow.ts'

export function slideLine(tiles: Tiles, index: number, size: number): Tiles {
  // TODO: replace this line.
  return canSlide(tiles, index, size) ? slide(tiles, index) : tiles
}
