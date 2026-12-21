/**
 * Step 8: score every row
 *
 * The sheet asks this function what the dice would score in each empty row,
 * and writes it down when you pick one. Ones to Sixes and Chance work
 * already. The six rows in between score 0 for now.
 *
 * Each of them scores only when the dice make it, and 0 otherwise:
 *
 *     category         the dice make it when       points
 *     'threeKind'      hasOfAKind(counts, 3)       all the dice added up
 *     'fourKind'       hasOfAKind(counts, 4)       all the dice added up
 *     'fullHouse'      isFullHouse(counts)         25
 *     'smallStraight'  longestRun(dice) is 4 or 5  30
 *     'largeStraight'  longestRun(dice) is 5       40
 *     'fiveKind'       hasOfAKind(counts, 5)       50
 *
 * One way to do it:
 *
 *   1. Count the faces once: `const counts = countFaces(dice)`.
 *   2. For each of the six rows, write an `if` that checks the category
 *      and whether the dice make it, and returns the points.
 *   3. Keep the `return 0` at the end: it's what a row scores when the dice
 *      don't make it.
 *
 * So [2, 5, 2, 5, 5] scores 25 as a full house and 19 as three of a kind,
 * but 0 as four of a kind.
 */
import type { Category, Dice } from '../../src/games/fivedice/types.ts'
import { countFaces } from './step02-countFaces.ts'
import { sumOfDice } from './step03-sumOfDice.ts'
import { upperScore } from './step04-upperScore.ts'
import { hasOfAKind } from './step05-hasOfAKind.ts'
import { isFullHouse } from './step06-isFullHouse.ts'
import { longestRun } from './step07-longestRun.ts'

export function scoreFor(category: Category, dice: Dice): number {
  if (category === 'ones') return upperScore(dice, 1)
  if (category === 'twos') return upperScore(dice, 2)
  if (category === 'threes') return upperScore(dice, 3)
  if (category === 'fours') return upperScore(dice, 4)
  if (category === 'fives') return upperScore(dice, 5)
  if (category === 'sixes') return upperScore(dice, 6)
  if (category === 'chance') return sumOfDice(dice)

  // TODO: score the other six rows here.
  return 0
}
