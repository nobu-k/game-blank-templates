/**
 * Step 2: count the faces
 *
 * Most rows on the score sheet depend on how many dice show each face.
 * Return a list of seven numbers in which `counts[face]` is how many dice
 * show that face:
 *
 *     dice      [3, 1, 3, 6, 3]
 *     counts    [0, 1, 0, 3, 0, 0, 1]
 *     face       0  1  2  3  4  5  6
 *
 * Three dice show a 3, so `counts[3]` is 3. No die ever shows 0, so
 * `counts[0]` stays 0: it's there so that `counts[face]` works for faces
 * 1 to 6.
 *
 * Right now every count is 0, so the tray under the dice never notices that
 * some of them match.
 */
import type { Dice } from '../../src/games/fivedice/types.ts'

export function countFaces(dice: Dice): number[] {
  // TODO: count the dice before you return the counts.
  const counts = [0, 0, 0, 0, 0, 0, 0]
  return counts
}
