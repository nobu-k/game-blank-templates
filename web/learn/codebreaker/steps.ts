import { describeCode } from '../../src/games/codebreaker/pegs.ts'
import type { Answer, Code, Turn } from '../../src/games/codebreaker/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/codebreaker/game.ts')

/** A list of numbers as it is written in the code, such as [0, 2, 5]. */
const describeList = (list: unknown) =>
  Array.isArray(list) ? `[${list.join(', ')}]` : String(list)

const describeAnswer = (answer: Answer) =>
  typeof answer === 'object' && answer !== null
    ? `{ rightPlace: ${answer.rightPlace}, wrongPlace: ${answer.wrongPlace} }`
    : String(answer)

/** One code per line, sorted, because their order doesn't matter. */
const describeCodes = (codes: readonly Code[]) =>
  Array.isArray(codes)
    ? codes.map(describeList).sort().join('\n') || 'an empty list'
    : String(codes)

/** The code and the guess in colors, so the numbers are easier to picture. */
const inColors = (code: Code, guess: Code) => [
  {
    label: 'in colors',
    text: `code:  ${describeCode(code)}\nguess: ${describeCode(guess)}`,
  },
]

/** Gives the numbers in `values` one after the other, for a random() that can be checked. */
const sequence = (...values: number[]) => {
  let next = 0
  return () => values[next++ % values.length]
}

const someCodes: Code[] = [
  [0, 0, 1, 1],
  [0, 1, 2, 3],
  [1, 1, 0, 0],
  [2, 2, 2, 2],
  [0, 0, 0, 0],
  [3, 2, 1, 0],
]

const turn = (guess: Code, rightPlace: number, wrongPlace: number): Turn => ({
  guess,
  answer: { rightPlace, wrongPlace },
})

const twoReds = [turn([0, 0, 0, 0], 2, 0)]
const thenSwapped = [...twoReds, turn([1, 1, 0, 0], 0, 4)]
const allWrongPlace = [turn([0, 1, 2, 3], 0, 4)]

const describeHistory = (history: readonly Turn[]) =>
  history
    .map(
      ({ guess, answer }) =>
        `${describeList(guess)} got ${describeAnswer(answer)}`,
    )
    .join('\n') || 'no guesses yet'

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'addPeg',
    file: 'step01-addPeg.ts',
    goal: 'Put the color you picked at the end of the guess, unless it is full.',
    hint: '[...guess, color] is a new list with color at the end. Check guess.length < CODE_LENGTH first, and return guess as it is when it’s full.',
    tryIt:
      'Click the colors, or press the keys 1 to 6: pegs fill the row, four at most. There’s no taking them back yet.',
    checks: ({ addPeg }) => [
      baseCheck('addPeg([], 2)', () => addPeg([], 2), '[2]', describeList),
      baseCheck(
        'addPeg([0, 1], 5)',
        () => addPeg([0, 1], 5),
        '[0, 1, 5]',
        describeList,
      ),
      baseCheck(
        'addPeg([0, 1, 2, 3], 4), where the guess is full',
        () => addPeg([0, 1, 2, 3], 4),
        '[0, 1, 2, 3]',
        describeList,
      ),
      baseCheck(
        'guess after addPeg(guess, 4), where guess is [0, 1]',
        () => {
          const guess = [0, 1]
          addPeg(guess, 4)
          return guess
        },
        '[0, 1]',
        describeList,
      ),
    ],
  },
  {
    name: 'removePeg',
    file: 'step02-removePeg.ts',
    goal: 'Take the last peg off the guess.',
    hint: 'guess.slice(0, guess.length - 1) is a new list with every peg but the last one. For an empty guess, that’s guess.slice(0, -1). Try it: what does it give?',
    tryIt:
      'Pick a few colors, then press Backspace or the button next to the colors: the last peg comes off. The Check button doesn’t work yet.',
    checks: ({ removePeg }) => [
      baseCheck(
        'removePeg([3, 1, 4])',
        () => removePeg([3, 1, 4]),
        '[3, 1]',
        describeList,
      ),
      baseCheck('removePeg([5])', () => removePeg([5]), '[]', describeList),
      baseCheck('removePeg([])', () => removePeg([]), '[]', describeList),
      baseCheck(
        'guess after removePeg(guess), where guess is [3, 1, 4]',
        () => {
          const guess = [3, 1, 4]
          removePeg(guess)
          return guess
        },
        '[3, 1, 4]',
        describeList,
      ),
    ],
  },
  {
    name: 'isComplete',
    file: 'step03-isComplete.ts',
    goal: 'Find out whether the guess has all its pegs.',
    hint: 'Compare guess.length with CODE_LENGTH using ===, and return the result.',
    tryIt:
      'Fill a row and press Check, or Enter: the guess stays on the board and the next row opens. No markers yet, and after 10 guesses the code shows: four reds, every time.',
    checks: ({ isComplete }) => [
      baseCheck(
        'isComplete([0, 1, 2, 3])',
        () => isComplete([0, 1, 2, 3]),
        'true',
      ),
      baseCheck('isComplete([5, 5, 5])', () => isComplete([5, 5, 5]), 'false'),
      baseCheck('isComplete([])', () => isComplete([]), 'false'),
    ],
  },
  {
    name: 'randomCode',
    file: 'step04-randomCode.ts',
    goal: 'Make a code of random colors.',
    hint: 'Start with an empty list: const code: number[] = []. In a loop that runs length times, push Math.floor(random() * colors). Then return the list.',
    tryIt:
      'Press Give up to see the hidden code, then New game and Give up again: a new code every time.',
    checks: ({ randomCode }) => [
      baseCheck(
        'randomCode(4, 6, () => 0)',
        () => randomCode(4, 6, () => 0),
        '[0, 0, 0, 0]',
        describeList,
      ),
      baseCheck(
        'randomCode(4, 6, () => 0.5)',
        () => randomCode(4, 6, () => 0.5),
        '[3, 3, 3, 3]',
        describeList,
      ),
      baseCheck(
        'randomCode(3, 6, random), where random() gives 0.1, then 0.4 and 0.99',
        () => randomCode(3, 6, sequence(0.1, 0.4, 0.99)),
        '[0, 2, 5]',
        describeList,
      ),
      baseCheck(
        'randomCode(5, 2, random), where random() gives 0.9, then 0.2, 0.6, 0.4 and 0.5',
        () => randomCode(5, 2, sequence(0.9, 0.2, 0.6, 0.4, 0.5)),
        '[1, 0, 1, 0, 1]',
        describeList,
      ),
    ],
  },
  {
    name: 'exactMatches',
    file: 'step05-exactMatches.ts',
    goal: 'Count the places where the code and the guess have the same color.',
    hint: 'Make a counter, let count = 0. Loop with for (let i = 0; i < code.length; i++), and add 1 to count when code[i] === guess[i]. Return count after the loop.',
    tryIt:
      'Make a guess: it gets a dot for every peg of the right color in the right place. A right color in the wrong place doesn’t get anything yet.',
    checks: ({ exactMatches }) => {
      const match = (code: Code, guess: Code, expected: number) =>
        baseCheck(
          `exactMatches(${describeList(code)}, ${describeList(guess)})`,
          () => exactMatches(code, guess),
          String(expected),
          String,
          inColors(code, guess),
        )
      return [
        match([0, 1, 2, 3], [0, 1, 2, 3], 4),
        match([0, 1, 2, 3], [3, 2, 1, 0], 0),
        match([0, 2, 2, 3], [0, 0, 2, 5], 2),
        match([4, 0, 0, 5], [1, 2, 3, 5], 1),
      ]
    },
  },
  {
    name: 'colorCounts',
    file: 'step06-colorCounts.ts',
    goal: 'Count how many times each color is in a list.',
    hint: 'for (const color of list) goes through the colors of the list one by one. Inside, counts[color] += 1 adds 1 to that color’s count.',
    tryIt:
      'Rings now show right colors in the wrong place. But guess four pegs of one color: if it’s in the code, you get four markers. Four pegs of the same color can’t be in the wrong place! You fix that next.',
    checks: ({ colorCounts }) => [
      baseCheck(
        'colorCounts([0, 2, 2, 5])',
        () => colorCounts([0, 2, 2, 5]),
        '[1, 0, 2, 0, 0, 1]',
        describeList,
      ),
      baseCheck(
        'colorCounts([3, 3, 3, 3])',
        () => colorCounts([3, 3, 3, 3]),
        '[0, 0, 0, 4, 0, 0]',
        describeList,
      ),
      baseCheck(
        'colorCounts([])',
        () => colorCounts([]),
        '[0, 0, 0, 0, 0, 0]',
        describeList,
      ),
    ],
  },
  {
    name: 'answer',
    file: 'step07-answer.ts',
    goal: 'Count the right colors in the right place and in the wrong place, each color only as often as it is in the code.',
    hint: 'const inCode = colorCounts(code) and const inGuess = colorCounts(guess). Loop over the colors with for (let color = 0; color < 6; color++), adding Math.min(inCode[color], inGuess[color]) to a total. Then wrongPlace is the total minus rightPlace.',
    tryIt:
      'Guess four pegs of one color again: now you only get dots, one for each time that color is in the code. Crack the code! The game doesn’t notice yet when you do.',
    checks: ({ answer }) => {
      const respond = (code: Code, guess: Code, expected: Answer) =>
        baseCheck(
          `answer(${describeList(code)}, ${describeList(guess)})`,
          () => answer(code, guess),
          describeAnswer(expected),
          describeAnswer,
          inColors(code, guess),
        )
      return [
        respond([0, 1, 2, 3], [0, 1, 2, 3], { rightPlace: 4, wrongPlace: 0 }),
        respond([0, 1, 2, 3], [3, 2, 1, 0], { rightPlace: 0, wrongPlace: 4 }),
        respond([0, 1, 2, 3], [0, 0, 0, 0], { rightPlace: 1, wrongPlace: 0 }),
        respond([0, 2, 3, 3], [2, 0, 2, 2], { rightPlace: 0, wrongPlace: 2 }),
        baseCheck(
          'code and guess after answer(code, guess), where code is [0, 0, 1, 1] and guess is [1, 1, 1, 0]',
          () => {
            const code = [0, 0, 1, 1]
            const guess = [1, 1, 1, 0]
            answer(code, guess)
            return `code: ${describeList(code)}, guess: ${describeList(guess)}`
          },
          'code: [0, 0, 1, 1], guess: [1, 1, 1, 0]',
        ),
      ]
    },
  },
  {
    name: 'isSolved',
    file: 'step08-isSolved.ts',
    goal: 'Find out whether an answer means the code is cracked.',
    hint: 'answer.rightPlace is the number of dots. Compare it with CODE_LENGTH.',
    tryIt:
      'Crack the code: the game ends, tells you how many guesses you took and remembers your best. Can you do it in five?',
    checks: ({ isSolved }) =>
      (
        [
          [4, 0, true],
          [3, 0, false],
          [0, 4, false],
          [2, 2, false],
        ] as const
      ).map(([rightPlace, wrongPlace, expected]) =>
        baseCheck(
          `isSolved(${describeAnswer({ rightPlace, wrongPlace })})`,
          () => isSolved({ rightPlace, wrongPlace }),
          String(expected),
        ),
      ),
  },
  {
    name: 'allCodes',
    file: 'step09-allCodes.ts',
    goal: 'Make a list of every code there is.',
    hint: 'Two loops inside a third one: the outer loop runs length times, the one inside it goes through codes, and the innermost one through the colors. Remember to put codes = longer after the inner loops.',
    tryIt:
      'Set Possible codes to Show: before your first guess, 1,296 codes could be the hidden one. The number doesn’t go down yet.',
    checks: ({ allCodes }) => [
      baseCheck(
        'allCodes(1, 3)',
        () => allCodes(1, 3),
        describeCodes([[0], [1], [2]]),
        describeCodes,
      ),
      baseCheck(
        'allCodes(2, 2)',
        () => allCodes(2, 2),
        describeCodes([
          [0, 0],
          [0, 1],
          [1, 0],
          [1, 1],
        ]),
        describeCodes,
      ),
      baseCheck(
        'allCodes(3, 2)',
        () => allCodes(3, 2),
        describeCodes([
          [0, 0, 0],
          [0, 0, 1],
          [0, 1, 0],
          [0, 1, 1],
          [1, 0, 0],
          [1, 0, 1],
          [1, 1, 0],
          [1, 1, 1],
        ]),
        describeCodes,
      ),
      baseCheck(
        'allCodes(4, 6)',
        () => allCodes(4, 6),
        '1296 codes, all different',
        (codes) =>
          Array.isArray(codes)
            ? `${codes.length} codes, ${new Set(codes.map(String)).size === codes.length ? 'all different' : 'some of them the same'}`
            : String(codes),
      ),
    ],
  },
  {
    name: 'stillPossible',
    file: 'step10-stillPossible.ts',
    goal: 'Keep the codes that would have given the same answer to every guess so far.',
    hint: 'codes.filter((code) => history.every((turn) => …)). Inside, const result = answer(code, turn.guess), then compare result.rightPlace with turn.answer.rightPlace, and the same for wrongPlace, joined with &&.',
    tryIt:
      'Make a guess: the Possible number drops to the codes that fit every answer so far. When it says 1, you know the code. Now crack it in as few guesses as you can!',
    checks: ({ stillPossible }) => {
      const keep = (history: readonly Turn[], expected: readonly Code[]) =>
        baseCheck(
          'stillPossible(codes, history)',
          () => stillPossible(someCodes, history),
          describeCodes(expected),
          describeCodes,
          [
            { label: 'codes', text: describeCodes(someCodes) },
            { label: 'history', text: describeHistory(history) },
          ],
        )
      return [
        keep([], someCodes),
        keep(twoReds, [
          [0, 0, 1, 1],
          [1, 1, 0, 0],
        ]),
        keep(thenSwapped, [[0, 0, 1, 1]]),
        keep(allWrongPlace, [[3, 2, 1, 0]]),
        baseCheck(
          'codes after stillPossible(codes, history)',
          () => {
            const codes = someCodes.map((code) => [...code])
            stillPossible(codes, twoReds)
            return codes
          },
          describeCodes(someCodes),
          describeCodes,
        ),
      ]
    },
  },
]
