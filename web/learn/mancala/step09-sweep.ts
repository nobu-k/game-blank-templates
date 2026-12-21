/**
 * Step 9: sweep up
 *
 * When the game is over, each player puts the stones left in their own
 * pits into their own store. Return the board after that: every pit is
 * empty, and each store has the stones of its player's pits added to it.
 *
 * `PLAYERS` is the list ['green', 'purple'], so
 * `for (const player of PLAYERS) { … }` runs your code for both. Work on a
 * copy, and leave `board` itself as it is.
 *
 * Right now this returns `board` as it is: when the game ends, the stones
 * left in the pits stay there and count for nobody.
 */
import { PLAYERS } from '../../src/games/mancala/types.ts'
import type { Board } from '../../src/games/mancala/types.ts'
import { pitsOf } from './step01-pitsOf.ts'
import { storeOf } from './step02-storeOf.ts'

export function sweep(board: Board): Board {
  // TODO: replace this line.
  return board
}
