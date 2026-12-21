/**
 * Step 1: find your pits
 *
 * The board is a list of 14 numbers: how many stones lie in each pit and
 * store. These are their positions in the list:
 *
 *         12  11  10   9   8   7      purple's pits
 *     13                           6
 *          0   1   2   3   4   5      green's pits
 *
 * Return the numbers of `player`'s six pits, in a list: 0 to 5 for
 * 'green', and 7 to 12 for 'purple'. The stores, 6 and 13, are not pits.
 *
 * Right now this returns an empty list, so nobody has a pit: you can't
 * pick one, and neither can the computer.
 */
import type { Player } from '../../src/games/mancala/types.ts'

export function pitsOf(player: Player): number[] {
  // TODO: replace this line.
  return []
}
