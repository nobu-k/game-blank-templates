/**
 * Step 8: notice the end of the game
 *
 * Return `true` when every card has been found, and `false` while any card
 * is still 'down' or 'up'. On `true` the game is over and shows how many
 * turns you took.
 *
 * Right now the game never ends: even with every pair found, it waits for
 * more.
 */
import type { Cards } from '../../src/games/memory/types.ts'
import { pairsFound } from './step06-pairsFound.ts'

export function isWon(cards: Cards): boolean {
  // TODO: replace this line.
  return false
}
