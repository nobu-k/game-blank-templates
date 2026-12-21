import {
  cardsFrom,
  describeCards,
  sortCards,
} from '../../src/games/twentyone/testCards.ts'
import type { Card, Outcome } from '../../src/games/twentyone/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/twentyone/game.ts')

/** A check about one hand, named in the call. Each call gets its own cards. */
function handCheck<T>(
  name: string,
  hand: string,
  run: (cards: Card[]) => T,
  expected: string,
  describe: (result: T) => string = String,
): Check {
  return baseCheck(
    `${name}(cards) with ${hand}`,
    () => run(cardsFrom(hand)),
    expected,
    describe,
  )
}

/** Strings in quotes, so that '10' and 10 look different. */
const describeText = (text: unknown) =>
  typeof text === 'string' ? `'${text}'` : String(text)

/** Gives the numbers in `values` one after the other, for a random() that can be checked. */
const sequence = (...values: number[]) => {
  let next = 0
  return () => values[next++ % values.length]
}

/** The cards of a list in deck order, as text: their order doesn't matter. */
const describeSorted = (cards: Card[]) => describeCards(sortCards(cards))

const card = (rank: number, suit: Card['suit']) => ({ rank, suit })
const describeCard = ({ rank, suit }: Card) => `{ rank: ${rank}, suit: '${suit}' }`

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'newDeck',
    file: 'step01-newDeck.ts',
    goal: 'Put all 52 cards in the deck.',
    hint: 'Inside the loop over the suits, write a second loop: for (let rank = 1; rank <= 13; rank++) { … }, and push { rank, suit } in it. { rank, suit } is short for { rank: rank, suit: suit }.',
    tryIt:
      'Press Deal, then Hit a few times: the cards come from a full deck now, always in the same order. The aces say 1: you’ll fix that next.',
    checks: ({ newDeck }) => [
      baseCheck('newDeck().length', () => newDeck().length, '52'),
      baseCheck(
        'the hearts in newDeck(), by rank',
        () => newDeck().filter((each) => each?.suit === 'hearts'),
        'A♥ 2♥ 3♥ 4♥ 5♥ 6♥ 7♥ 8♥ 9♥ 10♥ J♥ Q♥ K♥',
        describeSorted,
      ),
      baseCheck(
        'the queens in newDeck()',
        () => newDeck().filter((each) => each?.rank === 12),
        'Q♠ Q♥ Q♦ Q♣',
        describeSorted,
      ),
      baseCheck(
        'how many different cards newDeck() has',
        () =>
          new Set(newDeck().map((each) => `${each?.rank} ${each?.suit}`)).size,
        '52',
      ),
    ],
  },
  {
    name: 'cardLabel',
    file: 'step02-cardLabel.ts',
    goal: 'Show A, J, Q and K on the cards.',
    hint: "Check the rank with if (card.rank === 1) return 'A', and the same for 11, 12 and 13. After those, return String(card.rank) for the number cards.",
    tryIt:
      'Deal: the ace says A now. Hit until you get a jack, a queen and a king. Every round deals the same cards: you’ll shuffle them next.',
    checks: ({ cardLabel }) =>
      (
        [
          [card(1, 'spades'), 'A'],
          [card(10, 'diamonds'), '10'],
          [card(11, 'clubs'), 'J'],
          [card(12, 'hearts'), 'Q'],
          [card(13, 'spades'), 'K'],
        ] as const
      ).map(([each, label]) =>
        baseCheck(
          `cardLabel(${describeCard(each)})`,
          () => cardLabel(each),
          describeText(label),
          describeText,
        ),
      ),
  },
  {
    name: 'shuffle',
    file: 'step03-shuffle.ts',
    goal: 'Mix up the deck before each round.',
    hint: 'Count down with for (let i = result.length - 1; i > 0; i--). To swap two cards, keep one in a variable first: const kept = result[i], then result[i] = result[j] and result[j] = kept.',
    tryIt:
      'Deal a few rounds: the cards are different every time. Look at the totals beside the hands: a king counts 13! You’ll fix that next.',
    checks: ({ shuffle }) => {
      const four = 'A♠ 2♠ 3♠ 4♠'
      const six = 'A♠ 2♠ 3♠ 4♠ 5♠ 6♠'
      const context = (cards: string) => [{ label: 'cards', text: cards }]
      return [
        baseCheck(
          'shuffle(cards, () => 0)',
          () => shuffle(cardsFrom(four), () => 0),
          '2♠ 3♠ 4♠ A♠',
          describeCards,
          context(four),
        ),
        baseCheck(
          'shuffle(cards, () => 0.5)',
          () => shuffle(cardsFrom(four), () => 0.5),
          'A♠ 4♠ 2♠ 3♠',
          describeCards,
          context(four),
        ),
        baseCheck(
          'shuffle(cards, random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7',
          () => shuffle(cardsFrom(six), sequence(0.9, 0.1, 0.6, 0.3, 0.7)),
          '4♠ 2♠ 5♠ 3♠ A♠ 6♠',
          describeCards,
          context(six),
        ),
        baseCheck(
          'cards after shuffle(cards, () => 0)',
          () => {
            const cards = cardsFrom(four)
            shuffle(cards, () => 0)
            return cards
          },
          four,
          describeCards,
        ),
      ]
    },
  },
  {
    name: 'cardValue',
    file: 'step04-cardValue.ts',
    goal: 'Count a jack, a queen or a king as 10.',
    hint: 'Math.min(a, b) gives the smaller of two numbers, so Math.min(card.rank, 10) is the rank, but never more than 10. An if works too.',
    tryIt:
      'Deal a few rounds and look at the totals: J, Q and K count 10 now. An ace still counts 1: you’ll fix that next.',
    checks: ({ cardValue }) =>
      (
        [
          [card(1, 'clubs'), 1],
          [card(7, 'hearts'), 7],
          [card(10, 'diamonds'), 10],
          [card(11, 'spades'), 10],
          [card(13, 'hearts'), 10],
        ] as const
      ).map(([each, value]) =>
        baseCheck(
          `cardValue(${describeCard(each)})`,
          () => cardValue(each),
          String(value),
        ),
      ),
  },
  {
    name: 'handValue',
    file: 'step05-handValue.ts',
    goal: 'Let one ace count 11 when that doesn’t take the hand over 21.',
    hint: 'cards.some((card) => card.rank === 1) is true if any of the cards is an ace. Or set a variable to true inside the loop when you come across one.',
    tryIt:
      'Deal until you get an ace: with a 7 it makes 18. Hit, and when 11 would take you over 21, the ace counts 1 again.',
    checks: ({ handValue }) =>
      (
        [
          ['K♠ 7♥', 17],
          ['A♠ 6♥', 17],
          ['A♠ 6♥ 9♦', 16],
          ['A♠ A♥ 9♦', 21],
          ['A♠ A♥ A♦ A♣', 14],
        ] as const
      ).map(([hand, total]) =>
        handCheck('handValue', hand, handValue, String(total)),
      ),
  },
  {
    name: 'isBust',
    file: 'step06-isBust.ts',
    goal: 'Find out whether a hand is over 21.',
    hint: 'A comparison such as a > b is already true or false, so you can return it as it is, without an if.',
    tryIt:
      'Hit until you go over 21: your hand says Bust, and the round ends at once. Every round still ends in a push: who wins comes in step 9.',
    checks: ({ isBust }) =>
      (
        [
          ['K♠ Q♥ 2♦', true],
          ['K♠ Q♥ A♦', false],
          ['10♣ 9♦', false],
          ['A♠ A♥ K♦ Q♣', true],
        ] as const
      ).map(([hand, bust]) => handCheck('isBust', hand, isBust, String(bust))),
  },
  {
    name: 'isNatural',
    file: 'step07-isNatural.ts',
    goal: 'Spot twenty-one in the first two cards.',
    hint: 'cards.length is the number of cards. Put the two conditions together with &&, which is true only when both are.',
    tryIt:
      'Deal until you or the dealer get an ace with a 10, J, Q or K: the round ends at once, and the hand says Twenty-one. It can take a few rounds!',
    checks: ({ isNatural }) =>
      (
        [
          ['A♠ K♥', true],
          ['Q♦ A♣', true],
          ['7♠ 7♥ 7♦', false],
          ['K♠ Q♥', false],
        ] as const
      ).map(([hand, natural]) =>
        handCheck('isNatural', hand, isNatural, String(natural)),
      ),
  },
  {
    name: 'dealerShouldHit',
    file: 'step08-dealerShouldHit.ts',
    goal: 'Make the dealer draw while under 17.',
    hint: 'One comparison with handValue(cards) is enough. Is 17 itself under 17?',
    tryIt:
      'Stand: the dealer turns over the hidden card, then draws one card at a time until reaching 17 or more. Sometimes that’s one card too many!',
    checks: ({ dealerShouldHit }) =>
      (
        [
          ['10♠ 6♥', true],
          ['10♠ 7♥', false],
          ['A♠ 6♥', false],
          ['5♣ 2♦', true],
        ] as const
      ).map(([hand, draws]) =>
        handCheck('dealerShouldHit', hand, dealerShouldHit, String(draws)),
      ),
  },
  {
    name: 'outcome',
    file: 'step09-outcome.ts',
    goal: 'Decide who won the round.',
    hint: 'Write the checks as ifs, one after the other, each with its own return. For the last one, put handValue(player) and handValue(dealer) in two variables and compare those.',
    tryIt:
      'Play a few rounds: the table says who won each one. Your chips don’t change yet: that’s the last step.',
    checks: ({ outcome }) =>
      (
        [
          ['K♠ 7♥', '10♣ 9♦', 'lose'],
          ['10♠ 8♥', 'K♣ 6♦ 9♥', 'win'],
          ['K♠ Q♥ 5♦', '10♣ 6♦ 9♥', 'lose'],
          ['A♠ K♥', '10♣ 7♦', 'natural'],
          ['A♠ K♥', 'A♦ Q♣', 'push'],
        ] as const
      ).map(([player, dealer, result]) =>
        baseCheck(
          `outcome(player, dealer) with you ${player}, dealer ${dealer}`,
          () => outcome(cardsFrom(player), cardsFrom(dealer)),
          describeText(result),
          describeText,
        ),
      ),
  },
  {
    name: 'payout',
    file: 'step10-payout.ts',
    goal: 'Win and lose chips.',
    hint: 'One if for each result, each with its own return. For a natural, return Math.floor(bet * 3 / 2).',
    tryIt:
      'Your chips go up and down now, and a natural pays 3 to 2. Run out of chips and the game is over. Best remembers the most chips you ever had.',
    checks: ({ payout }) =>
      (
        [
          [10, 'win', 10],
          [10, 'lose', -10],
          [10, 'push', 0],
          [10, 'natural', 15],
          [5, 'natural', 7],
        ] as const satisfies readonly (readonly [number, Outcome, number])[]
      ).map(([bet, result, chips]) =>
        baseCheck(
          `payout(${bet}, '${result}')`,
          () => payout(bet, result),
          String(chips),
        ),
      ),
  },
]
