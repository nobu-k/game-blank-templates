import {
  describeMoves,
  describePegs,
  drawPegs,
} from '../../src/games/towers/testPegs.ts'
import type { Move, Pegs } from '../../src/games/towers/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/towers/game.ts')

/** A check that can show a picture of the pegs it's about. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  pegs?: Pegs,
): Check {
  return baseCheck(
    call,
    run,
    expected,
    describe,
    pegs && [{ label: 'the pegs, from the side', text: drawPegs(pegs) }],
  )
}

/** New lists for each call, so a function that changes them spoils nothing. */
const copy = (pegs: readonly (readonly number[])[]) =>
  pegs.map((peg) => [...peg])

/** Text in quotes, as it is written in the code. */
const quote = (text: string) =>
  typeof text === 'string' ? `'${text}'` : String(text)

const move = (from: number, to: number): Move => ({ from, to })

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'startPegs',
    file: 'step01-startPegs.ts',
    goal: 'Stack all the discs on the left peg, the largest at the bottom.',
    hint: 'Make a list with const tower = [], and a for loop that counts down from size to 1 and puts each number on with tower.push(disc). Then return [tower, [], []].',
    tryIt:
      'The whole tower stands on the left peg. Pick 3 to 7 discs under the board. Now click the left peg: the wrong disc comes up! That’s next.',
    checks: ({ startPegs }) => [
      check(
        'startPegs(3)',
        () => startPegs(3),
        '[[3, 2, 1], [], []]',
        describePegs,
      ),
      check(
        'startPegs(5)',
        () => startPegs(5),
        '[[5, 4, 3, 2, 1], [], []]',
        describePegs,
      ),
      check('startPegs(1)', () => startPegs(1), '[[1], [], []]', describePegs),
    ],
  },
  {
    name: 'topDisc',
    file: 'step02-topDisc.ts',
    goal: 'Find the disc on top of a peg.',
    hint: 'peg.length is how many discs a peg has, and peg[peg.length - 1] is the last one. An if statement can deal with the empty peg first.',
    tryIt:
      'Click the left peg, or press 1: the top disc comes up. Click it again to put it down. It can’t go on another peg yet.',
    checks: ({ topDisc }) => [
      check('topDisc([3, 2, 1])', () => topDisc([3, 2, 1]), '1'),
      check('topDisc([5, 4])', () => topDisc([5, 4]), '4'),
      check('topDisc([2])', () => topDisc([2]), '2'),
      check('topDisc([])', () => topDisc([]), '0'),
    ],
  },
  {
    name: 'move',
    file: 'step03-move.ts',
    goal: 'Move the top disc of one peg onto another.',
    hint: 'pegs.map((peg, index) => …) makes new pegs, one by one. For the peg at index from, give back peg.slice(0, -1): a copy without the last disc. For the one at index to, give back [...peg, disc]: a copy with disc on top. Any other peg stays as it is.',
    tryIt:
      'Lift a disc and click another peg, or drag it there: it moves! Keys 1, 2 and 3 work too. But any disc can go anywhere, even on a smaller one. That’s next.',
    checks: ({ move }) => {
      const moveOn = (
        pegs: number[][],
        from: number,
        to: number,
        expected: string,
      ) =>
        check(
          `move(${describePegs(pegs)}, ${from}, ${to})`,
          () => move(copy(pegs), from, to),
          expected,
          describePegs,
          pegs,
        )
      const start = [[3, 2, 1], [], []]
      return [
        moveOn(start, 0, 2, '[[3, 2], [], [1]]'),
        moveOn([[3, 2], [], [1]], 0, 1, '[[3], [2], [1]]'),
        moveOn([[3], [2], [1]], 2, 1, '[[3], [2, 1], []]'),
        check(
          'pegs after move(pegs, 0, 2)',
          () => {
            const pegs = copy(start)
            move(pegs, 0, 2)
            return pegs
          },
          describePegs(start),
          describePegs,
          start,
        ),
      ]
    },
  },
  {
    name: 'canMove',
    file: 'step04-canMove.ts',
    goal: 'Decide whether a disc may go on a peg.',
    hint: 'Start with const disc = topDisc(pegs[from]) and const below = topDisc(pegs[to]). Then go down the list in the file with an if for each point.',
    tryIt:
      'Lift a disc: an arrow points at each peg it may go to, and a cross marks each peg it may not go to. Now get the whole tower onto the right peg.',
    checks: ({ canMove }) => {
      const can = (
        pegs: number[][],
        from: number,
        to: number,
        expected: boolean,
      ) =>
        check(
          `canMove(${describePegs(pegs)}, ${from}, ${to})`,
          () => canMove(copy(pegs), from, to),
          String(expected),
          String,
          pegs,
        )
      return [
        can([[3, 2, 1], [], []], 0, 2, true),
        can([[3, 2], [], [1]], 0, 2, false),
        can([[3, 2], [], [1]], 2, 0, true),
        can([[3, 2], [], [1]], 1, 0, false),
      ]
    },
  },
  {
    name: 'isSolved',
    file: 'step05-isSolved.ts',
    goal: 'Find out whether the whole tower is on the right peg.',
    hint: 'The right peg is pegs[2]. It holds every disc when its length is size. A comparison such as a === b is already true or false, so you can return it.',
    tryIt:
      'Get the whole tower onto the right peg: the game ends, and Best keeps your fewest moves for each number of discs.',
    checks: ({ isSolved }) => {
      const solved = (pegs: number[][], size: number, expected: boolean) =>
        check(
          `isSolved(${describePegs(pegs)}, ${size})`,
          () => isSolved(copy(pegs), size),
          String(expected),
          String,
          pegs,
        )
      return [
        solved([[3, 2, 1], [], []], 3, false),
        solved([[], [], [3, 2, 1]], 3, true),
        solved([[], [3, 2, 1], []], 3, false),
        solved([[3], [], [2, 1]], 3, false),
        solved([[], [], [4, 3, 2, 1]], 4, true),
      ]
    },
  },
  {
    name: 'fewestMoves',
    file: 'step06-fewestMoves.ts',
    goal: 'Work out the fewest moves that take a tower across.',
    hint: 'In JavaScript, 2 ** size is 2 multiplied by itself size times. Then take away 1.',
    tryIt:
      'Fewest at the top shows the real minimum now: 7 moves for 3 discs, and 127 for 7. Can you move 3 discs in 7?',
    checks: ({ fewestMoves }) =>
      [
        [1, 1],
        [2, 3],
        [3, 7],
        [7, 127],
      ].map(([size, moves]) =>
        check(`fewestMoves(${size})`, () => fewestMoves(size), String(moves)),
      ),
  },
  {
    name: 'spareOf',
    file: 'step07-spareOf.ts',
    goal: 'Find the third peg: the one that is neither from nor to.',
    hint: 'Loop over 0, 1 and 2, and return the peg that is neither from nor to. Or take a shortcut: 0 + 1 + 2 is 3.',
    tryIt:
      'Press Watch: the solver takes the two smallest discs over to the right peg, by way of the spare peg in the middle. Then it stops: that’s all it knows so far.',
    checks: ({ spareOf }) =>
      [
        [0, 2, 1],
        [0, 1, 2],
        [2, 0, 1],
        [1, 2, 0],
      ].map(([from, to, spare]) =>
        check(
          `spareOf(${from}, ${to})`,
          () => spareOf(from, to),
          String(spare),
        ),
      ),
  },
  {
    name: 'solve',
    file: 'step08-solve.ts',
    goal: 'List every move that takes a tower from one peg to another.',
    hint: 'The ... in [...before, { from, to }, ...after] puts the moves of a list into the new list, one by one. If you see “Maximum call stack size exceeded”, the function never stops calling itself: check point 1.',
    tryIt:
      'Press Watch and see your solver move the whole tower, in the fewest moves there can be. Try it with 7 discs: 127 moves!',
    checks: ({ solve }) => {
      const plan = (
        size: number,
        from: number,
        to: number,
        expected: Move[],
      ) => {
        const tower = Array.from({ length: size }, (_, index) => size - index)
        const pegs = [0, 1, 2].map((peg) => (peg === from ? tower : []))
        return check(
          `solve(${size}, ${from}, ${to})`,
          () => solve(size, from, to),
          describeMoves(expected),
          describeMoves,
          pegs,
        )
      }
      return [
        plan(1, 0, 2, [move(0, 2)]),
        plan(2, 0, 1, [move(0, 2), move(0, 1), move(2, 1)]),
        plan(3, 0, 2, [
          move(0, 2),
          move(0, 1),
          move(2, 1),
          move(0, 2),
          move(1, 0),
          move(1, 2),
          move(0, 2),
        ]),
        plan(2, 2, 0, [move(2, 1), move(2, 0), move(1, 0)]),
        plan(0, 0, 2, []),
      ]
    },
  },
  {
    name: 'rating',
    file: 'step09-rating.ts',
    goal: 'Rate a finished game.',
    hint: 'Start with const fewest = fewestMoves(size). Then a row of if statements, each with its own return, from the best rating down. The last line returns what’s left over.',
    tryIt:
      'Finish a game, or let Watch finish one: the panel rates it now. Perfect! takes the fewest moves there can be.',
    checks: ({ rating }) =>
      (
        [
          [7, 3, 'Perfect!'],
          [10, 3, 'Very good'],
          [14, 3, 'Good'],
          [15, 3, 'Solved'],
          [31, 5, 'Perfect!'],
        ] as const
      ).map(([moves, size, expected]) =>
        check(
          `rating(${moves}, ${size})`,
          () => rating(moves, size),
          quote(expected),
          quote,
        ),
      ),
  },
]
