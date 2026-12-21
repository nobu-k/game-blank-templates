/**
 * Step 11: play smart
 *
 * This picks the pit that the computer sows on Medium. The code below picks
 * any pit with stones at random, as on Easy. Make it smarter:
 *
 *   1. Find the pits whose last stone lands in the store, so that the
 *      computer goes again: `sow` tells you where the last stone lands, and
 *      `isExtraTurn` whether that gives another turn.
 *   2. Find the pits that capture: after sowing, `capture` puts more stones
 *      in the store than there were.
 *   3. Pick at random from the first list if it isn't empty, else from the
 *      second, else from all pits with stones.
 *
 * `random()` gives a number from 0 up to, but not including, 1. So
 * `Math.floor(random() * list.length)` is a random position in `list`.
 * When `player` has no stones left, the lists are empty, and this returns
 * undefined.
 */
import type { Board, Player } from '../../src/games/mancala/types.ts'
import { pitsOf } from './step01-pitsOf.ts'
import { storeOf } from './step02-storeOf.ts'
import { sow } from './step04-sow.ts'
import { isExtraTurn } from './step05-isExtraTurn.ts'
import { capture } from './step07-capture.ts'

export function chooseMove(
  board: Board,
  player: Player,
  random: () => number = Math.random,
): number | undefined {
  // TODO: go for another turn first, then for a capture.
  const pits = pitsOf(player).filter((pit) => board[pit] > 0)
  return pits[Math.floor(random() * pits.length)]
}
