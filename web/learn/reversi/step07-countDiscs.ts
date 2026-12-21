/**
 * Step 7: count the discs
 *
 * Return how many discs each player has on the board, as an object with a
 * number for each. At the start, that's:
 *
 *     { yellow: 2, purple: 2 }
 *
 * Look at every square of every row. Empty squares hold null: skip them.
 *
 * The numbers at the top of the page show this, and at the end it decides
 * who wins. Right now both are always 0.
 */
import type { Board, DiscCounts } from '../../src/games/reversi/types.ts'

export function countDiscs(board: Board): DiscCounts {
  // TODO: replace this line.
  return { yellow: 0, purple: 0 }
}
