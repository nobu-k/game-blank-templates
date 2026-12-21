/**
 * Step 4: catch a wrong pad
 *
 * After each press, the game asks this function whether every pad you
 * pressed so far is right: your first press the same as the first pad of the
 * sequence, your second press the same as the second pad, and so on.
 *
 *     sequence   [2, 0, 3]
 *
 *     presses    [2, 0]    --->   true    both right so far
 *     presses    [2, 1]    --->   false   the second press is wrong
 *     presses    []        --->   true    nothing pressed yet
 *
 * Go through `presses` with a `for` loop. As soon as a press is not the same
 * as the pad at the same place in `sequence`, return false. If the loop gets
 * to the end, every press was right: return true.
 *
 * Right now every press counts as right, so you can't lose.
 */
import type { Sequence } from '../../src/games/echo/types.ts'

export function isCorrectSoFar(sequence: Sequence, presses: Sequence): boolean {
  // TODO: replace this line.
  return true
}
