/**
 * Step 6: turn a piece
 *
 * A piece turns in its box, a quarter turn clockwise. Turn the box, and every
 * block in it moves:
 *
 *         col 0 1 2               col 0 1 2
 *     row 0   . # .           row 0   . # .
 *     row 1   # # #    --->   row 1   . # #
 *     row 2   . . .           row 2   . # .
 *
 * In a box that is `size` cells wide, the block at { col, row } moves to
 * { col: size - 1 - row, row: col }. Try it on the left block of the T,
 * { col: 0, row: 1 }: it moves to { col: 1, row: 0 }, the top.
 *
 * `BOX_SIZES[piece.shape]` is the size of the piece's box: 4 for I, 2 for O
 * and 3 for the others.
 *
 * Return a new piece with every block moved like this, and the box where it
 * was. Right now this returns the piece as it was, so Up and X do nothing.
 */
import { BOX_SIZES } from '../../src/games/blocks/types.ts'
import type { Piece } from '../../src/games/blocks/types.ts'

export function rotate(piece: Piece): Piece {
  // TODO: turn the blocks.
  return piece
}
