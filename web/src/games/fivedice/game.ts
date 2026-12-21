/**
 * The logic of Five Dice as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { CATEGORIES, UPPER } from './types.ts'
import type { Category, Dice, Kept, Sheet } from './types.ts'

/** New dice: a kept die shows the same face, every other one a random face from 1 to 6. */
export function rollDice(
  dice: Dice,
  kept: Kept,
  random: () => number = Math.random,
): Dice {
  return dice.map((die, index) =>
    kept[index] ? die : Math.floor(random() * 6) + 1,
  )
}

/** How many dice show each face: `counts[face]` for faces 1 to 6, and `counts[0]` is 0. */
export function countFaces(dice: Dice): number[] {
  const counts = [0, 0, 0, 0, 0, 0, 0]
  for (const die of dice) counts[die] += 1
  return counts
}

/** The faces of all the dice added up. */
export function sumOfDice(dice: Dice): number {
  let sum = 0
  for (const die of dice) sum += die
  return sum
}

/** What Ones to Sixes score: the dice that show `face`, added up. */
export function upperScore(dice: Dice, face: number): number {
  return countFaces(dice)[face] * face
}

/** Whether at least `n` dice show the same face. */
export function hasOfAKind(counts: readonly number[], n: number): boolean {
  return counts.some((count) => count >= n)
}

/** Whether the dice are three of one face and two of another. */
export function isFullHouse(counts: readonly number[]): boolean {
  return counts.includes(3) && counts.includes(2)
}

/** The most faces in a row that the dice show, such as 4 for 3 1 4 2 6. */
export function longestRun(dice: Dice): number {
  let run = 0
  let longest = 0
  for (let face = 1; face <= 6; face++) {
    run = dice.includes(face) ? run + 1 : 0
    longest = Math.max(longest, run)
  }
  return longest
}

/** What the dice would score in a category. */
export function scoreFor(category: Category, dice: Dice): number {
  if (category === 'ones') return upperScore(dice, 1)
  if (category === 'twos') return upperScore(dice, 2)
  if (category === 'threes') return upperScore(dice, 3)
  if (category === 'fours') return upperScore(dice, 4)
  if (category === 'fives') return upperScore(dice, 5)
  if (category === 'sixes') return upperScore(dice, 6)
  if (category === 'chance') return sumOfDice(dice)

  const counts = countFaces(dice)
  const run = longestRun(dice)
  if (category === 'threeKind' && hasOfAKind(counts, 3)) return sumOfDice(dice)
  if (category === 'fourKind' && hasOfAKind(counts, 4)) return sumOfDice(dice)
  if (category === 'fullHouse' && isFullHouse(counts)) return 25
  if (category === 'smallStraight' && run >= 4) return 30
  if (category === 'largeStraight' && run === 5) return 40
  if (category === 'fiveKind' && hasOfAKind(counts, 5)) return 50
  return 0
}

/** 35 points when Ones to Sixes add up to 63 or more, otherwise 0. */
export function upperBonus(sheet: Sheet): number {
  let total = 0
  for (const category of UPPER) total += sheet[category] ?? 0
  return total >= 63 ? 35 : 0
}

/** Every score on the sheet added up, with the bonus. */
export function totalScore(sheet: Sheet): number {
  let total = upperBonus(sheet)
  for (const category of CATEGORIES) total += sheet[category] ?? 0
  return total
}
