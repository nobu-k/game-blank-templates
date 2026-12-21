/**
 * Step 3: go round the board
 *
 * Stones go round the board counter-clockwise: to the right along the
 * bottom, up into green's store, to the left along the top, and down into
 * purple's store. Return the pit or store that comes after `pit` when
 * `player` sows:
 *
 *         12  11  10   9   8   7      purple's pits
 *     13                           6
 *          0   1   2   3   4   5      green's pits
 *
 *   1. Usually that's pit + 1.
 *   2. But stones never go into the other player's store. If pit + 1 is
 *      that store, skip it: go one further.
 *   3. There is no 14: after 13 comes 0 again.
 *
 * So for green, 5 is followed by 6, its store, and 12 by 0. For purple, 5
 * is followed by 7, and 12 by 13, its store.
 *
 * Right now this returns `pit` itself: the stones have nowhere to go, and
 * the board can't show where they would.
 */
import type { Player } from '../../src/games/mancala/types.ts'
import { storeOf } from './step02-storeOf.ts'

export function nextPit(pit: number, player: Player): number {
  // TODO: replace this line.
  return pit
}
