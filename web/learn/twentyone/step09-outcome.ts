/**
 * Step 9: find out who won
 *
 * At the end of each round, the game asks this function how it went for you.
 * Right now every round is a push, a tie, so nobody ever wins.
 *
 * Return one of four strings:
 *
 *     'natural'   you win with a natural
 *     'win'       you win
 *     'push'      a tie
 *     'lose'      the dealer wins
 *
 * Check these in this order, and return as soon as one is true:
 *
 *   1. If you are bust, you lose, even if the dealer is bust too: you went
 *      bust first, and the dealer didn't even play.
 *   2. If you have a natural and the dealer doesn't, it's a 'natural'.
 *   3. If the dealer is bust, you win.
 *   4. Otherwise compare the totals: the higher one wins, and the same total
 *      is a 'push'.
 *
 * `player` is your hand and `dealer` is the dealer's. Your functions from
 * the steps before do most of the work.
 */
import type { Hand, Outcome } from '../../src/games/twentyone/types.ts'
import { handValue } from './step05-handValue.ts'
import { isBust } from './step06-isBust.ts'
import { isNatural } from './step07-isNatural.ts'

export function outcome(player: Hand, dealer: Hand): Outcome {
  // TODO: replace this line.
  return 'push'
}
