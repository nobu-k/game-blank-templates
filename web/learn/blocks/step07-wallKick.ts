/**
 * Step 7: push off the wall
 *
 * Turn a piece that stands right next to a wall, and it often pokes out of
 * the well, so it can't turn. Players expect it to turn anyway, and slide
 * over a little to make room. That's called a wall kick.
 *
 * `piece` has just been turned. If it fits where it is, return it. If not,
 * try it 1 column to the left, then 1 to the right, then 2 to the left, then
 * 2 to the right, and return the first of these that fits. If none does,
 * return undefined: then the piece doesn't turn.
 *
 * One way: go through the list [0, -1, 1, -2, 2] with a for...of loop. Move
 * the piece that many columns with `movePiece`, and return the moved piece
 * if it `fits`. After the loop, return undefined.
 *
 * Right now this only tries the piece where it is, so it doesn't turn next to
 * a wall.
 */
import type { Piece, Well } from '../../src/games/blocks/types.ts'
import { movePiece } from './step01-movePiece.ts'
import { cellsOf } from './step02-cellsOf.ts'
import { fits } from './step03-fits.ts'

export function wallKick(well: Well, piece: Piece): Piece | undefined {
  // TODO: also try 1 and 2 columns to each side.
  if (fits(well, cellsOf(piece))) return piece
  return undefined
}
