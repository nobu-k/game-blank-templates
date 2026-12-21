/**
 * Step 5: add up a hand, with aces
 *
 * This adds up the cards with your `cardValue`, so an ace always counts 1:
 * an ace and a 7 make 8. But an ace may also count 11, whichever is better
 * for the hand: as close to 21 as possible, without going over.
 *
 * Only one ace can ever count 11, because two of them would make 22. So:
 *
 *   1. Add up the cards with `cardValue`, as the code below does. Aces count 1.
 *   2. Find out whether the hand has an ace: a card with rank 1.
 *   3. If it has one, and the total plus 10 is 21 or less, add 10. That ace
 *      now counts 11.
 *   4. Return the total.
 *
 *     A 7        8, and 8 + 10 is 18           →  18
 *     A 7 9      17, but 17 + 10 would be 27   →  17
 *     A A 9      11, and 11 + 10 is 21         →  21
 */
import type { Hand } from '../../src/games/twentyone/types.ts'
import { cardValue } from './step04-cardValue.ts'

export function handValue(cards: Hand): number {
  let total = 0
  for (const card of cards) {
    total += cardValue(card)
  }
  // TODO: let one ace count 11 when that doesn't take the total over 21.
  return total
}
