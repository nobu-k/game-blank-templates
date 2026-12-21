/**
 * Step 2: set up the pieces
 *
 * The board is a list of 8 rows, from the top down. Each row is a list of 8
 * squares, from left to right. A square holds a piece, or null while it's
 * empty. A piece is an object that says whose it is, and whether it's a
 * king:
 *
 *     { player: 'blue', isKing: false }
 *
 * At the start, each player has 12 pieces on the dark squares of the three
 * rows on their side: blue at the top and yellow at the bottom. With b for a
 * blue piece and y for a yellow one:
 *
 *              col 0 1 2 3 4 5 6 7
 *     row 0        . b . b . b . b
 *     row 1        b . b . b . b .
 *     row 2        . b . b . b . b
 *     row 3        . . . . . . . .
 *     row 4        . . . . . . . .
 *     row 5        y . y . y . y .
 *     row 6        . y . y . y . y
 *     row 7        y . y . y . y .
 *
 * The loops below already build a board, row by row, but they put null on
 * every square. Change what goes on each square:
 *
 *   - a blue piece on a dark square in rows 0 to 2,
 *   - a yellow piece on a dark square in rows 5 to 7,
 *   - null everywhere else.
 *
 * Your `isDarkSquare` tells you which squares are dark.
 *
 * Right now the board is empty.
 */
import { SIZE } from '../../src/games/checkers/types.ts'
import type { Board, Square } from '../../src/games/checkers/types.ts'
import { isDarkSquare } from './step01-isDarkSquare.ts'

export function startBoard(): Board {
  const board: Square[][] = []
  for (let row = 0; row < SIZE; row++) {
    const squares: Square[] = []
    for (let col = 0; col < SIZE; col++) {
      // TODO: put a piece here on the dark squares of the first and last
      // three rows.
      squares.push(null)
    }
    board.push(squares)
  }
  return board
}
