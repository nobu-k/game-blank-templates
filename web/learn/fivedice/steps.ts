import {
  describeList,
  describeSheet,
} from '../../src/games/fivedice/describe.ts'
import { LOWER } from '../../src/games/fivedice/types.ts'
import type { Sheet } from '../../src/games/fivedice/types.ts'
import { check } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/fivedice/game.ts')

/** Gives the numbers in `values` one after the other, for a random() that can be checked. */
const sequence = (...values: number[]) => {
  let next = 0
  return () => values[next++ % values.length]
}

const NONE_KEPT = [false, false, false, false, false]

/** The counts that countFaces gives for these dice, worked out here so a check never depends on the learner's. */
const countsOf = (dice: readonly number[]) =>
  [0, 1, 2, 3, 4, 5, 6].map(
    (face) => dice.filter((die) => die === face).length,
  )

const diceContext = (dice: readonly number[]) => [
  { label: 'dice', text: describeList(dice) },
]

const countsContext = (dice: readonly number[]) => [
  ...diceContext(dice),
  { label: 'counts', text: describeList(countsOf(dice)) },
]

const sheetContext = (sheet: Sheet) => [
  { label: 'sheet', text: describeSheet(sheet) },
]

/** What the lower rows score with some dice, one per line, as the sheet shows them. */
const describeLower = (scores: readonly unknown[]) =>
  LOWER.map((category, index) => `${category}: ${String(scores[index])}`).join(
    '\n',
  )

const threeOfEach: Sheet = {
  ones: 3,
  twos: 6,
  threes: 9,
  fours: 12,
  fives: 15,
  sixes: 18,
}

const fullSheet: Sheet = {
  ...threeOfEach,
  threeKind: 24,
  fourKind: 0,
  fullHouse: 25,
  smallStraight: 30,
  largeStraight: 0,
  fiveKind: 0,
  chance: 21,
}

const shortSheet: Sheet = {
  ones: 2,
  twos: 4,
  threes: 9,
  fours: 8,
  fives: 15,
  sixes: 12,
  threeKind: 17,
  fourKind: 22,
  fullHouse: 25,
  smallStraight: 30,
  largeStraight: 40,
  fiveKind: 50,
  chance: 23,
}

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'rollDice',
    file: 'step01-rollDice.ts',
    goal: 'Roll the dice you don’t keep.',
    hint: 'dice.map((die, index) => …) makes a new list with one item for each die, and kept[index] says whether to keep it. Math.floor(random() * 6) is a whole number from 0 to 5: add 1.',
    tryIt:
      'Press Roll: the dice land on random faces. Click a die to keep it, then roll again: only the others change. When you’re done, pick any row on the sheet to end the turn.',
    checks: ({ rollDice }) => {
      const roll = (
        call: string,
        dice: number[],
        kept: boolean[],
        random: () => number,
        expected: string,
      ) =>
        check(
          call,
          () => rollDice([...dice], [...kept], random),
          expected,
          describeList,
          [...diceContext(dice), { label: 'kept', text: describeList(kept) }],
        )
      return [
        roll(
          'rollDice(dice, kept, () => 0.99)',
          [1, 1, 1, 1, 1],
          NONE_KEPT,
          () => 0.99,
          '[6, 6, 6, 6, 6]',
        ),
        roll(
          'rollDice(dice, kept, () => 0)',
          [6, 6, 6, 6, 6],
          NONE_KEPT,
          () => 0,
          '[1, 1, 1, 1, 1]',
        ),
        roll(
          'rollDice(dice, kept, random), where random() gives 0, then 0.2, 0.4, 0.6 and 0.8',
          [6, 6, 6, 6, 6],
          NONE_KEPT,
          sequence(0, 0.2, 0.4, 0.6, 0.8),
          '[1, 2, 3, 4, 5]',
        ),
        roll(
          'rollDice(dice, kept, () => 0.5)',
          [2, 3, 4, 5, 6],
          [true, false, true, false, false],
          () => 0.5,
          '[2, 4, 4, 4, 4]',
        ),
        check(
          'dice after rollDice(dice, kept, () => 0.99)',
          () => {
            const dice = [1, 1, 1, 1, 1]
            rollDice(dice, NONE_KEPT, () => 0.99)
            return dice
          },
          '[1, 1, 1, 1, 1]',
          describeList,
        ),
      ]
    },
  },
  {
    name: 'countFaces',
    file: 'step02-countFaces.ts',
    goal: 'Count how many dice show each face.',
    hint: 'Go through the dice with for (const die of dice) { … }, and add 1 to the count for that face: counts[die] += 1.',
    tryIt:
      'Keep matching dice and roll again until three of them match: the tray under the dice says Three of a kind. Four and five of a kind show up too.',
    checks: ({ countFaces }) =>
      [[3, 1, 3, 6, 3], [5, 5, 5, 5, 5], [2, 6, 4, 1, 5], []].map((dice) =>
        check(
          `countFaces(${describeList(dice)})`,
          () => countFaces([...dice]),
          describeList(countsOf(dice)),
          describeList,
        ),
      ),
  },
  {
    name: 'sumOfDice',
    file: 'step03-sumOfDice.ts',
    goal: 'Add up the dice.',
    hint: 'Start with let sum = 0, add each die to it in a for…of loop, and return sum after the loop.',
    tryIt:
      'Roll, then look at Chance on the sheet: it shows what your dice add up to. Click it to score that.',
    checks: ({ sumOfDice }) =>
      (
        [
          [[1, 2, 3, 4, 5], 15],
          [[6, 6, 6, 6, 6], 30],
          [[2, 3, 3, 5, 1], 14],
          [[], 0],
        ] as const
      ).map(([dice, sum]) =>
        check(
          `sumOfDice(${describeList(dice)})`,
          () => sumOfDice([...dice]),
          String(sum),
        ),
      ),
  },
  {
    name: 'upperScore',
    file: 'step04-upperScore.ts',
    goal: 'Score the dice that show one face.',
    hint: 'countFaces(dice)[face] is how many dice show face, and each of them is worth face points. Or add up the dice that equal face in a loop.',
    tryIt:
      'Roll: the rows from Ones to Sixes show what they would score. Keep the dice of one face, roll for more of them, then click its row.',
    checks: ({ upperScore }) =>
      (
        [
          [[3, 1, 3, 6, 3], 3, 9],
          [[3, 1, 3, 6, 3], 1, 1],
          [[3, 1, 3, 6, 3], 5, 0],
          [[6, 6, 6, 6, 6], 6, 30],
        ] as const
      ).map(([dice, face, score]) =>
        check(
          `upperScore(${describeList(dice)}, ${face})`,
          () => upperScore([...dice], face),
          String(score),
        ),
      ),
  },
  {
    name: 'hasOfAKind',
    file: 'step05-hasOfAKind.ts',
    goal: 'Find out whether at least n dice show the same face.',
    hint: 'Loop over the counts and return true as soon as one of them is n or more. After the loop, return false. counts.some((count) => …) does the same in one line.',
    tryIt:
      'Keep matching dice until four of them match: the tray now says Three of a kind as well as Four of a kind, because four 4s are three 4s too.',
    checks: ({ hasOfAKind }) =>
      (
        [
          [[4, 4, 2, 4, 6], 3, true],
          [[4, 4, 2, 4, 4], 3, true],
          [[5, 5, 5, 5, 5], 4, true],
          [[4, 4, 2, 4, 4], 5, false],
          [[1, 2, 2, 3, 3], 3, false],
        ] as const
      ).map(([dice, n, result]) =>
        check(
          `hasOfAKind(counts, ${n})`,
          () => hasOfAKind(countsOf(dice), n),
          String(result),
          String,
          countsContext(dice),
        ),
      ),
  },
  {
    name: 'isFullHouse',
    file: 'step06-isFullHouse.ts',
    goal: 'Spot three of one face and two of another.',
    hint: 'counts.includes(3) is true when some face shows on exactly three dice. You need that and the same for two: put them together with &&.',
    tryIt:
      'Keep three of one face and two of another, or roll until you get them: the tray says Full house.',
    checks: ({ isFullHouse }) =>
      (
        [
          [[2, 5, 2, 5, 5], true],
          [[6, 1, 1, 6, 6], true],
          [[2, 2, 2, 2, 5], false],
          [[3, 3, 3, 3, 3], false],
          [[1, 1, 2, 2, 3], false],
        ] as const
      ).map(([dice, result]) =>
        check(
          'isFullHouse(counts)',
          () => isFullHouse(countsOf(dice)),
          String(result),
          String,
          countsContext(dice),
        ),
      ),
  },
  {
    name: 'longestRun',
    file: 'step07-longestRun.ts',
    goal: 'Find the most faces in a row.',
    hint: 'for (let face = 1; face <= 6; face++) { … } goes through the faces, and dice.includes(face) tells you whether a die shows one. Math.max(longest, run) is the bigger of the two.',
    tryIt:
      'Roll four faces in a row, such as 2 3 4 5: the tray says Small straight. With five in a row it says Large straight as well.',
    checks: ({ longestRun }) =>
      (
        [
          [[3, 1, 4, 2, 6], 4],
          [[6, 2, 5, 3, 4], 5],
          [[1, 2, 4, 5, 6], 3],
          [[2, 3, 2, 3, 6], 2],
          [[5, 5, 5, 5, 5], 1],
        ] as const
      ).map(([dice, run]) =>
        check(
          `longestRun(${describeList(dice)})`,
          () => longestRun([...dice]),
          String(run),
        ),
      ),
  },
  {
    name: 'scoreFor',
    file: 'step08-scoreFor.ts',
    goal: 'Score the six rows that need a combination.',
    hint: "Put both tests in one if with &&, such as if (category === 'fullHouse' && isFullHouse(counts)) return 25. A row the dice don’t make goes on to the return 0 at the end.",
    tryIt:
      'The whole sheet scores now: Three of a kind, Full house, the straights and Five of a kind show their points when your dice make them, and 0 when they don’t.',
    checks: ({ scoreFor }) =>
      (
        [
          [[3, 3, 3, 3, 3], [15, 15, 0, 0, 0, 50, 15]],
          [[2, 5, 2, 5, 5], [19, 0, 25, 0, 0, 0, 19]],
          [[6, 6, 1, 6, 6], [25, 25, 0, 0, 0, 0, 25]],
          [[4, 3, 1, 2, 4], [0, 0, 0, 30, 0, 0, 14]],
          [[6, 2, 5, 3, 4], [0, 0, 0, 30, 40, 0, 20]],
        ] as const
      ).map(([dice, scores]) =>
        check(
          `scoreFor(category, ${describeList(dice)}) for each row of the lower half`,
          () => LOWER.map((category) => scoreFor(category, [...dice])),
          describeLower(scores),
          describeLower,
        ),
      ),
  },
  {
    name: 'upperBonus',
    file: 'step09-upperBonus.ts',
    goal: 'Give 35 points when Ones to Sixes add up to 63 or more.',
    hint: 'Loop with for (const category of UPPER) and add sheet[category] to a total. A row that isn’t on the sheet yet gives undefined: sheet[category] ?? 0 uses 0 instead.',
    tryIt:
      'The Bonus row no longer gives away 35 points: you earn them when Ones to Sixes add up to 63 or more. The number beside Bonus shows how far you are.',
    checks: ({ upperBonus }) =>
      (
        [
          [{}, 0],
          [threeOfEach, 35],
          [{ ...threeOfEach, ones: 2 }, 0],
          [{ fours: 16, fives: 25, sixes: 30, chance: 30 }, 35],
          [{ ones: 4, twos: 8, threes: 9, fiveKind: 50, chance: 25 }, 0],
        ] as const
      ).map(([sheet, bonus]) =>
        check(
          'upperBonus(sheet)',
          () => upperBonus({ ...sheet }),
          String(bonus),
          String,
          sheetContext(sheet),
        ),
      ),
  },
  {
    name: 'totalScore',
    file: 'step10-totalScore.ts',
    goal: 'Add up every score on the sheet, with the bonus.',
    hint: 'Start with let total = upperBonus(sheet), then add sheet[category] ?? 0 for each category in CATEGORIES.',
    tryIt:
      'Your score adds up as you play. Fill all 13 rows to finish the game: Best keeps your highest total.',
    checks: ({ totalScore }) =>
      (
        [
          [{}, 0],
          [{ ones: 3, fullHouse: 25, chance: 22 }, 50],
          [fullSheet, 198],
          [shortSheet, 257],
        ] as const
      ).map(([sheet, total]) =>
        check(
          'totalScore(sheet)',
          () => totalScore({ ...sheet }),
          String(total),
          String,
          sheetContext(sheet),
        ),
      ),
  },
]
