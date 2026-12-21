/**
 * Step 2: find the top disc
 *
 * Only the disc on top of a peg can move. When you click a peg, it lifts the
 * disc this function finds.
 *
 * `peg` is the list of discs on one peg, from the bottom up, so the disc on
 * top is the last one in the list:
 *
 *       1
 *      222        [3, 2, 1]: the top disc is 1
 *     33333
 *
 * Return the top disc. A peg can be empty, `[]`: then return 0, which
 * stands for "no disc".
 *
 * Right now this returns the first disc in the list, the one at the bottom.
 * Click the left peg and watch the largest disc come out from under the
 * others!
 */
import type { Peg } from '../../src/games/towers/types.ts'

export function topDisc(peg: Peg): number {
  // TODO: replace this line.
  return peg[0] ?? 0
}
