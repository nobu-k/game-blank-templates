/**
 * Step 5: go again
 *
 * When your last stone lands in your own store, you sow again. `last` is
 * where `player`'s last stone landed. Return true if that's `player`'s
 * store, and false otherwise.
 *
 * Right now this always says false, so the turn always passes.
 */
import type { Player } from '../../src/games/mancala/types.ts'
import { storeOf } from './step02-storeOf.ts'

export function isExtraTurn(last: number, player: Player): boolean {
  // TODO: replace this line.
  return false
}
