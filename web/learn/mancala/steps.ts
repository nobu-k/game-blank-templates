import {
  PIT_NUMBERS,
  boardFrom,
  drawBoard,
  moveKind,
  pitsWithStones,
  playOut,
} from '../../src/games/mancala/testBoards.ts'
import type { Board, Player, Sowing } from '../../src/games/mancala/types.ts'
import { check } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/mancala/game.ts')

/** A copy, so that a step that changes its arguments can't spoil other checks. */
const copy = (board: Board) => [...board]

const numbers = [{ label: 'pit numbers', text: PIT_NUMBERS }]

/** The board a check is about, with one pit or store marked. */
const showBoard = (board: Board, marked?: number, label = 'board') => [
  {
    label:
      marked === undefined ? label : `${label} (pit ${marked} is marked [ ])`,
    text: drawBoard(board, marked),
  },
]

/** A list of pits, in order, since the order doesn't matter. */
const describePits = (pits: readonly number[]) =>
  Array.isArray(pits)
    ? `[${[...pits].sort((a, b) => a - b).join(', ')}]`
    : String(pits)

const describeBoard = (board: Board) => drawBoard(board)

const describeSowing = (result: Sowing) =>
  result && typeof result === 'object'
    ? `${drawBoard(result.board, result.last)}\nlast: ${result.last}`
    : String(result)

const describePlayer = (player: Player | null) =>
  typeof player === 'string' ? `'${player}'` : String(player)

/** What kind of pit the computer picked, since more than one may be right. */
const describeChoice =
  (board: Board, player: Player) => (pit: number | undefined) => {
    if (pit === undefined || pit === null) return String(pit)
    if (typeof pit !== 'number') return `${String(pit)}, which is not a number`
    if (pitsWithStones(board, player).includes(pit)) {
      const kind = moveKind(board, pit, player)
      if (kind === 'again') return 'a pit that gives another turn'
      if (kind === 'capture') return 'a pit that captures'
      return 'a pit that does neither'
    }
    const own =
      player === 'green' ? pit >= 0 && pit <= 5 : pit >= 7 && pit <= 12
    return own
      ? `${pit}, which is empty`
      : `${String(pit)}, which is not one of ${player}'s pits`
  }

const start = boardFrom(`
       4   4   4   4   4   4
   0                           0
       4   4   4   4   4   4
`)

// Purple's pit 11 and green's pit 5 hold enough stones to go round a corner
// and past the other player's store.
const long = boardFrom(`
       1  10   0   2   3   1
   5                           6
       2   0   3   1   4   9
`)

// Pit 3 holds 13 stones: they go all the way round.
const lap = boardFrom(`
       2   1   0   3   1   2
   6                           7
       1   0   2  13   5   5
`)

const sown = boardFrom(`
       2   0   5   3   1   4
   6                          10
       1   0   1   4   2   0
`)

const greenEmpty = boardFrom(`
       3   0   2   5   1   0
  20                          17
       0   0   0   0   0   0
`)

const purpleEmpty = boardFrom(`
       0   0   0   0   0   0
  15                          21
       2   0   1   0   4   5
`)

const oneLeftEach = boardFrom(`
       0   0   1   0   0   0
  22                          24
       0   0   0   0   0   1
`)

const swept = boardFrom(`
       0   0   0   0   0   0
  23                          25
       0   0   0   0   0   0
`)

// Pit 0 captures, pit 2 lands in the store, and pit 4 does neither.
const choices = boardFrom(`
       2   5   4   1   3   2
  12                          11
       1   0   4   0   3   0
`)

// Pit 0 captures; pits 3 and 5 do neither.
const captureOnly = boardFrom(`
       3   6   2   4   1   2
  10                          11
       1   0   0   5   0   3
`)

// For purple: pit 7 captures, pit 10 lands in the store, pit 11 neither.
const purpleChoices = boardFrom(`
       0   5   3   0   0   2
   9                          11
       3   2   4   6   1   2
`)

const neither = boardFrom(`
       3   2   4   1   3   2
  10                          12
       0   0   0   2   4   5
`)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'pitsOf',
    file: 'step01-pitsOf.ts',
    goal: 'List the numbers of a player’s six pits.',
    hint: 'Start at the first pit: 0 for green, 7 for purple. A for loop can push it and the five after it onto a list.',
    tryIt:
      'Point at a pit in the bottom row: it lights up, and a click picks up its stones. On a phone, tap a pit, then tap it again. The stones don’t go round yet: they all drop into the store on the right, even the computer’s.',
    checks: ({ pitsOf }) => [
      check(
        "pitsOf('green')",
        () => pitsOf('green'),
        '[0, 1, 2, 3, 4, 5]',
        describePits,
        numbers,
      ),
      check(
        "pitsOf('purple')",
        () => pitsOf('purple'),
        '[7, 8, 9, 10, 11, 12]',
        describePits,
        numbers,
      ),
    ],
  },
  {
    name: 'storeOf',
    file: 'step02-storeOf.ts',
    goal: 'Find the number of a player’s store.',
    hint: "player === 'green' is true for green and false for purple. An if, or the ? : operator, picks one of two numbers.",
    tryIt:
      'Each store now has its owner’s color and symbol. The computer’s stones go into its own store on the left, and the numbers at the top count each player’s store.',
    checks: ({ storeOf }) => [
      check("storeOf('green')", () => storeOf('green'), '6', String, numbers),
      check(
        "storeOf('purple')",
        () => storeOf('purple'),
        '13',
        String,
        numbers,
      ),
    ],
  },
  {
    name: 'nextPit',
    file: 'step03-nextPit.ts',
    goal: 'Find where the next stone goes, going round the board.',
    hint: "Start with let next = pit + 1. The other player is player === 'green' ? 'purple' : 'green', and storeOf gives you their store. Then turn 14 into 0.",
    tryIt:
      'Point at a pit: rings show where its stones will go, one pit for each stone, and the last ring has your color. Big pits go round the corner, and past the other store. Sowing still drops every stone in your store, though.',
    checks: ({ nextPit }) => {
      const next = (pit: number, player: Player, expected: number) =>
        check(
          `nextPit(${pit}, '${player}')`,
          () => nextPit(pit, player),
          String(expected),
          String,
          numbers,
        )
      return [
        next(3, 'green', 4),
        next(5, 'green', 6),
        next(5, 'purple', 7),
        next(13, 'purple', 0),
        next(12, 'green', 0),
      ]
    },
  },
  {
    name: 'sow',
    file: 'step04-sow.ts',
    goal: 'Drop the stones of a pit one at a time into the pits after it.',
    hint: 'let last = pit, and a for loop that runs once for every stone. Inside it, last = nextPit(last, player), and add 1 to next[last].',
    tryIt:
      'Pick a pit: its stones go round one at a time, and the hand shows how many are left. But then it’s always the other player’s turn, even when your last stone lands in your store.',
    checks: ({ sow }) => {
      const sowFrom = (board: Board, pit: number, player: Player) =>
        check(
          `sow(board, ${pit}, '${player}')`,
          () => sow(copy(board), pit, player),
          describeSowing(playOut(board, pit, player)),
          describeSowing,
          showBoard(board, pit),
        )
      return [
        sowFrom(start, 2, 'green'),
        sowFrom(long, 11, 'purple'),
        sowFrom(long, 5, 'green'),
        sowFrom(lap, 3, 'green'),
        check(
          "board after sow(board, 2, 'green')",
          () => {
            const board = copy(start)
            sow(board, 2, 'green')
            return board
          },
          drawBoard(start),
          describeBoard,
          showBoard(start, 2),
        ),
      ]
    },
  },
  {
    name: 'isExtraTurn',
    file: 'step05-isExtraTurn.ts',
    goal: 'Tell whether the last stone landed in the player’s own store.',
    hint: 'Compare last with storeOf(player) using ===. That comparison is already true or false, so you can return it.',
    tryIt:
      'Point at a pit whose last stone lands in your store: the store lights up. Sow it, and you go again. At the start, the third pit from the left does that.',
    checks: ({ isExtraTurn }) => {
      const extra = (last: number, player: Player, expected: boolean) =>
        check(
          `isExtraTurn(${last}, '${player}')`,
          () => isExtraTurn(last, player),
          String(expected),
          String,
          numbers,
        )
      return [
        extra(6, 'green', true),
        extra(13, 'purple', true),
        extra(13, 'green', false),
        extra(6, 'purple', false),
        extra(5, 'green', false),
      ]
    },
  },
  {
    name: 'oppositePit',
    file: 'step06-oppositePit.ts',
    goal: 'Find the pit across the board.',
    hint: '0 + 12, 1 + 11 and 5 + 7 are all the same. So you can get the pit across by taking pit away from that number.',
    tryIt:
      'Point at a pit whose last stone lands in an empty pit of yours: the pit across lights up, because its stones could be yours. Sowing doesn’t take them yet. That’s the next step.',
    checks: ({ oppositePit }) =>
      (
        [
          [0, 12],
          [4, 8],
          [12, 0],
          [9, 3],
        ] as const
      ).map(([pit, expected]) =>
        check(
          `oppositePit(${pit})`,
          () => oppositePit(pit),
          String(expected),
          String,
          numbers,
        ),
      ),
  },
  {
    name: 'capture',
    file: 'step07-capture.ts',
    goal: 'Take the stones across when the last stone lands in an empty pit of your own.',
    hint: 'pitsOf(player).includes(last) tells you whether last is one of the player’s pits. Then copy the board with [...board] and change the copy.',
    tryIt:
      'Land your last stone in an empty pit on your side: it and the stones across go into your store. The computer captures too, when it happens to.',
    checks: ({ capture }) => {
      const after = (last: number, player: Player, expected: Board) =>
        check(
          `capture(board, ${last}, '${player}')`,
          () => capture(copy(sown), last, player),
          drawBoard(expected),
          describeBoard,
          showBoard(sown, last),
        )
      return [
        after(
          2,
          'green',
          boardFrom(`
               2   0   0   3   1   4
           6                          16
               1   0   0   4   2   0`),
        ),
        after(
          8,
          'purple',
          boardFrom(`
               2   0   5   3   0   4
           9                          10
               1   0   1   4   0   0`),
        ),
        after(3, 'green', sown),
        after(8, 'green', sown),
        check(
          "board after capture(board, 2, 'green')",
          () => {
            const board = copy(sown)
            capture(board, 2, 'green')
            return board
          },
          drawBoard(sown),
          describeBoard,
          showBoard(sown, 2),
        ),
      ]
    },
  },
  {
    name: 'isOver',
    file: 'step08-isOver.ts',
    goal: 'Tell whether all the pits on one side are empty.',
    hint: "pitsOf('green').every((pit) => board[pit] === 0) is true when all of green’s pits are empty. Do the same for purple, and join the two with ||.",
    tryIt:
      'Play until one side runs out of stones: the game ends. For now, the stones left in the pits stay there, and the game always calls it a draw.',
    checks: ({ isOver }) =>
      (
        [
          [start, false],
          [greenEmpty, true],
          [purpleEmpty, true],
          [oneLeftEach, false],
        ] as const
      ).map(([board, expected]) =>
        check(
          'isOver(board)',
          () => isOver(copy(board)),
          String(expected),
          String,
          showBoard(board),
        ),
      ),
  },
  {
    name: 'sweep',
    file: 'step09-sweep.ts',
    goal: 'Put the stones left in each player’s pits into their store.',
    hint: 'Copy the board. Then a loop over PLAYERS, and inside it a loop over pitsOf(player): add next[pit] to the store, and set next[pit] to 0.',
    tryIt:
      'When the game ends, the stones left on the board go into their owner’s store, and the numbers at the top count them. It’s still always a draw.',
    checks: ({ sweep }) => {
      const after = (board: Board, expected: Board) =>
        check(
          'sweep(board)',
          () => sweep(copy(board)),
          drawBoard(expected),
          describeBoard,
          showBoard(board),
        )
      return [
        after(
          greenEmpty,
          boardFrom(`
               0   0   0   0   0   0
          31                          17
               0   0   0   0   0   0`),
        ),
        after(
          purpleEmpty,
          boardFrom(`
               0   0   0   0   0   0
          15                          33
               0   0   0   0   0   0`),
        ),
        after(swept, swept),
        check(
          'board after sweep(board)',
          () => {
            const board = copy(greenEmpty)
            sweep(board)
            return board
          },
          drawBoard(greenEmpty),
          describeBoard,
          showBoard(greenEmpty),
        ),
      ]
    },
  },
  {
    name: 'winner',
    file: 'step10-winner.ts',
    goal: 'Find the player with the bigger store, or null for a draw.',
    hint: "board[storeOf('green')] is the number of stones in green’s store. Compare the two stores with === and >.",
    tryIt:
      'The game says who won when it ends. Can you beat the computer on Easy?',
    checks: ({ winner }) =>
      (
        [
          [swept, 'green'],
          [
            boardFrom(`
               0   0   0   0   0   0
          28                          20
               0   0   0   0   0   0`),
            'purple',
          ],
          [
            boardFrom(`
               0   0   0   0   0   0
          24                          24
               0   0   0   0   0   0`),
            null,
          ],
        ] as const
      ).map(([board, expected]) =>
        check(
          'winner(board)',
          () => winner(copy(board)),
          describePlayer(expected),
          describePlayer,
          showBoard(board),
        ),
      ),
  },
  {
    name: 'chooseMove',
    file: 'step11-chooseMove.ts',
    goal: 'Make the computer go for another turn first, and then for a capture.',
    hint: 'pits.filter((pit) => …) keeps the pits for which your test is true. For a capture: const { board: sown, last } = sow(board, pit, player), then compare capture(sown, last, player)[store] with sown[store].',
    tryIt:
      'On Medium, the computer takes every extra turn and every capture it can find now. Can you still beat it? Watch out for your empty pits across from its full ones.',
    checks: ({ chooseMove }) => {
      const choose = (
        board: Board,
        player: Player,
        random: number,
        expected: string,
      ) =>
        check(
          `chooseMove(board, '${player}', () => ${random})`,
          () => chooseMove(copy(board), player, () => random),
          expected,
          describeChoice(board, player),
          showBoard(board),
        )
      return [
        choose(choices, 'green', 0, 'a pit that gives another turn'),
        choose(choices, 'green', 0.99, 'a pit that gives another turn'),
        choose(captureOnly, 'green', 0.99, 'a pit that captures'),
        choose(purpleChoices, 'purple', 0, 'a pit that gives another turn'),
        choose(neither, 'green', 0.5, 'a pit that does neither'),
        choose(greenEmpty, 'green', 0.5, 'undefined'),
      ]
    },
  },
]
