/**
 * Step 5: play the whole sequence
 *
 * The game plays the sequence one pad after the other, and each pad gets a
 * turn of the same length. At a speed of 1 pad a second, each turn takes one
 * second. A pad is lit for the first three quarters of its turn and dark for
 * the last quarter, so that the same pad twice in a row blinks twice. Here is
 * the sequence [2, 0, 0, 3] at that speed, one mark per quarter of a second:
 *
 *     seconds    0   1   2   3   4
 *     lit pad    222.000.000.333.        (. means none)
 *
 * The page asks this function many times a second which pad is lit
 * `seconds` after the playback began, at `speed` pads a second. Return that
 * pad, or `null` when none is lit: in a dark quarter, or after the end.
 *
 *  1. Work out how many turns have gone by: `seconds * speed`. At 2.5
 *     seconds and a speed of 1, that's 2.5 turns.
 *  2. Round that down with `Math.floor`, and you have the place of the pad
 *     whose turn it is: 2, so sequence[2], the third pad.
 *  3. If that place is past the end of the sequence, return null.
 *  4. Subtract the place from the turns: 2.5 - 2 is 0.5, so this turn is
 *     half over. If that is LIT_PART (0.75) or more, the pad has gone dark:
 *     return null.
 *  5. If not, return the pad at that place in the sequence.
 *
 * Right now the newest pad is lit for the whole playback, so you only see
 * the pad that was just added, and have to remember the others.
 */
import { LIT_PART } from '../../src/games/echo/types.ts'
import type { Pad, Sequence } from '../../src/games/echo/types.ts'

export function litPadAt(
  sequence: Sequence,
  seconds: number,
  speed: number,
): Pad | null {
  // TODO: light each pad in its turn.
  return sequence[sequence.length - 1]
}
