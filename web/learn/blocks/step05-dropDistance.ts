/**
 * Step 5: see where it lands
 *
 * Space drops the piece straight down, and an outline shows where it will
 * land. Both need to know how far down the piece can go. Return how many rows
 * it can move down and still fit:
 *
 *     . # # # .
 *     . . # . .
 *     . . . . .      Here the answer is 2. One row more,
 *     . . . . .      and the lowest # would be on a J.
 *     . J J J .
 *
 * One way: start a counter at 0. As long as the piece moved down one row more
 * than the counter still fits, add 1 to the counter. Then return the counter.
 * Your `movePiece`, `cellsOf` and `fits` do all the work.
 *
 * A while loop that never stops freezes the page. To be safe, also stop when
 * the counter reaches ROWS: no piece can fall further than that.
 *
 * Right now this returns 0, so Space locks the piece right where it is, in
 * mid-air.
 */
import { ROWS } from '../../src/games/blocks/types.ts'
import type { Piece, Well } from '../../src/games/blocks/types.ts'
import { movePiece } from './step01-movePiece.ts'
import { cellsOf } from './step02-cellsOf.ts'
import { fits } from './step03-fits.ts'

export function dropDistance(well: Well, piece: Piece): number {
  // TODO: count how far the piece can fall.
  return 0
}
