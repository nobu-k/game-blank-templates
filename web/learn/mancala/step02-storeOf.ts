/**
 * Step 2: find your store
 *
 * Each player has a store at one end of the board: green's is 6, on the
 * right, and purple's is 13, on the left.
 *
 *         12  11  10   9   8   7      purple's pits
 *     13                           6
 *          0   1   2   3   4   5      green's pits
 *
 * Return the number of `player`'s store.
 *
 * Right now this says 6 for both players. So all the stones go into the
 * store on the right, even the computer's, and both numbers at the top
 * count that store.
 */
import type { Player } from '../../src/games/mancala/types.ts'

export function storeOf(player: Player): number {
  // TODO: replace this line.
  return 6
}
