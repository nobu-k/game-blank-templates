/**
 * Step 4: end a turn
 *
 * When two cards are face up, the game waits a moment and then calls this
 * function. Right now it turns both of them face down again, even when they
 * are a pair.
 *
 * Return new cards in which the two 'up' cards are
 *
 *   - 'found' if they are a pair, so they stay face up from now on,
 *   - 'down' if they are not, so they turn back.
 *
 * All the other cards stay as they are.
 *
 *   1. Find the two cards that are 'up'. `cards.filter(…)` gives you a list
 *      of them.
 *   2. Ask your `isMatch` whether they are a pair, and decide on their new
 *      status: 'found' or 'down'.
 *   3. Use that status instead of 'down' in the code below.
 *
 * The code below doesn't change any card. `{ ...card, status: 'down' }`
 * makes a copy of `card` with another status.
 */
import type { Cards } from '../../src/games/memory/types.ts'
import { isMatch } from './step03-isMatch.ts'

export function endTurn(cards: Cards): Cards {
  // TODO: keep the two cards face up when they are a pair.
  return cards.map((card) =>
    card.status === 'up' ? { ...card, status: 'down' } : card,
  )
}
