/**
 * The logic of Twenty-One as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { SUITS } from './types.ts'
import type { Card, Hand, Outcome } from './types.ts'

/** A new deck: every rank from 1 (ace) to 13 (king) in every suit, 52 cards. */
export function newDeck(): Card[] {
  const deck: Card[] = []
  for (const suit of SUITS) {
    for (let rank = 1; rank <= 13; rank++) {
      deck.push({ rank, suit })
    }
  }
  return deck
}

/** What the corners of a card show: A, 2 to 10, J, Q or K. */
export function cardLabel(card: Card): string {
  if (card.rank === 1) return 'A'
  if (card.rank === 11) return 'J'
  if (card.rank === 12) return 'Q'
  if (card.rank === 13) return 'K'
  return String(card.rank)
}

/** A new list with the same cards in a random order: the Fisher-Yates shuffle. */
export function shuffle(
  deck: readonly Card[],
  random: () => number = Math.random,
): Card[] {
  const result = [...deck]
  for (let i = result.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1))
    ;[result[i], result[j]] = [result[j], result[i]]
  }
  return result
}

/** What a card is worth: an ace 1, a number card its number, J, Q and K 10. */
export function cardValue(card: Card): number {
  return Math.min(card.rank, 10)
}

/** The total of a hand, where one ace counts 11 if that doesn't take it over 21. */
export function handValue(cards: Hand): number {
  let total = 0
  for (const card of cards) {
    total += cardValue(card)
  }
  const hasAce = cards.some((card) => card.rank === 1)
  if (hasAce && total + 10 <= 21) total += 10
  return total
}

/** Whether a hand is over 21, which loses. */
export function isBust(cards: Hand): boolean {
  return handValue(cards) > 21
}

/** Whether a hand is twenty-one with its first two cards. */
export function isNatural(cards: Hand): boolean {
  return cards.length === 2 && handValue(cards) === 21
}

/** Whether the dealer takes another card: below 17 it must, from 17 on it stands. */
export function dealerShouldHit(cards: Hand): boolean {
  return handValue(cards) < 17
}

/** How the round ends for you, with your cards and the dealer's. */
export function outcome(player: Hand, dealer: Hand): Outcome {
  if (isBust(player)) return 'lose'
  if (isNatural(player) && !isNatural(dealer)) return 'natural'
  if (isBust(dealer)) return 'win'
  const mine = handValue(player)
  const theirs = handValue(dealer)
  if (mine > theirs) return 'win'
  if (mine < theirs) return 'lose'
  return 'push'
}

/**
 * The chips a round wins, or loses when below 0. A natural pays 3 to 2,
 * rounded down to whole chips.
 */
export function payout(bet: number, result: Outcome): number {
  if (result === 'natural') return Math.floor((bet * 3) / 2)
  if (result === 'win') return bet
  if (result === 'lose') return -bet
  return 0
}
