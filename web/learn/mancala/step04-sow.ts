/**
 * Step 4: sow the stones
 *
 * The page calls this when `player` picks `pit`. Take all the stones out of
 * that pit, and drop them one at a time into the pits after it, one stone in
 * each, going round as your `nextPit` says.
 *
 * Return two things in an object: the new board, and `last`, the number of
 * the pit or store where the last stone landed:
 *
 *   return { board: next, last }
 *
 *   1. Copy the board: `const next = [...board]`. Leave `board` itself as
 *      it is, because the page still needs it.
 *   2. Remember how many stones are in `pit`, then set it to 0 in the copy.
 *   3. Start at `pit`. For each stone, go on to the next pit with
 *      `nextPit` and add 1 to it.
 *   4. Return the copy, and where you ended up.
 *
 * With 13 stones or more, they go all the way round and one lands back in
 * `pit`. That's fine: you emptied it first.
 *
 * Right now all the stones go straight into the player's store.
 */
import type { Board, Player, Sowing } from '../../src/games/mancala/types.ts'
import { storeOf } from './step02-storeOf.ts'
import { nextPit } from './step03-nextPit.ts'

export function sow(board: Board, pit: number, player: Player): Sowing {
  // TODO: drop the stones one at a time into the pits after this one.
  const next = [...board]
  next[storeOf(player)] += next[pit]
  next[pit] = 0
  return { board: next, last: storeOf(player) }
}
