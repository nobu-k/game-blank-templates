import { countFaces, hasOfAKind, isFullHouse, longestRun } from './game.ts'
import type { Dice } from './types.ts'

/** The combinations the dice make, by the names on the sheet, for the tray under the dice. */
export function madeOf(dice: Dice): string[] {
  const counts = countFaces(dice)
  const run = longestRun(dice)
  const made: [boolean, string][] = [
    [hasOfAKind(counts, 3), 'Three of a kind'],
    [hasOfAKind(counts, 4), 'Four of a kind'],
    [isFullHouse(counts), 'Full house'],
    [run >= 4, 'Small straight'],
    [run >= 5, 'Large straight'],
    [hasOfAKind(counts, 5), 'Five of a kind'],
  ]
  return made.filter(([isMade]) => isMade).map(([, name]) => name)
}
