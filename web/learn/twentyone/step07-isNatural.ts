/**
 * Step 7: spot a natural
 *
 * Twenty-one with the first two cards, an ace and a 10, J, Q or K, is a
 * natural: the best hand there is. Right now this always says no.
 *
 * Return true if `cards` are exactly two cards that make 21. Twenty-one
 * with three or more cards is good, but it is not a natural.
 *
 *     A♠ K♥       true
 *     7♠ 7♥ 7♦    false: three cards
 *     K♠ Q♥       false: 20
 */
import type { Hand } from '../../src/games/twentyone/types.ts'
import { handValue } from './step05-handValue.ts'

export function isNatural(cards: Hand): boolean {
  // TODO: replace this line.
  return false
}
