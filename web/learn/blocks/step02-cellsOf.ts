/**
 * Step 2: find the cells of a piece
 *
 * `piece.blocks` lists where the piece's four blocks are in its box, counted
 * from the box's top left corner. A T piece's box is 3 by 3:
 *
 *         col 0 1 2
 *     row 0   . # .     blocks: [{ col: 1, row: 0 }, { col: 0, row: 1 },
 *     row 1   # # #              { col: 1, row: 1 }, { col: 2, row: 1 }]
 *     row 2   . . .
 *
 * Return the four cells of the well that the blocks are on. Add the piece's
 * col to each block's col, and the piece's row to each block's row. With the
 * box at { col: 3, row: 5 }, the block { col: 1, row: 0 } is on the cell
 * { col: 4, row: 5 } of the well.
 *
 * Right now this returns only the box's corner, so every piece is a single
 * square.
 */
import type { Cell, Piece } from '../../src/games/blocks/types.ts'

export function cellsOf(piece: Piece): Cell[] {
  // TODO: return a cell for each of the piece's blocks.
  return [{ col: piece.col, row: piece.row }]
}
