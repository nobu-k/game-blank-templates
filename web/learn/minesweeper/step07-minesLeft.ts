/**
 * Step 7: count down the mines
 *
 * The Mines number at the top of the page says how many mines you still have
 * to find. It's `mineCount`, the number of mines on the board, minus the
 * number of flags. Right now flags don't count.
 *
 * Count every flag, also the ones that are wrong: the game won't tell you
 * which ones those are!
 */
import type { Board } from '../../src/games/minesweeper/types.ts'

export function minesLeft(board: Board, mineCount: number): number {
  // TODO: subtract the flags.
  return mineCount
}
