import { cardsFrom, describeCards } from '../../src/games/memory/testCards.ts'
import type { Card, Cards, Move } from '../../src/games/memory/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/memory/game.ts')

/** A check that can show the cards it's about. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  cards?: Cards,
): Check {
  return baseCheck(
    call,
    run,
    expected,
    describe,
    cards && [{ label: 'cards', text: describeCards(cards) }],
  )
}

const describeList = (list: readonly unknown[]) => `[${list.join(', ')}]`

const describeCard = ({ picture, status }: Card) =>
  `{ picture: ${picture}, status: '${status}' }`

/** Gives the numbers in `values` one after the other, for a random() that can be checked. */
const sequence = (...values: number[]) => {
  let next = 0
  return () => values[next++ % values.length]
}

const none = cardsFrom('0 down, 1 down, 0 down, 1 down')
const oneUp = cardsFrom('0 up, 1 down, 0 down, 1 down')
const pairUp = cardsFrom('0 up, 1 down, 0 up, 1 down')
const twoDifferentUp = cardsFrom('0 up, 1 up, 0 down, 1 down')
const foundAndOneUp = cardsFrom('0 found, 1 up, 0 found, 1 down')
const lastPairUp = cardsFrom('0 found, 1 up, 0 found, 1 up')
const allFound = cardsFrom('0 found, 1 found, 0 found, 1 found')
const laterTurn = cardsFrom('2 down, 0 found, 1 up, 0 found, 2 up, 1 down')

const table = [
  ' 0   1   2   3',
  ' 4   5   6   7',
  ' 8   9  10  11',
  '12  13  14  15',
].join('\n')

const describeMove = ({ col, row }: Move) => `{ col: ${col}, row: ${row} }`

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'canFlip',
    file: 'step01-canFlip.ts',
    goal: 'Let a card be turned over when it is face down and fewer than two cards are up.',
    hint: "cards[index].status is the status of the clicked card. To count the cards that are 'up', loop over them, or use cards.filter(…).length. Put the two conditions together with &&.",
    tryIt:
      'Click a card, then another: they turn over, wait a moment and turn back. Every card shows the same picture. You’ll fix that next.',
    checks: ({ canFlip }) => {
      const flip = (
        cards: Cards,
        index: number,
        where: string,
        expected: boolean,
      ) =>
        check(
          `canFlip(cards, ${index}), where ${where}`,
          () => canFlip(cards, index),
          String(expected),
          String,
          cards,
        )
      return [
        flip(none, 0, 'all cards are down', true),
        flip(oneUp, 0, 'card 0 is already up', false),
        flip(twoDifferentUp, 2, 'two cards are up', false),
        flip(foundAndOneUp, 3, 'a pair is found and one card is up', true),
        flip(foundAndOneUp, 0, 'card 0 is found', false),
      ]
    },
  },
  {
    name: 'makePairs',
    file: 'step02-makePairs.ts',
    goal: 'Make a list with every picture in it twice.',
    hint: 'Loop over the pictures instead of the cards, and push each one twice: pictures.push(picture, picture). Or keep the loop over the cards and work out the picture of each with Math.floor(card / 2).',
    tryIt:
      'Turn over some cards: every picture is there twice, and the two cards of a pair lie side by side.',
    checks: ({ makePairs }) => [
      check('makePairs(1)', () => makePairs(1), '[0, 0]', describeList),
      check(
        'makePairs(3)',
        () => makePairs(3),
        '[0, 0, 1, 1, 2, 2]',
        describeList,
      ),
      check('makePairs(0)', () => makePairs(0), '[]', describeList),
      check(
        'makePairs(8)',
        () => makePairs(8),
        '[0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]',
        describeList,
      ),
    ],
  },
  {
    name: 'isMatch',
    file: 'step03-isMatch.ts',
    goal: 'Find out whether two cards are a pair.',
    hint: 'first.picture is the picture of the first card. Compare it with === and return the result.',
    tryIt:
      'Turn over the two cards of a pair: they rise a little, and the line under the board says it’s a pair. Then they still turn back. You’ll fix that next.',
    checks: ({ isMatch }) => {
      const match = (first: Card, second: Card, expected: boolean) =>
        check(
          `isMatch(${describeCard(first)}, ${describeCard(second)})`,
          () => isMatch(first, second),
          String(expected),
        )
      return [
        match({ picture: 3, status: 'up' }, { picture: 3, status: 'up' }, true),
        match(
          { picture: 3, status: 'up' },
          { picture: 5, status: 'up' },
          false,
        ),
        match({ picture: 0, status: 'up' }, { picture: 0, status: 'up' }, true),
      ]
    },
  },
  {
    name: 'endTurn',
    file: 'step04-endTurn.ts',
    goal: "Keep a pair face up as 'found', and turn two different cards face down.",
    hint: "After the filter, faceUp[0] and faceUp[1] are the two cards to give to isMatch. To pick one of two values, write condition ? 'found' : 'down'. It gives 'found' when the condition is true, and 'down' when it isn't.",
    tryIt:
      'Find a pair: now it stays face up. Find them all! It’s easy while they lie side by side.',
    checks: ({ endTurn }) => {
      const end = (cards: Cards, where: string, expected: Cards) =>
        check(
          `endTurn(cards), where ${where}`,
          () => endTurn(cards),
          describeCards(expected),
          describeCards,
          cards,
        )
      return [
        end(
          pairUp,
          'the two cards that are up are a pair',
          cardsFrom('0 found, 1 down, 0 found, 1 down'),
        ),
        end(twoDifferentUp, 'the two cards that are up are not a pair', none),
        end(
          laterTurn,
          'a pair is found already',
          cardsFrom('2 down, 0 found, 1 down, 0 found, 2 down, 1 down'),
        ),
        end(lastPairUp, 'the last pair is up', allFound),
        check(
          'cards after endTurn(cards)',
          () => {
            const cards = cardsFrom('0 up, 1 down, 0 up, 1 down')
            endTurn(cards)
            return cards
          },
          describeCards(pairUp),
          describeCards,
        ),
      ]
    },
  },
  {
    name: 'shuffle',
    file: 'step05-shuffle.ts',
    goal: 'Mix up a list of numbers.',
    hint: 'Count down with for (let i = result.length - 1; i > 0; i--). To swap two numbers, keep one in a variable first: const kept = result[i], then result[i] = result[j] and result[j] = kept.',
    tryIt:
      'The pairs are mixed up: now you need a good memory! Press New game for another deal.',
    checks: ({ shuffle }) => [
      check(
        'shuffle([1, 2, 3, 4], () => 0)',
        () => shuffle([1, 2, 3, 4], () => 0),
        '[2, 3, 4, 1]',
        describeList,
      ),
      check(
        'shuffle([1, 2, 3, 4], () => 0.5)',
        () => shuffle([1, 2, 3, 4], () => 0.5),
        '[1, 4, 2, 3]',
        describeList,
      ),
      check(
        'shuffle([1, 2, 3, 4, 5, 6], random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7',
        () => shuffle([1, 2, 3, 4, 5, 6], sequence(0.9, 0.1, 0.6, 0.3, 0.7)),
        '[4, 2, 5, 3, 1, 6]',
        describeList,
      ),
      check(
        'list after shuffle(list, () => 0)',
        () => {
          const list = [1, 2, 3, 4]
          shuffle(list, () => 0)
          return list
        },
        '[1, 2, 3, 4]',
        describeList,
      ),
    ],
  },
  {
    name: 'pairsFound',
    file: 'step06-pairsFound.ts',
    goal: 'Count the pairs that have been found.',
    hint: "cards.filter(…).length counts the cards for which your test is true. Test for card.status === 'found', then divide by 2.",
    tryIt: 'The Pairs number at the top counts up each time you find a pair.',
    checks: ({ pairsFound }) => {
      const count = (cards: Cards, where: string, expected: number) =>
        check(
          `pairsFound(cards), where ${where}`,
          () => pairsFound(cards),
          String(expected),
          String,
          cards,
        )
      return [
        count(none, 'all cards are down', 0),
        count(foundAndOneUp, 'a pair is found and one card is up', 1),
        count(lastPairUp, 'a pair is found and the last pair is up', 1),
        count(allFound, 'all cards are found', 2),
      ]
    },
  },
  {
    name: 'turnsTaken',
    file: 'step07-turnsTaken.ts',
    goal: 'Work out how many turns two flips at a time make.',
    hint: 'Divide by 2, then round down with Math.floor, so half a turn doesn’t count.',
    tryIt:
      'The Turns number counts your turns: it goes up each time you turn over the second card.',
    checks: ({ turnsTaken }) =>
      [
        [0, 0],
        [2, 1],
        [7, 3],
        [36, 18],
      ].map(([flips, turns]) =>
        check(`turnsTaken(${flips})`, () => turnsTaken(flips), String(turns)),
      ),
  },
  {
    name: 'isWon',
    file: 'step08-isWon.ts',
    goal: 'Find out whether every pair has been found.',
    hint: 'cards.every(…) is true when your test is true for every card. Or compare your pairsFound(cards) with the number of pairs: cards.length / 2.',
    tryIt:
      'Find every pair: the game is over and tells you how many turns you took. Try to beat that!',
    checks: ({ isWon }) => {
      const won = (cards: Cards, where: string, expected: boolean) =>
        check(
          `isWon(cards), where ${where}`,
          () => isWon(cards),
          String(expected),
          String,
          cards,
        )
      return [
        won(allFound, 'all cards are found', true),
        won(foundAndOneUp, 'a card is still down', false),
        won(lastPairUp, 'the last pair is up, but not found yet', false),
      ]
    },
  },
  {
    name: 'bestAfter',
    file: 'step09-bestAfter.ts',
    goal: 'Keep the fewest turns as the best score.',
    hint: 'Check for null first, with best === null. Math.min(a, b) gives the smaller of two numbers. Watch out: Math.min(null, 20) is 0, because null counts as 0 there.',
    tryIt:
      'Win a game: Best shows your turns, and the game remembers them, even after a reload. Each size has its own best.',
    checks: ({ bestAfter }) =>
      (
        [
          [null, 20, 20],
          [15, 20, 15],
          [15, 12, 12],
          [15, 15, 15],
        ] as const
      ).map(([best, turns, expected]) =>
        check(
          `bestAfter(${best}, ${turns})`,
          () => bestAfter(best, turns),
          String(expected),
        ),
      ),
  },
  {
    name: 'moveCursor',
    file: 'step10-moveCursor.ts',
    goal: 'Move the keyboard cursor one card, but never off the table.',
    hint: '% gives what is left over after a division: 6 % 4 is 2, so card 6 is in column 2, and Math.floor(6 / 4) is 1, so it is in row 1. Check the four edges with ||, which is true when any one of them is true.',
    tryIt:
      'Press Tab to get to the cards, then play with the arrow keys and Enter. No mouse needed.',
    checks: ({ moveCursor }) => {
      const move = (index: number, by: Move, expected: number) =>
        baseCheck(
          `moveCursor(${index}, ${describeMove(by)}, 4)`,
          () => moveCursor(index, by, 4),
          String(expected),
          String,
          [{ label: 'the cards on a table of 4 × 4', text: table }],
        )
      return [
        move(5, { col: 1, row: 0 }, 6),
        move(5, { col: 0, row: 1 }, 9),
        move(5, { col: -1, row: 0 }, 4),
        move(3, { col: 1, row: 0 }, 3),
        move(12, { col: 0, row: 1 }, 12),
      ]
    },
  },
]
