/**
 * Step 1: make a deck of cards
 *
 * Every round is dealt from a new deck that this function makes. Right now
 * the deck holds only the four aces, so the deal uses up all of it: you can't
 * even hit.
 *
 * A card is an object with a `rank` and a `suit`:
 *
 *     { rank: 1, suit: 'spades' }     the ace of spades
 *     { rank: 7, suit: 'hearts' }     the 7 of hearts
 *     { rank: 12, suit: 'clubs' }     the queen of clubs
 *
 * The ranks go from 1 to 13: 1 is the ace, 11 the jack, 12 the queen and 13
 * the king. `SUITS` is the list of the four suits.
 *
 * Return all 52 cards: every rank from 1 to 13 in every suit, each card once.
 * The loop over the suits is there already. Inside it, write a second loop
 * over the ranks, and push a card for each one.
 */
import { SUITS } from '../../src/games/twentyone/types.ts'
import type { Card } from '../../src/games/twentyone/types.ts'

export function newDeck(): Card[] {
  const deck: Card[] = []
  for (const suit of SUITS) {
    // TODO: push every rank from 1 to 13, not only the ace.
    deck.push({ rank: 1, suit })
  }
  return deck
}
