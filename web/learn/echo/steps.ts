import type { Sequence } from '../../src/games/echo/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/echo/game.ts')

/** A list as it is written in code, such as [2, 0, 3]. */
const describeList = (list: unknown) =>
  Array.isArray(list) ? `[${list.join(', ')}]` : String(list)

/** Several results in a row, such as 0, 1, 2, 3. */
const describeAll = (results: unknown[]) => results.map(String).join(', ')

const pads: Check['context'] = [
  {
    label: 'the pads',
    text: [
      'pad 0: red circle',
      'pad 1: blue triangle',
      'pad 2: yellow diamond',
      'pad 3: purple star',
    ].join('\n'),
  },
]

/**
 * When each pad of `sequence` is lit during a playback at `speed`, one mark
 * per quarter of a turn, under the seconds at which each turn starts.
 */
function timeline(sequence: Sequence, speed: number): string {
  const seconds = [...sequence, null].map((_, turn) =>
    String(turn / speed).padEnd(4),
  )
  const marks = sequence.map((pad) => `${pad}${pad}${pad}.`)
  return [
    `seconds  ${seconds.join('').trimEnd()}`,
    `lit pad  ${marks.join('')}`,
  ].join('\n')
}

const playback = [2, 0, 0, 3]

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'padForKey',
    file: 'step01-padForKey.ts',
    goal: 'Make the keys 1 to 4 and the arrow keys press the pads.',
    hint: "Write one if for each pad. || means “or”, so key === '1' || key === 'ArrowUp' is true for either key. After the four ifs, return null for every other key.",
    tryIt:
      'Press the keys 1 to 4, or the arrow keys: each one lights up its pad. Then press Start, watch the pad and press it back. The round doesn’t end yet: that comes next.',
    checks: ({ padForKey }) => {
      const keys = (list: string[], expected: string) =>
        check(
          `padForKey(key) for the keys ${list.map((key) => `'${key}'`).join(', ')}`,
          () => list.map((key) => padForKey(key)),
          expected,
          describeAll,
          [
            {
              label: 'the keys of the pads',
              text: [
                'pad 0: 1 or ↑   pad 1: 2 or →',
                'pad 2: 3 or ←   pad 3: 4 or ↓',
              ].join('\n'),
            },
          ],
        )
      return [
        keys(['1', '2', '3', '4'], '0, 1, 2, 3'),
        keys(['ArrowUp', 'ArrowRight', 'ArrowLeft', 'ArrowDown'], '0, 1, 2, 3'),
        keys(['5', '0', 'a', 'Enter'], 'null, null, null, null'),
      ]
    },
  },
  {
    name: 'isRoundComplete',
    file: 'step02-isRoundComplete.ts',
    goal: 'Find out whether as many pads were pressed as the sequence has.',
    hint: 'Every list has a length: sequence.length is how many pads the game showed. Compare it with presses.length using ===, and return what that gives.',
    tryIt:
      'Press Start and press the pad back: the next round starts, one pad longer, and Score goes up. For now every pad is the red circle, and any pad you press counts.',
    checks: ({ isRoundComplete }) =>
      (
        [
          [[2, 0, 3], [2, 0], false],
          [[2, 0, 3], [2, 0, 3], true],
          [[1], [1], true],
          [[1], [], false],
        ] as const
      ).map(([sequence, presses, expected]) =>
        check(
          `isRoundComplete(${describeList(sequence)}, ${describeList(presses)})`,
          () => isRoundComplete([...sequence], [...presses]),
          String(expected),
        ),
      ),
  },
  {
    name: 'extendSequence',
    file: 'step03-extendSequence.ts',
    goal: 'Add one random pad to the end of the sequence.',
    hint: 'Call random() once, multiply what it gives by 4 and round that down with Math.floor. Use the number you get in place of the 0.',
    tryIt:
      'Press New game: each round adds a random pad now. The game only lights up the newest one, so remember the ones before it! Any pad you press still counts.',
    checks: ({ extendSequence }) => {
      const extend = (sequence: Sequence, random: number, expected: Sequence) =>
        check(
          `extendSequence(${describeList(sequence)}, () => ${random})`,
          () => extendSequence([...sequence], () => random),
          describeList(expected),
          describeList,
          pads,
        )
      return [
        extend([], 0, [0]),
        extend([2, 0], 0.5, [2, 0, 2]),
        extend([2, 0], 0.99, [2, 0, 3]),
        extend([1, 1, 1], 0.3, [1, 1, 1, 1]),
        check(
          'sequence after extendSequence(sequence, () => 0.5), where sequence is [2, 0]',
          () => {
            const sequence = [2, 0]
            extendSequence(sequence, () => 0.5)
            return sequence
          },
          '[2, 0]',
          describeList,
        ),
      ]
    },
  },
  {
    name: 'isCorrectSoFar',
    file: 'step04-isCorrectSoFar.ts',
    goal: 'Find out whether every press so far is the right pad.',
    hint: 'for (let i = 0; i < presses.length; i++) goes through every press. presses[i] !== sequence[i] is true when press number i is wrong.',
    tryIt:
      'Press a wrong pad: the game is over, and a ring marks the pad that was due. How far can you get while only the newest pad lights up?',
    checks: ({ isCorrectSoFar }) =>
      (
        [
          [[], true, 'nothing pressed yet'],
          [[2, 0], true, 'both right'],
          [[2, 1], false, 'the second press is wrong'],
          [[1, 0], false, 'the first press is wrong'],
          [[2, 0, 3], true, 'all right'],
        ] as const
      ).map(([presses, expected, where]) =>
        check(
          `isCorrectSoFar([2, 0, 3], ${describeList(presses)}): ${where}`,
          () => isCorrectSoFar([2, 0, 3], [...presses]),
          String(expected),
        ),
      ),
  },
  {
    name: 'litPadAt',
    file: 'step05-litPadAt.ts',
    goal: 'Find which pad is lit at a moment of the playback.',
    hint: 'Follow the numbered plan in the file, one line for each point. A place of sequence.length or more is past the end, because the last pad is at sequence.length - 1.',
    tryIt:
      'Press New game: now the game plays the whole sequence, one pad after the other. The same pad twice in a row blinks twice.',
    checks: ({ litPadAt }) => {
      const at = (
        seconds: number,
        speed: number,
        expected: number | null,
        where = '',
      ) =>
        check(
          `litPadAt(${describeList(playback)}, ${seconds}, ${speed})${where}`,
          () => litPadAt([...playback], seconds, speed),
          String(expected),
          String,
          [
            {
              label: `the playback at ${speed} ${speed === 1 ? 'pad' : 'pads'} a second (. means none)`,
              text: timeline(playback, speed),
            },
          ],
        )
      return [
        at(0, 1, 2, ', at the start'),
        at(1.5, 1, 0),
        at(1.8, 1, null, ', between the two 0s'),
        at(4.2, 1, null, ', after the end'),
        at(1.6, 2, 3, ', twice as fast'),
      ]
    },
  },
  {
    name: 'speedFor',
    file: 'step06-speedFor.ts',
    goal: 'Make each round play a little faster, up to 4 pads a second.',
    hint: 'Start from 2 and add 0.25 for each round after the first: (round - 1) * 0.25. Math.min(a, b) gives the smaller of two numbers, so Math.min(speed, 4) is never more than 4.',
    tryIt: 'Play on to round 4 or 5: the pads light up a little faster each round.',
    checks: ({ speedFor }) =>
      [
        [1, 2],
        [2, 2.25],
        [5, 3],
        [9, 4],
        [20, 4],
      ].map(([round, speed]) =>
        check(`speedFor(${round})`, () => speedFor(round), String(speed)),
      ),
  },
  {
    name: 'bestAfter',
    file: 'step07-bestAfter.ts',
    goal: 'Keep the higher score as the best.',
    hint: 'Math.max(a, b) gives the higher of two numbers. An if that compares the two works too.',
    tryIt:
      'Finish a game: Best shows your score, and the game remembers it, even after a reload. Beat it to get a New best badge.',
    checks: ({ bestAfter }) =>
      [
        [0, 4, 4],
        [7, 4, 7],
        [7, 9, 9],
        [5, 5, 5],
      ].map(([best, score, expected]) =>
        check(
          `bestAfter(${best}, ${score})`,
          () => bestAfter(best, score),
          String(expected),
        ),
      ),
  },
]
