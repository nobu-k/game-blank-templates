/**
 * Step 2: label the cards
 *
 * The corners of each card show what this function returns. Right now that is
 * the rank, so an ace says 1, and a jack, a queen and a king say 11, 12 and 13.
 *
 * Return the text for the corners of `card`:
 *
 *     rank    1     2 to 10       11    12    13
 *     label   'A'   '2' to '10'   'J'   'Q'   'K'
 *
 * The label is a string, also for the number cards: String(7) is '7'.
 */
import type { Card } from '../../src/games/twentyone/types.ts'

export function cardLabel(card: Card): string {
  // TODO: give aces, jacks, queens and kings their letters.
  return String(card.rank)
}
