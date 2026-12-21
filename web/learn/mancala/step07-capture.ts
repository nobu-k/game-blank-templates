/**
 * Step 7: capture
 *
 * `board` is the board after `player` sowed, and `last` is where their
 * last stone landed. If `last` is one of their own pits, and it was empty
 * before, so it holds only that one stone now, they capture: that stone,
 * and all the stones in the pit across, go into their store.
 *
 *   1. If `last` isn't one of `pitsOf(player)`, or doesn't hold exactly 1
 *      stone, return `board` as it is.
 *   2. Otherwise copy the board. In the copy, add the stones in `last` and
 *      in the pit across to the player's store, and set both pits to 0.
 *   3. Return the copy.
 *
 * Leave `board` itself as it is.
 *
 * Right now this returns `board` as it is, so nobody ever captures.
 */
import type { Board, Player } from '../../src/games/mancala/types.ts'
import { pitsOf } from './step01-pitsOf.ts'
import { storeOf } from './step02-storeOf.ts'
import { oppositePit } from './step06-oppositePit.ts'

export function capture(board: Board, last: number, player: Player): Board {
  // TODO: capture the stones across.
  return board
}
