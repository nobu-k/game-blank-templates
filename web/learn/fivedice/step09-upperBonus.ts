/**
 * Step 9: earn the bonus
 *
 * `sheet` holds the scores so far, by category, such as
 * { ones: 3, fours: 16, chance: 22 }. A row you haven't scored yet isn't in
 * it, so here `sheet.twos` is undefined.
 *
 * When Ones to Sixes add up to 63 or more, you earn a bonus of 35 points.
 * That's three of each face, or a few more of the high ones. Return 35 when
 * the sheet earns it, and 0 when it doesn't.
 *
 * Right now everybody gets the bonus, even with an empty sheet.
 *
 * `UPPER` is the list of those six categories: ['ones', 'twos', 'threes',
 * 'fours', 'fives', 'sixes'].
 */
import { UPPER } from '../../src/games/fivedice/types.ts'
import type { Sheet } from '../../src/games/fivedice/types.ts'

export function upperBonus(sheet: Sheet): number {
  // TODO: replace this line.
  return 35
}
