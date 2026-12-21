/**
 * Step 10: count the pieces
 *
 * Return how many pieces each player has on the board, kings included, as
 * an object with a number for each. At the start, that's:
 *
 *     { yellow: 12, blue: 12 }
 *
 * Look at every square of every row. Empty squares hold null: skip those.
 *
 * The numbers at the top of the page show this. Right now both are always 0.
 */
import type { Board, PieceCounts } from '../../src/games/checkers/types.ts'

export function countPieces(board: Board): PieceCounts {
  // TODO: replace this line.
  return { yellow: 0, blue: 0 }
}
