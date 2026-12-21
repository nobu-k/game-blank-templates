/**
 * Step 10: add up the score
 *
 * Return every score on the sheet added up, with the bonus from your
 * `upperBonus`. Rows that aren't scored yet aren't in `sheet`: leave
 * them out.
 *
 *     sheet    { ones: 3, fullHouse: 25, chance: 22 }    total 50
 *
 * Right now the score is always 0: at the top, at the bottom of the sheet
 * and at the end of the game, so you can never set a best score.
 *
 * `CATEGORIES` is the list of all 13 categories, from 'ones' to 'chance'.
 */
import { CATEGORIES } from '../../src/games/fivedice/types.ts'
import type { Sheet } from '../../src/games/fivedice/types.ts'
import { upperBonus } from './step09-upperBonus.ts'

export function totalScore(sheet: Sheet): number {
  // TODO: replace this line.
  return 0
}
