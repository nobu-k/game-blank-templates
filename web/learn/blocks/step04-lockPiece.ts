/**
 * Step 4: lock a piece in place
 *
 * When a piece can't fall any further, it becomes part of the well. Return a
 * new well with the letter of the piece's shape on each of the piece's cells:
 *
 *     . . . . .                      . . . . .
 *     . . # . .     lockPiece        . . T . .
 *     . # # # .       --->           . T T T .
 *     L L . . O                      L L . . O
 *
 * Don't change `well` itself: the game still draws it, and the checks look.
 * Copying the list of rows isn't enough, because the rows in the copy are
 * still the same lists. Copy each row: `well.map((row) => [...row])`. Then
 * set the squares of the copy, with a loop over `cellsOf(piece)`.
 *
 * Right now this returns the well as it was, so a piece vanishes when it
 * lands.
 */
import type { Piece, Well } from '../../src/games/blocks/types.ts'
import { cellsOf } from './step02-cellsOf.ts'

export function lockPiece(well: Well, piece: Piece): Well {
  // TODO: put the piece's blocks in a copy of the well.
  return well
}
