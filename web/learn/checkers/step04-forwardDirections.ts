/**
 * Step 4: know which way a piece goes
 *
 * Pieces move diagonally. A direction says where one diagonal step goes: how
 * many columns to the right, and how many rows down. Negative numbers go
 * left and up:
 *
 *     { col: -1, row: -1 }     up and to the left
 *     { col: 1, row: -1 }      up and to the right
 *     { col: -1, row: 1 }      down and to the left
 *     { col: 1, row: 1 }       down and to the right
 *
 * A plain piece only goes forward, towards the other player's side: up for
 * yellow, down for blue. A king goes both ways.
 *
 * Return the list of directions that `piece` may go in: two for a plain
 * piece, all four for a king. The order doesn't matter.
 *
 * When you pick up a piece, small arrows at its corners show these
 * directions. Right now the list is empty, so there are no arrows.
 */
import type { Direction, Piece } from '../../src/games/checkers/types.ts'

export function forwardDirections(piece: Piece): Direction[] {
  // TODO: replace this line.
  return []
}
