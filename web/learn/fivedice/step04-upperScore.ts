/**
 * Step 4: score Ones to Sixes
 *
 * The top half of the sheet has a row for each face. Ones scores the dice
 * that show 1, added up. Threes scores the dice that show 3, and so on:
 *
 *     dice [3, 1, 3, 6, 3]
 *
 *     Ones    1      one 1
 *     Threes  9      three 3s
 *     Fives   0      no 5s
 *     Sixes   6      one 6
 *
 * Return the score for `face`, a number from 1 to 6. Right now the six rows
 * always score 0.
 *
 * Your `countFaces` from step 2 already knows how many dice show `face`.
 */
import type { Dice } from '../../src/games/fivedice/types.ts'
import { countFaces } from './step02-countFaces.ts'

export function upperScore(dice: Dice, face: number): number {
  // TODO: replace this line.
  return 0
}
