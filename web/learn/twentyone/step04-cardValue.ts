/**
 * Step 4: count a card
 *
 * The totals beside the hands add up what this function returns. Right now it
 * returns the rank, so a king counts 13, and a queen with a king makes 25.
 *
 * Return the points `card` is worth:
 *
 *     ace          1    (it may count 11 instead: that's the next step)
 *     2 to 10      the number on the card
 *     J, Q and K   10
 */
import type { Card } from '../../src/games/twentyone/types.ts'

export function cardValue(card: Card): number {
  // TODO: jacks, queens and kings count 10.
  return card.rank
}
