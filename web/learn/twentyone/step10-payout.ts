/**
 * Step 10: pay out
 *
 * After each round, your chips change by what this function returns: more
 * than 0 is chips you win, less than 0 chips you lose. Right now it's always
 * 0, so your chips never change.
 *
 * Return what `bet` brings in with this `result`:
 *
 *     'win'       the bet:          10 for a bet of 10
 *     'lose'      minus the bet:   -10
 *     'push'      nothing:           0
 *     'natural'   3 to 2:           15
 *
 * 3 to 2 means 3 chips for every 2 you bet: bet × 3 / 2. Chips are whole,
 * so round that down with Math.floor: a natural on a bet of 5 pays 7.
 */
import type { Outcome } from '../../src/games/twentyone/types.ts'

export function payout(bet: number, result: Outcome): number {
  // TODO: replace this line.
  return 0
}
