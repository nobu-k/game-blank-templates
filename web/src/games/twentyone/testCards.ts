/** Cards written as text, such as 'A♠ 10♥ K♦', for checks and tests. */
import { SUIT_SYMBOLS } from './cards.ts'
import { SUITS } from './types.ts'
import type { Card, Suit } from './types.ts'

const LABELS = ['A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K']

/** Cards from text such as 'A♠ 10♥ K♦'. */
export function cardsFrom(text: string): Card[] {
  return text
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .map((word) => {
      const rank = LABELS.indexOf(word.slice(0, -1)) + 1
      const suit = SUITS.find((each) => SUIT_SYMBOLS[each] === word.slice(-1))
      if (rank === 0 || !suit) throw new Error(`Not a card: ${word}`)
      return { rank, suit }
    })
}

/** A card as text, such as 'Q♥'. Anything else as code, so odd results still show. */
export function describeCard(card: unknown): string {
  if (typeof card === 'object' && card !== null) {
    const { rank, suit } = card as { rank: unknown; suit: unknown }
    const label = typeof rank === 'number' ? LABELS[rank - 1] : undefined
    const symbol = SUIT_SYMBOLS[suit as Suit]
    if (label && symbol && Object.hasOwn(SUIT_SYMBOLS, suit as Suit)) {
      return label + symbol
    }
  }
  return JSON.stringify(card) ?? String(card)
}

export function describeCards(cards: unknown): string {
  if (!Array.isArray(cards)) return JSON.stringify(cards) ?? String(cards)
  return cards.length === 0 ? 'no cards' : cards.map(describeCard).join(' ')
}

/** Cards in deck order: by suit as in SUITS, then by rank. Odd values last. */
export function sortCards(cards: readonly Card[]): Card[] {
  const order = (card: Card) =>
    typeof card?.rank === 'number' && SUITS.includes(card.suit)
      ? SUITS.indexOf(card.suit) * 100 + card.rank
      : Infinity
  return [...cards].sort((a, b) => order(a) - order(b))
}
