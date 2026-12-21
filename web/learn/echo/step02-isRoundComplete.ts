/**
 * Step 2: finish a round
 *
 * Each round, the game shows a sequence of pads, and you press them back in
 * the same order. Both are lists of pad numbers, first to last:
 *
 *     sequence   [2, 0, 3]    the game showed pad 2, then 0, then 3
 *     presses    [2, 0]       you pressed 2, then 0: one more to go
 *
 * After each press, the game asks this function whether the round is
 * complete: whether you have pressed as many pads as the sequence has.
 * Return true when you have, and false while there are pads left to press.
 * Don't worry about wrong pads: that's step 4.
 *
 * Right now this always says no, so a round never ends: the line under the
 * board counts on past the end, as in "Your turn: 3 of 1 pressed".
 */
import type { Sequence } from '../../src/games/echo/types.ts'

export function isRoundComplete(
  sequence: Sequence,
  presses: Sequence,
): boolean {
  // TODO: replace this line.
  return false
}
