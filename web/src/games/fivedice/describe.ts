/**
 * Dice and sheets as text, for the checks in learn/ and the tests. This file
 * must not import ./game.ts: in learning mode that is the learner's code.
 */
import { CATEGORIES } from './types.ts'
import type { Sheet } from './types.ts'

/** A list the way JavaScript writes it, such as [3, 1, 3, 6, 3]. */
export const describeList = (list: readonly unknown[]) =>
  `[${list.map(String).join(', ')}]`

/** The scores on a sheet, one per line in sheet order, such as `fours: 16`. */
export function describeSheet(sheet: Sheet): string {
  const lines = CATEGORIES.filter(
    (category) => sheet[category] !== undefined,
  ).map((category) => `${category}: ${sheet[category]}`)
  return lines.join('\n') || 'nothing scored yet: {}'
}
